#![windows_subsystem = "windows"]
mod glass;
mod library;
mod motion;
mod overlay;
mod panel;
mod prefs;
mod style;
mod system;
mod text;

use eframe::egui::*;
use library::{Item, Kind, Settings};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use std::{
    collections::HashMap,
    path::PathBuf,
    sync::{
        Arc,
        atomic::{AtomicU64, Ordering},
        mpsc,
    },
    time::{Duration, Instant},
};
use style::{Theme, *};
use system::{Action, Desktop, LAUNCH_KEYS, SCREEN_KEYS};
use windows::Win32::System::Ole::{OleInitialize, OleUninitialize};

#[derive(PartialEq, Eq, Clone, Copy)]
enum View {
    Library,
    Settings,
    Screen,
    Hidden,
}

enum ResultEvent {
    Index(u64, Vec<Item>),
    Ocr(u64, Option<text::Page>),
}

struct Peeksy {
    desk: Desktop,
    cfg: Settings,
    theme: Theme,
    backdrop: Option<glass::Glass>,
    view: View,
    tx: mpsc::Sender<ResultEvent>,
    rx: mpsc::Receiver<ResultEvent>,
    index_id: Arc<AtomicU64>,
    scan_id: Arc<AtomicU64>,
    busy: bool,
    last_index: Instant,
    items: Vec<Item>,
    results: Vec<usize>,
    filter: Kind,
    query: String,
    cursor: usize,
    offset: usize,
    focus: bool,
    icons: HashMap<PathBuf, Option<TextureHandle>>,
    playing: Option<PathBuf>,
    screen: overlay::Screen,
    toast: Option<(String, Instant)>,
    preferences: usize,
    system_dark: bool,
    tray_start: bool,
    animate: bool,
    reveal: motion::Reveal,
    progress: f32,
}

fn tr(ru: bool, ru_text: &'static str, en_text: &'static str) -> &'static str {
    if ru { ru_text } else { en_text }
}

