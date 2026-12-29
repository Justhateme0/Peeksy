use eframe::egui::*;
use std::f32::consts::TAU;

pub fn fonts(ctx: &Context) {
    let mut fonts = FontDefinitions::default();
    for (name, data, family) in [
        (
            "sans",
            include_bytes!("../assets/Sans450.ttf").as_slice(),
            FontFamily::Proportional,
        ),
        (
            "bold",
            include_bytes!("../assets/Sans650.ttf").as_slice(),
            FontFamily::Name("strong".into()),
        ),
    ] {
        fonts
            .font_data
            .insert(name.into(), FontData::from_static(data).into());
        let mut fallback = fonts.families[&FontFamily::Proportional].clone();
        fallback.insert(0, name.into());
        fonts.families.insert(family, fallback);
    }
    ctx.set_fonts(fonts);
    ctx.options_mut(|o| o.zoom_with_keyboard = false);
}

pub fn font(size: f32, bold: bool) -> FontId {
    FontId::new(
        size,
        if bold {
            FontFamily::Name("strong".into())
        } else {
            FontFamily::Proportional
        },
    )
}
pub fn rgb(hex: u32) -> Color32 {
    Color32::from_rgb((hex >> 16) as u8, (hex >> 8) as u8, hex as u8)
}
pub fn tint(c: Color32, a: u8) -> Color32 {
    Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), a)
}
pub fn mix(a: Color32, b: Color32, v: f32) -> Color32 {
    a.lerp_to_gamma(b, v)
}
pub const SEEDS: [(u32, u32); 6] = [
    (0xc3ee88, 0x426818),
    (0x97e9d8, 0x006b5d),
    (0xaacbff, 0x295da2),
    (0xd4bcff, 0x6a489c),
    (0xffb3cf, 0x984368),
    (0xffbf94, 0x934817),
];
#[derive(Clone, Copy)]
pub struct Theme {
    pub dark: bool,
    pub bg: Color32,
    pub field: Color32,
    pub soft: Color32,
    pub fg: Color32,
    pub muted: Color32,
    pub main: Color32,
    pub on: Color32,
    pub line: Color32,
    pub select: Color32,
}
impl Theme {
    pub fn new(seed: usize, dark: bool) -> Self {
        let (a, b) = SEEDS[seed];
        let main = rgb(if dark { a } else { b });
        let bg = if dark {
            mix(rgb(0x101112), main, 0.038)
        } else {
            mix(Color32::WHITE, rgb(a), 0.15)
        };
        let fg = if dark {
            mix(rgb(0xf6f5f6), main, 0.06)
        } else {
            mix(rgb(0x171719), main, 0.11)
        };
        let soft = mix(bg, fg, if dark { 0.077 } else { 0.06 });
        Self {
            dark,
            bg,
            field: mix(soft, main, if dark { 0.044 } else { 0.07 }),
            soft,
            fg,
            muted: mix(bg, fg, 0.70),
            main,
            on: if dark {
                mix(Color32::BLACK, main, 0.19)
            } else {
                Color32::WHITE
            },
            line: mix(bg, fg, 0.145),
            select: mix(bg, main, if dark { 0.155 } else { 0.135 }),
        }
    }
    pub fn glass(mut self) -> Self {
        self.muted = mix(self.bg, self.fg, 0.89);
        self.line = tint(self.fg, 48);
        self.field = if self.dark {
            tint(mix(self.bg, self.fg, 0.05), 110)
        } else {
            Color32::from_white_alpha(155)
        };
        self.soft = tint(
            mix(self.bg, self.fg, if self.dark { 0.19 } else { 0.14 }),
            126,
        );
        self.select = tint(
            mix(self.bg, self.main, if self.dark { 0.25 } else { 0.16 }),
            188,
        );
        self
    }
    pub fn apply(self, ctx: &Context) {
        let mut v = if self.dark {
            Visuals::dark()
        } else {
            Visuals::light()
        };
        v.override_text_color = Some(self.fg);
        v.selection.bg_fill = self.select;
        v.selection.stroke = Stroke::new(1.7_f32, self.main);
        v.panel_fill = self.bg;
        v.window_fill = self.bg.blend(self.field);
        v.window_stroke = Stroke::new(1.0_f32, self.line);
        v.widgets.hovered.bg_fill = self.select;
        v.widgets.noninteractive.fg_stroke.color = self.muted;
        ctx.set_visuals(v);
    }
}

