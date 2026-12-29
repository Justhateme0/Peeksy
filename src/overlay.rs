use super::*;
use text::{Hit, Page};

#[derive(Default)]
pub(super) struct Screen {
    texture: Option<TextureHandle>,
    size: Vec2,
    page: Option<Page>,
    ready: bool,
    query: String,
    matches: Vec<Hit>,
    current: usize,
    selection: String,
    marks: Vec<Rect>,
    origin: Option<Pos2>,
    region: Option<Rect>,
    bottom: bool,
    pub confirm: bool,
}

impl Screen {
    pub fn finish(&mut self, page: Option<Page>) {
        self.ready = true;
        self.page = page;
        self.search();
        if let Some(area) = self.region {
            self.select(area);
        }
    }
    fn select(&mut self, region: Rect) {
        self.query.clear();
        self.matches.clear();
        self.region = Some(region);
        self.current = 0;
        if let Some(page) = &self.page {
            (self.selection, self.marks) = page.select(region);
        }
    }
    fn search(&mut self) {
        self.matches = self
            .page
            .as_ref()
            .map(|p| p.find(&self.query))
            .unwrap_or_default();
        self.current = 0;
    }
    fn current_text(&self) -> &str {
        self.matches
            .get(self.current)
            .map_or(&self.selection, |m| &m.text)
    }
}

impl Peeksy {
    pub fn begin_screen(&mut self, ctx: &Context) {
        let monitor = system::monitor();
        self.hide();
        std::thread::sleep(Duration::from_millis(45));
        let Some(pixels) = system::capture(&monitor) else {
            self.show(ctx, View::Library);
            self.notify(
                ctx,
                tr(
                    self.cfg.ru(),
                    "Не удалось захватить экран",
                    "Could not capture screen",
                ),
            );
            return;
        };
        if self.cfg.blur > 0 {
            self.backdrop = glass::Glass::from_frame(ctx, &monitor, &pixels, self.cfg.blur);
        }
        self.apply_theme(ctx);
        self.screen = Screen {
            size: vec2(pixels.w as f32, pixels.h as f32),
            texture: Some(ctx.load_texture("screen", pixels.image(), TextureOptions::NEAREST)),
            ..Default::default()
        };
        self.view = View::Screen;
        self.begin_reveal();
        self.focus = true;
        self.desk.present(&monitor, true);
        ctx.request_repaint();
        let token = self.scan_id.clone();
        let id = token.load(Ordering::Relaxed);
        let (sender, ctx, mode) = (self.tx.clone(), ctx.clone(), self.cfg.ocr);
        std::thread::spawn(move || {
            let cancelled = || token.load(Ordering::Relaxed) != id;
            let page = text::recognize(&pixels.bgra, pixels.w, pixels.h, mode, cancelled).ok();
            if !cancelled() {
                let _ = sender.send(ResultEvent::Ocr(id, page));
                ctx.request_repaint();
            }
        });
    }