fn copy_requested(i: &InputState) -> bool {
    i.events.iter().any(|e| matches!(e, Event::Copy)) || (i.modifiers.ctrl && i.key_pressed(Key::C))
}
impl Peeksy {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let ctx = &cc.egui_ctx;
        fonts(ctx);
        let RawWindowHandle::Win32(win) = cc.window_handle().unwrap().as_raw() else {
            unreachable!()
        };
        let cfg = Settings::load();
        let system_dark = system::dark_mode();
        let theme = Theme::new(
            cfg.palette,
            match cfg.mode {
                1 => false,
                2 => true,
                _ => system_dark,
            },
        );
        let desk = Desktop::new(win.hwnd.get() as _, ctx, &cfg);
        let (tx, rx) = mpsc::channel();
        let mut app = Self {
            desk,
            animate: system::motion_enabled(cfg.motion),
            reveal: motion::Reveal::open(),
            progress: 0.,
            cfg,
            system_dark,
            tray_start: std::env::args_os().any(|arg| arg == "--tray"),
            theme,
            backdrop: None,
            view: View::Library,
            tx,
            rx,
            index_id: Arc::default(),
            scan_id: Arc::default(),
            busy: false,
            last_index: Instant::now(),
            items: vec![],
            results: vec![],
            filter: Kind::All,
            query: String::new(),
            cursor: 0,
            offset: 0,
            focus: true,
            icons: HashMap::new(),
            playing: None,
            screen: Default::default(),
            toast: None,
            preferences: 0,
        };
        if !app.tray_start && app.cfg.blur > 0 {
            app.capture_backdrop(ctx, &system::window_monitor(app.desk.hwnd));
            app.begin_reveal();
        }
        app.apply_theme(ctx);
        app.index(ctx);
        app
    }
    fn index(&mut self, ctx: &Context) {
        self.busy = true;
        let token = self.index_id.clone();
        let id = token.fetch_add(1, Ordering::Relaxed) + 1;
        let (cfg, sender, ctx) = (self.cfg.clone(), self.tx.clone(), ctx.clone());
        std::thread::spawn(move || {
            let items = library::scan(&cfg, || token.load(Ordering::Relaxed) != id);
            if token.load(Ordering::Relaxed) == id {
                let _ = sender.send(ResultEvent::Index(id, items));
                ctx.request_repaint();
            }
        });
    }
    fn update_results(&mut self) {
        self.results = library::search(&self.items, self.filter, &self.query);
        self.cursor = 0;
        self.offset = 0;
    }
    fn notify(&mut self, ctx: &Context, message: &str) {
        self.toast = Some((message.to_owned(), Instant::now()));
        ctx.request_repaint_after(Duration::from_millis(2100));
    }
    fn stop(&mut self) {
        if self.playing.take().is_some() {
            system::stop();
        }
    }
    fn hide(&mut self) {
        self.stop();
        self.backdrop = None;
        self.screen = Default::default();
        self.scan_id.fetch_add(1, Ordering::Relaxed);
        self.view = View::Hidden;
        self.query.clear();
        self.filter = Kind::All;
        self.update_results();
        self.toast = None;
        self.desk.hide();
    }
    fn dismiss(&mut self, ctx: &Context) {
        if self.animate {
            self.stop();
            self.reveal.fade_out(Instant::now());
            ctx.request_repaint();
        } else {
            self.hide();
        }
    }
    fn begin_reveal(&mut self) {
        self.animate = system::motion_enabled(self.cfg.motion);
        self.reveal = motion::Reveal::open();
        self.progress = if self.animate { 0. } else { 1. };
    }
    fn show(&mut self, ctx: &Context, view: View) {
        let monitor = system::monitor();
        if self.view == View::Hidden && self.cfg.blur > 0 {
            self.capture_backdrop(ctx, &monitor);
        }
        if self.view == View::Hidden || self.view == View::Screen || self.reveal.closing() {
            self.begin_reveal();
        }
        self.stop();
        self.screen = Default::default();
        self.scan_id.fetch_add(1, Ordering::Relaxed);
        self.system_dark = system::dark_mode();
        self.apply_theme(ctx);
        self.view = view;
        self.focus = true;
        self.toast = None;
        self.desk.present(&monitor, false);
        if !self.busy && self.last_index.elapsed() > Duration::from_secs(30) {
            self.index(ctx);
        }
        ctx.request_repaint();
    }
    fn capture_backdrop(&mut self, ctx: &Context, monitor: &system::Monitor) {
        // The window must be transparent when sampling a desktop that includes layered windows.
        self.desk.opacity(0);
        self.backdrop = system::capture(monitor)
            .and_then(|frame| glass::Glass::from_frame(ctx, monitor, &frame, self.cfg.blur));
    }
    fn apply_theme(&mut self, ctx: &Context) {
        let dark = match self.cfg.mode {
            1 => false,
            2 => true,
            _ => self.system_dark,
        };
        self.theme = Theme::new(self.cfg.palette, dark);
        if self.backdrop.is_some() {
            self.theme = self.theme.glass();
        }
        self.theme.apply(ctx);
        self.animate = system::motion_enabled(self.cfg.motion);
        ctx.style_mut(|v| v.animation_time = if self.animate { 0.16 } else { 0. });
    }
    fn process(&mut self, ctx: &Context) {
        while let Some(action) = self.desk.next() {
            match action {
                Action::Show => self.show(ctx, View::Library),
                Action::Screen if self.view == View::Screen => self.dismiss(ctx),
                Action::Screen => self.begin_screen(ctx),
                Action::Settings => self.show(ctx, View::Settings),
                Action::Exit => ctx.send_viewport_cmd(ViewportCommand::Close),
            }
        }
        while let Ok(event) = self.rx.try_recv() {
            match event {
                ResultEvent::Index(id, items) if self.index_id.load(Ordering::Relaxed) == id => {
                    self.items = items;
                    self.busy = false;
                    self.icons.clear();
                    self.last_index = Instant::now();
                    self.update_results();
                }
                ResultEvent::Ocr(id, page) if self.scan_id.load(Ordering::Relaxed) == id => {
                    self.screen.finish(page);
                }
                _ => {}
            }
        }
        if self
            .toast
            .as_ref()
            .is_some_and(|(_, time)| time.elapsed() > Duration::from_secs(2))
        {
            self.toast = None;
        }
        if self.playing.is_some() {
            if !system::playing() {
                self.stop();
            } else {
                ctx.request_repaint_after(Duration::from_millis(350));
            }
        }
    }
}