pub fn rect(x: f32, y: f32, w: f32, h: f32) -> Rect {
    Rect::from_min_size(pos2(x, y), vec2(w, h))
}
pub fn label(ui: &Ui, at: Pos2, s: &str, size: f32, bold: bool, c: Color32) {
    ui.painter()
        .text(at, Align2::LEFT_CENTER, s, font(size, bold), c);
}
pub fn center(ui: &Ui, at: Pos2, s: &str, size: f32, bold: bool, c: Color32) {
    ui.painter()
        .text(at, Align2::CENTER_CENTER, s, font(size, bold), c);
}
pub fn clipped(ui: &Ui, r: Rect, s: &str, size: f32, bold: bool, c: Color32) {
    let mut job = text::LayoutJob::simple_singleline(s.into(), font(size, bold), c);
    job.wrap.max_width = r.width();
    job.wrap.max_rows = 1;
    job.wrap.break_anywhere = true;
    let galley = ui.painter().layout_job(job);
    ui.painter().galley(
        pos2(r.left(), r.center().y - galley.size().y * 0.5),
        galley,
        c,
    );
}
pub fn pill(ui: &Ui, r: Rect, c: Color32) {
    ui.painter().rect_filled(r, (r.height() / 2.) as u8, c);
}
pub fn search_field(ui: &Ui, r: Rect, t: Theme) {
    pill(ui, r, t.field);
    if !t.field.is_opaque() {
        ui.painter().rect_stroke(
            r,
            (r.height() / 2.) as u8,
            Stroke::new(1.0_f32, tint(t.fg, if t.dark { 31 } else { 20 })),
            StrokeKind::Inside,
        );
    }
}
pub fn logo(ui: &Ui, p: Pos2, r: f32, t: Theme) {
    let g = ui.painter();
    for i in 0..10 {
        g.circle_filled(
            p + Vec2::angled(TAU * (i as f32) / 10.) * r * 0.67,
            r * 0.328,
            t.main,
        );
    }
    g.circle_filled(p, r * 0.78, t.main);
    g.add(Shape::ellipse_filled(p, vec2(0.61, 0.42) * r, t.on));
    let offset = ui
        .input(|i| i.pointer.hover_pos())
        .map_or(vec2(0.08, -0.01), |at| (at - p).normalized() * 0.13);
    g.circle_filled(p + offset * r, 0.225 * r, t.main);
    g.circle_filled(
        p + offset * r + vec2(0.075, -0.105) * r,
        0.073 * r,
        Color32::WHITE,
    );
}