    pub fn overlay(&mut self, ui: &mut Ui) {
        let t = self.theme;
        let ru = self.cfg.ru();
        let ctx = ui.ctx().clone();
        let bounds = ui.max_rect();
        let s = &mut self.screen;
        let Some(texture) = &s.texture else { return };
        let paint = ui.painter().clone();
        paint.image(texture.id(), bounds, rect(0., 0., 1., 1.), Color32::WHITE);
        paint.rect_filled(bounds, 0, Color32::from_black_alpha(53));
        let scale = bounds.size() / s.size;
        let scaled = |r: Rect| {
            Rect::from_min_max(
                bounds.min + r.min.to_vec2() * scale,
                bounds.min + r.max.to_vec2() * scale,
            )
        };
        let natural = |p: Pos2| ((p - bounds.min) / scale).to_pos2();
        let w = 615f32.min(bounds.width() - 24.);
        let h = if s.confirm { 186. } else { 125. };
        let x = (bounds.width() - w) * 0.5;
        let previous = ctx.input(|i| {
            i.key_pressed(Key::ArrowUp) || (i.key_pressed(Key::Enter) && i.modifiers.shift)
        });
        let next = ctx.input(|i| {
            i.key_pressed(Key::ArrowDown) || (i.key_pressed(Key::Enter) && !i.modifiers.shift)
        });
        let place = |bottom: bool| {
            rect(
                x,
                if bottom {
                    bounds.height() - h - 28.
                } else {
                    28.
                },
                w,
                h,
            )
        };
        let slide = (1. - self.progress) * if s.bottom { 12. } else { -12. };
        let panel = place(s.bottom).translate(vec2(0., slide));
        let (cursor, press, down, released) = ctx.input(|i| {
            (
                i.pointer.interact_pos(),
                i.pointer.primary_pressed(),
                i.pointer.primary_down(),
                i.pointer.primary_released(),
            )
        });
        if s.query.is_empty()
            && !s.confirm
            && ctx.input(|i| i.modifiers.ctrl && i.key_pressed(Key::A))
        {
            s.select(Rect::from_min_size(Pos2::ZERO, s.size));
        }
        if let Some(pos) = cursor {
            if !panel.contains(pos) && !s.confirm {
                ctx.set_cursor_icon(CursorIcon::Crosshair);
                if press {
                    s.origin = Some(natural(pos));
                }
            }
            if let Some(start) = s.origin {
                let area = Rect::from_two_pos(start, natural(pos));
                if down || released {
                    s.select(area);
                }
                if down {
                    paint.rect(
                        scaled(area),
                        5,
                        tint(t.main, 33),
                        Stroke::new(1.7_f32, t.main),
                        StrokeKind::Middle,
                    );
                }
            }
        }
        if released {
            s.origin = None;
        }
        let outline = |r: Rect, active: bool| {
            let c = if active { rgb(0xffdf6c) } else { rgb(0x9fe5ff) };
            let target = scaled(r).expand(3.);
            paint.rect_stroke(
                target.expand(1.),
                5,
                Stroke::new(3.0_f32, Color32::from_black_alpha(115)),
                StrokeKind::Outside,
            );
            paint.rect(
                target,
                5,
                tint(c, if active { 82 } else { 46 }),
                Stroke::new(if active { 2.6_f32 } else { 1.4_f32 }, c),
                StrokeKind::Outside,
            );
        };
        for (i, m) in s.matches.iter().enumerate() {
            outline(m.rect, s.current == i);
        }
        for &r in &s.marks {
            outline(r, false);
        }
        paint.add(
            Shadow {
                offset: [0, 8],
                blur: 35,
                spread: 3,
                color: Color32::from_black_alpha(80),
            }
            .as_shape(panel, 30),
        );
        glass::surface(ui, &self.desk, self.backdrop.as_ref(), panel, 30, t);
        let y = panel.top();
        let field = rect(x + 10., y + 10., w - 20., 55.);
        search_field(ui, field, t);
        logo(ui, pos2(x + 40., y + 37.5), 17., t);
        if panel::edit(
            ui,
            rect(x + 66., y + 16., w - 270., 43.),
            &mut s.query,
            "onscreen",
            tr(ru, "Найти на экране", "Find on screen"),
            &mut self.focus,
            t,
        ) {
            s.selection.clear();
            s.marks.clear();
            s.region = None;
            s.confirm = false;
            s.search();
        }
        let count = s.matches.len();
        if !s.ready {
            ui.put(
                rect(x + w - 174., y + 28., 20., 20.),
                Spinner::new().size(17.).color(t.main),
            );
        } else if !s.query.is_empty() {
            let status = if count == 0 {
                "0".into()
            } else {
                format!("{} / {}", s.current + 1, count)
            };
            paint.text(
                pos2(x + w - 145., y + 37.),
                Align2::RIGHT_CENTER,
                status,
                font(14., true),
                t.main,
            );
        }
        let prev = tool(
            ui,
            rect(x + w - 137., y + 19., 37., 37.),
            "prev",
            Icon::Up,
            tr(ru, "Назад   Shift+Enter", "Previous   Shift+Enter"),
            t,
        );
        let forward = tool(
            ui,
            rect(x + w - 98., y + 19., 37., 37.),
            "next",
            Icon::Down,
            tr(ru, "Далее   Enter", "Next   Enter"),
            t,
        );
        let close = tool(
            ui,
            rect(x + w - 55., y + 19., 37., 37.),
            "exit",
            Icon::Close,
            tr(ru, "Закрыть   Esc", "Close   Esc"),
            t,
        );
        if count > 0 && !s.confirm {
            if prev || previous {
                s.current = (s.current + count - 1) % count;
            }
            if forward || next {
                s.current = (s.current + 1) % count;
            }
            if scaled(s.matches[s.current].rect).intersects(panel.expand(7.)) {
                s.bottom = !s.bottom;
                ctx.request_repaint();
            }
        }
        if tool(
            ui,
            rect(x + 16., y + 74., 38., 38.),
            "switch",
            Icon::Left,
            tr(ru, "К файлам", "Back to files"),
            t,
        ) {
            self.show(&ctx, View::Library);
            return;
        }
        let phrase = s.current_text().to_owned();
        let text = if !s.ready {
            tr(ru, "Читаю экран…", "Reading screen…")
        } else if s.page.is_none() {
            tr(ru, "Проверьте языки OCR Windows", "Check Windows OCR packs")
        } else if !phrase.is_empty() {
            &phrase
        } else if !s.query.trim().is_empty() {
            tr(ru, "Совпадений нет", "No matches")
        } else if s.page.as_ref().is_some_and(|p| p.lines.is_empty()) {
            tr(ru, "Текст не найден", "No text detected")
        } else {
            tr(ru, "Выделите текст мышью", "Drag to select text")
        };
        let message = text.replace("\r\n", "   ");
        clipped(
            ui,
            rect(x + 61., y + 75., w - 366., 37.),
            &message,
            14.,
            false,
            t.muted,
        );
        if !phrase.is_empty() {
            let translate = button(
                ui,
                rect(x + w - 291., y + 74., 136., 38.),
                "translate",
                tr(ru, "Перевести", "Translate"),
                Some(Icon::Translate),
                false,
                t,
            );
            if translate {
                s.confirm = !s.confirm;
            }
            let copy = button(
                ui,
                rect(x + w - 147., y + 74., 132., 38.),
                "copy",
                tr(ru, "Копировать", "Copy"),
                Some(Icon::Copy),
                true,
                t,
            );
            if copy || ctx.input(copy_requested) {
                ctx.copy_text(phrase.clone());
                self.notify(&ctx, tr(ru, "Текст скопирован", "Text copied"));
                return;
            }
        } else {
            let both = format!(
                "{}   ·   {}",
                tr(ru, "Панель", "Panel"),
                tr(
                    ru,
                    if s.bottom { "наверх" } else { "вниз" },
                    if s.bottom { "top" } else { "bottom" }
                )
            );
            if button(
                ui,
                rect(x + w - 184., y + 75., 165., 37.),
                "move_bar",
                &both,
                None,
                false,
                t,
            ) {
                s.bottom = !s.bottom;
            }
        }
        if s.confirm && h > 150. {
            label(
                ui,
                pos2(x + 23., y + 149.),
                tr(
                    ru,
                    "Отправить текст в Google Переводчик?",
                    "Send selected text to Google Translate?",
                ),
                14.,
                false,
                t.fg,
            );
            if button(
                ui,
                rect(x + w - 235., y + 131., 100., 37.),
                "no",
                tr(ru, "Отмена", "Cancel"),
                None,
                false,
                t,
            ) {
                s.confirm = false;
            }
            if button(
                ui,
                rect(x + w - 127., y + 131., 110., 37.),
                "yes",
                tr(ru, "Открыть", "Open"),
                None,
                true,
                t,
            ) {
                let target_ru = if phrase.chars().any(|c| ('А'..='я').contains(&c)) {
                    false
                } else {
                    ru || phrase.is_ascii()
                };
                if system::translate(&phrase, target_ru) {
                    self.hide();
                } else {
                    self.notify(
                        &ctx,
                        tr(ru, "Не удалось открыть браузер", "Could not open browser"),
                    );
                }
            }
        }
        if close {
            self.dismiss(&ctx);
        }
    }
}