impl eframe::App for Peeksy {
    fn clear_color(&self, _: &Visuals) -> [f32; 4] {
        self.theme.bg.to_normalized_gamma_f32()
    }
    fn update(&mut self, ctx: &Context, _: &mut eframe::Frame) {
        if self.tray_start {
            if ctx.cumulative_frame_nr() == 0 {
                ctx.request_repaint();
                return;
            }
            self.tray_start = false;
            self.hide();
        }
        self.process(ctx);
        if self.view == View::Hidden {
            return;
        }
        let screen = self.view == View::Screen;
        self.progress = if self.animate {
            self.reveal.value(Instant::now())
        } else {
            1.
        };
        if self.reveal.closing() && (self.progress <= 0. || !self.animate) {
            self.hide();
            return;
        }
        if self.progress < 1. || self.reveal.closing() {
            ctx.request_repaint();
        }
        let scale = if screen {
            1.
        } else {
            0.958 + 0.042 * self.progress
        };
        self.desk.appearance(screen, self.progress, scale);
        let ru = self.cfg.ru();
        let t = self.theme;
        if ctx.input(|i| i.key_pressed(Key::Escape)) {
            if self.view == View::Settings {
                self.view = View::Library;
                self.focus = true;
            } else if self.view == View::Screen && self.screen.confirm {
                self.screen.confirm = false;
            } else {
                self.dismiss(ctx);
            }
        }
        if self.view == View::Hidden {
            return;
        }
        CentralPanel::default().frame(Frame::NONE).show(ctx, |ui| {
            let bounds = ui.max_rect();
            if self.view == View::Screen {
                self.overlay(ui);
            } else {
                let w = bounds.width();
                glass::surface(
                    ui,
                    &self.desk,
                    self.backdrop.as_ref(),
                    bounds,
                    system::CORNER,
                    t,
                );
                let top = ui.interact(rect(59., 0., w - 210., 59.), Id::new("move"), Sense::drag());
                if top.drag_started() {
                    ctx.send_viewport_cmd(ViewportCommand::StartDrag);
                }
                if self.view == View::Settings {
                    if tool(
                        ui,
                        rect(15., 10., 40., 40.),
                        "back",
                        Icon::Left,
                        tr(ru, "Назад", "Back"),
                        t,
                    ) {
                        self.view = View::Library;
                        self.focus = true;
                    }
                    label(
                        ui,
                        pos2(64., 30.),
                        tr(ru, "Настройки", "Settings"),
                        21.,
                        true,
                        t.fg,
                    );
                } else {
                    logo(ui, pos2(40., 31.), 17.5, t);
                    label(ui, pos2(66., 30.), "Peeksy", 22., true, t.fg);
                    if tool(
                        ui,
                        rect(w - 140., 11., 38., 38.),
                        "prefs",
                        Icon::Settings,
                        tr(ru, "Настройки", "Settings"),
                        t,
                    ) {
                        self.view = View::Settings;
                        self.stop();
                    }
                }
                if tool(
                    ui,
                    rect(w - 99., 11., 38., 38.),
                    "refresh",
                    Icon::Refresh,
                    tr(ru, "Обновить индекс   F5", "Refresh index   F5"),
                    t,
                ) || ctx.input(|i| i.key_pressed(Key::F5))
                {
                    self.index(ctx);
                }
                if tool(
                    ui,
                    rect(w - 58., 11., 38., 38.),
                    "hide",
                    Icon::Close,
                    tr(ru, "Скрыть в трей   Esc", "Hide to tray   Esc"),
                    t,
                ) {
                    self.dismiss(ctx);
                }
                if self.view == View::Settings {
                    self.settings(ui);
                } else {
                    self.library(ui);
                }
            }
            if let Some((msg, _)) = &self.toast {
                let size = ui
                    .painter()
                    .layout_no_wrap(msg.clone(), font(14., true), t.bg)
                    .size();
                let plate = Rect::from_center_size(
                    pos2(bounds.center().x, bounds.bottom() - 34.),
                    vec2((size.x + 38.).min(bounds.width() - 12.), 40.),
                );
                ui.painter().add(
                    Shadow {
                        offset: [0, 3],
                        blur: 18,
                        spread: 1,
                        color: Color32::from_black_alpha(65),
                    }
                    .as_shape(plate, 20),
                );
                pill(ui, plate, t.fg);
                center(ui, plate.center(), msg, 14., true, t.bg);
            }
            if scale < 1. && self.view != View::Screen {
                let center = bounds.center().to_vec2();
                ctx.transform_layer_shapes(
                    ui.layer_id(),
                    emath::TSTransform::new(center * (1. - scale), scale),
                );
            }
        });
    }
}

impl Drop for Peeksy {
    fn drop(&mut self) {
        self.stop();
        self.scan_id.fetch_add(1, Ordering::Relaxed);
        self.index_id.fetch_add(1, Ordering::Relaxed);
    }
}

fn main() {
    if !system::first_instance() {
        return;
    }
    let ole = unsafe { OleInitialize(None) }.is_ok();
    let options = eframe::NativeOptions {
        viewport: ViewportBuilder::default()
            .with_title("Peeksy")
            .with_decorations(false)
            .with_resizable(false)
            .with_inner_size([690., 520.])
            .with_transparent(false)
            .with_always_on_top()
            .with_drag_and_drop(false),
        centered: true,
        ..Default::default()
    };
    if let Err(e) = eframe::run_native(
        "Peeksy",
        options,
        Box::new(|cc| Ok(Box::new(Peeksy::new(cc)))),
    ) {
        rfd::MessageDialog::new()
            .set_title("Peeksy")
            .set_description(e.to_string())
            .show();
    }
    if ole {
        unsafe { OleUninitialize() };
    }
}