#[derive(Clone, Copy)]
pub enum Icon {
    Search,
    Close,
    Settings,
    Screen,
    Music,
    File,
    Folder,
    App,
    Copy,
    Refresh,
    Up,
    Down,
    Left,
    Check,
    Plus,
    Play,
    Stop,
    Translate,
    Power,
    All,
}
pub fn icon(ui: &Ui, p: Pos2, size: f32, kind: Icon, c: Color32) {
    use Icon::*;
    let a = size / 24.;
    let pt = |x: f32, y: f32| p + vec2(x - 12., y - 12.) * a;
    let s = Stroke::new((2. * a).max(1.45), c);
    let g = ui.painter();
    let line = |v: &[(f32, f32)]| {
        let points: Vec<_> = v.iter().map(|&(x, y)| pt(x, y)).collect();
        g.circle_filled(points[0], s.width / 2., c);
        g.circle_filled(*points.last().unwrap(), s.width / 2., c);
        g.add(Shape::line(points, s));
    };
    let box_at = |x: f32, y: f32, w: f32, h: f32| {
        g.rect_stroke(
            Rect::from_min_size(pt(x, y), vec2(w, h) * a),
            2,
            s,
            StrokeKind::Middle,
        );
    };
    match kind {
        Search => {
            g.circle_stroke(pt(10., 10.), 6.75 * a, s);
            line(&[(15., 15.), (21., 21.)]);
        }
        Close => {
            line(&[(6., 6.), (18., 18.)]);
            line(&[(18., 6.), (6., 18.)]);
        }
        Up => line(&[(6., 15.), (12., 9.), (18., 15.)]),
        Down => line(&[(6., 9.), (12., 15.), (18., 9.)]),
        Left => {
            line(&[(10., 5.), (3., 12.), (10., 19.)]);
            line(&[(3., 12.), (21., 12.)]);
        }
        Check => line(&[(4., 12.), (9.5, 17.5), (20., 6.5)]),
        Plus => {
            line(&[(4., 12.), (20., 12.)]);
            line(&[(12., 4.), (12., 20.)]);
        }
        Settings => {
            for (x, y) in [(15., 5.), (8., 12.), (15., 19.)] {
                line(&[(3., y), (x - 2.6, y)]);
                line(&[(x + 2.6, y), (21., y)]);
                g.circle_stroke(pt(x, y), 2.52 * a, s);
            }
        }
        Screen => {
            for i in [-1., 1.] {
                for j in [-1., 1.] {
                    line(&[
                        (12. + i * 4., 12. + j * 9.),
                        (12. + i * 9., 12. + j * 9.),
                        (12. + i * 9., 12. + j * 4.),
                    ]);
                }
            }
            g.circle_stroke(p, 3.8 * a, s);
        }
        Music => {
            line(&[(10., 17.), (10., 4.), (19., 4.), (19., 8.), (10., 8.)]);
            g.circle_filled(pt(6.7, 17.), 4.25 * a, c);
        }
        Folder => line(&[
            (3., 19.),
            (3., 5.),
            (10., 5.),
            (12.5, 8.),
            (21., 8.),
            (21., 19.),
            (3., 19.),
        ]),
        File => {
            line(&[
                (5., 21.),
                (5., 3.),
                (14., 3.),
                (19., 8.),
                (19., 21.),
                (5., 21.),
            ]);
            line(&[(14., 3.), (14., 8.), (19., 8.)]);
            line(&[(9., 13.), (15., 13.)]);
            line(&[(9., 16.8), (13., 16.8)]);
        }
        App | All => {
            for x in [3.5, 14.] {
                for y in [3.5, 14.] {
                    box_at(x, y, 6.5, 6.5);
                }
            }
        }
        Copy => {
            box_at(8., 7., 12., 14.);
            line(&[(15., 3.), (4., 3.), (4., 16.)]);
        }
        Play => {
            g.add(Shape::convex_polygon(
                vec![pt(6., 3.), pt(21., 12.), pt(6., 21.)],
                c,
                Stroke::NONE,
            ));
        }
        Stop => {
            g.rect_filled(Rect::from_center_size(p, Vec2::splat(13. * a)), 2, c);
        }
        Refresh | Power => {
            let (start, end) = if matches!(kind, Refresh) {
                (-0.72, 4.91)
            } else {
                (-1.0, 4.14)
            };
            let arc = (0..=30)
                .map(|i| p + Vec2::angled(start + (end - start) * i as f32 / 30.) * 8.6 * a)
                .collect();
            g.add(Shape::line(arc, s));
            if matches!(kind, Refresh) {
                line(&[(13., 1.), (9., 4.), (13., 7.)]);
            } else {
                line(&[(12., 2.), (12., 11.)]);
            }
        }
        Translate => {
            line(&[(2., 6.), (14., 6.)]);
            line(&[(8., 3.), (8., 6.)]);
            line(&[(12., 6.), (9., 12.), (3., 17.)]);
            line(&[(5., 9.), (10., 15.)]);
            line(&[(12., 21.), (17., 10.), (22., 21.)]);
            line(&[(14., 17.), (20., 17.)]);
        }
    }
}
pub fn ease(ui: &Ui, id: Id, active: bool, seconds: f32) -> f32 {
    if ui.style().animation_time <= 0. {
        return if active { 1. } else { 0. };
    }
    ui.ctx().animate_bool_with_time(id, active, seconds)
}

pub fn tool(ui: &mut Ui, r: Rect, id: &str, kind: Icon, tip: &str, t: Theme) -> bool {
    let res = ui
        .interact(r, ui.id().with(id), Sense::click())
        .on_hover_text(tip)
        .on_hover_cursor(CursorIcon::PointingHand);
    let a = ease(ui, res.id.with("over"), res.hovered(), 0.11);
    if a > 0. {
        pill(ui, r, tint(t.main, (a * 32.) as u8));
    }
    icon(
        ui,
        r.center(),
        if res.is_pointer_button_down_on() {
            17.
        } else {
            20.
        },
        kind,
        if res.hovered() { t.main } else { t.muted },
    );
    res.clicked()
}
pub fn button(
    ui: &mut Ui,
    r: Rect,
    id: &str,
    name: &str,
    glyph: Option<Icon>,
    primary: bool,
    t: Theme,
) -> bool {
    let res = ui
        .interact(r, ui.id().with(id), Sense::click())
        .on_hover_cursor(CursorIcon::PointingHand);
    let a = ease(ui, res.id.with("over"), res.hovered(), 0.1);
    let fill = if primary { t.main } else { t.soft };
    let fg = if primary { t.on } else { t.fg };
    pill(
        ui,
        if res.is_pointer_button_down_on() {
            r.shrink(1.5)
        } else {
            r
        },
        mix(fill, fg, 0.09 * a),
    );
    let mut at = r.center();
    if let Some(glyph) = glyph {
        let w = ui
            .painter()
            .layout_no_wrap(name.into(), font(14., true), fg)
            .size()
            .x;
        icon(ui, at - vec2(w / 2. + 5., 0.), 18., glyph, fg);
        at.x += 11.5;
    }
    center(ui, at, name, 14., true, fg);
    res.clicked()
}
