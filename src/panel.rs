use super::*;

pub fn edit(
    ui: &mut Ui,
    r: Rect,
    query: &mut String,
    id: &str,
    hint: &str,
    focus: &mut bool,
    t: Theme,
) -> bool {
    let response = ui.put(
        r,
        TextEdit::singleline(query)
            .id(Id::new(id))
            .desired_width(r.width())
            .font(font(19., false))
            .frame(false)
            .text_color(t.fg)
            .vertical_align(Align::Center)
            .hint_text(RichText::new(hint).color(t.muted).font(font(18., false))),
    );
    if *focus || (!response.has_focus() && !ui.input(|i| i.pointer.any_down())) {
        response.request_focus();
        *focus = false;
    }
    response.changed()
}

#[derive(Clone, Copy)]
enum Op {
    Open,
    Reveal,
    Drag,
    Copy,
    CopyPath,
    Play,
    Move,
}

impl Peeksy {
    fn perform(&mut self, ctx: &Context, index: usize, op: Op) {
        let Some(&id) = self.results.get(index) else {
            return;
        };
        let item = &self.items[id];
        let path = item.path.clone();
        let ru = self.cfg.ru();
        let ok = match op {
            Op::Open => {
                if system::open(&path) {
                    self.hide();
                    true
                } else {
                    false
                }
            }
            Op::Reveal => {
                if system::reveal(&path) {
                    self.hide();
                    true
                } else {
                    false
                }
            }
            Op::Drag => {
                let shortcut = item.kind == Kind::App;
                self.stop();
                match system::drag(self.desk.hwnd, &path, shortcut) {
                    Ok(dropped) => {
                        if dropped && !path.exists() {
                            self.index(ctx);
                        }
                        true
                    }
                    Err(_) => false,
                }
            }
            Op::Move => {
                self.stop();
                let picker = rfd::FileDialog::new().set_parent(&self.desk).set_title(tr(
                    ru,
                    "Переместить файл в папку",
                    "Move file to folder",
                ));
                if let Some(target) = picker.pick_folder() {
                    if path.parent() == Some(target.as_path()) {
                        return;
                    }
                    if system::move_file(self.desk.hwnd, &path, &target) {
                        self.notify(ctx, tr(ru, "Файл перемещён", "File moved"));
                        self.index(ctx);
                    } else {
                        self.notify(ctx, tr(ru, "Файл не перемещён", "File was not moved"));
                    }
                }
                true
            }
            Op::Copy => {
                let ok = system::copy_file(&path).is_ok();
                if ok {
                    self.notify(ctx, tr(ru, "Скопировано в буфер", "Copied to clipboard"));
                }
                ok
            }
            Op::CopyPath => {
                ctx.copy_text(path.to_string_lossy().into_owned());
                self.notify(ctx, tr(ru, "Путь скопирован", "Path copied"));
                true
            }
            Op::Play => {
                if self.playing.as_ref() == Some(&path) {
                    self.stop();
                    return;
                }
                self.stop();
                if system::play(&path) {
                    self.playing = Some(path);
                    ctx.request_repaint_after(Duration::from_millis(350));
                } else {
                    self.notify(
                        ctx,
                        tr(
                            ru,
                            "Нет предпрослушивания. Нажмите Enter для открытия",
                            "Preview unavailable. Press Enter to open",
                        ),
                    );
                }
                true
            }
        };
        if !ok {
            self.notify(
                ctx,
                tr(
                    ru,
                    "Не удалось открыть объект. Обновите список",
                    "Item unavailable. Try refreshing the list",
                ),
            );
        }
    }

    pub(super) fn library(&mut self, ui: &mut Ui) {
        let ctx = ui.ctx().clone();
        let ru = self.cfg.ru();
        let t = self.theme;
        let w = ui.max_rect().width();
        let h = ui.max_rect().height();
        let field = rect(19., 62., w - 38., 60.);
        search_field(ui, field, t);
        icon(ui, pos2(48., 92.), 24., Icon::Search, t.main);
        let hint = match self.filter {
            Kind::Music => tr(ru, "Название трека или файла", "Song or audio filename"),
            Kind::File => tr(ru, "Найти файл или папку", "Find a file or folder"),
            Kind::App => tr(ru, "Название приложения", "Find an app"),
            _ => tr(
                ru,
                "Приложения, файлы и музыка",
                "Search apps, files and music",
            ),
        };
        let mut changed = edit(
            ui,
            rect(69., 70., w - 237., 44.),
            &mut self.query,
            "query",
            hint,
            &mut self.focus,
            t,
        );
        if !self.query.is_empty()
            && tool(
                ui,
                rect(w - 168., 74., 36., 36.),
                "erase",
                Icon::Close,
                tr(ru, "Очистить", "Clear"),
                t,
            )
        {
            self.query.clear();
            changed = true;
            self.focus = true;
        }
        let screen = rect(w - 128., 70., 101., 44.);
        if button(
            ui,
            screen,
            "screen",
            tr(ru, "Экран", "Screen"),
            Some(Icon::Screen),
            true,
            t,
        ) {
            self.begin_screen(&ctx);
            return;
        }
        if ui.rect_contains_pointer(screen) {
            ui.interact(screen, Id::new("screen-tip"), Sense::hover())
                .on_hover_text(SCREEN_KEYS[self.cfg.screen_key]);
        }
        let mut x = 20.;
        for (i, (kind, title, glyph)) in [
            (Kind::All, tr(ru, "Всё", "All"), Icon::All),
            (Kind::App, tr(ru, "Приложения", "Apps"), Icon::App),
            (Kind::File, tr(ru, "Файлы", "Files"), Icon::File),
            (Kind::Music, tr(ru, "Музыка", "Music"), Icon::Music),
        ]
        .into_iter()
        .enumerate()
        {
            let width = ui
                .painter()
                .layout_no_wrap(title.to_string(), font(14., true), t.fg)
                .size()
                .x
                + if i == 0 { 35. } else { 53. };
            let r = rect(x, 135., width, 34.);
            let active = self.filter == kind;
            let response = ui
                .interact(r, Id::new(("filter", i)), Sense::click())
                .on_hover_cursor(CursorIcon::PointingHand);
            let amount = ease(ui, response.id.with("selected"), active, 0.16);
            let hover = ease(ui, response.id.with("hover"), response.hovered(), 0.11);
            let fg = mix(t.muted, t.main, amount);
            let chip = if response.is_pointer_button_down_on() {
                r.shrink(1.)
            } else {
                r
            };
            pill(ui, chip, mix(t.soft, t.select, amount.max(hover * 0.55)));
            if i > 0 {
                icon(ui, r.left_center() + vec2(20., 0.), 16., glyph, fg);
                label(ui, r.left_center() + vec2(34., 0.), title, 14., true, fg);
            } else {
                center(ui, r.center(), title, 14., true, fg);
            }
            if response.clicked() {
                self.filter = kind;
                changed = true;
                self.focus = true;
            }
            x += width + 7.;
        }
        if changed {
            self.update_results();
        }
        let count = if self.busy {
            tr(ru, "Индексация…", "Indexing…").into()
        } else if self.items.len() >= library::CAP && self.query.trim().is_empty() {
            tr(ru, "Лимит 250 000", "250,000 limit").into()
        } else if self.query.trim().is_empty() {
            tr(ru, "Недавние", "Recent").to_string()
        } else {
            format!("{} {}", tr(ru, "Найдено", "Found"), self.results.len())
        };
        ui.painter().text(
            pos2(w - 25., 152.),
            Align2::RIGHT_CENTER,
            count,
            font(13., false),
            t.muted,
        );

        let n = self.results.len();
        let rows = ((h - 220.) / 53.).floor().clamp(1., 9.) as usize;
        let rh = (h - 229.) / rows as f32;
        let mut action = None;
        let down = ctx.input(|i| i.key_pressed(Key::ArrowDown));
        let up = ctx.input(|i| i.key_pressed(Key::ArrowUp));
        if n > 0 {
            if down {
                self.cursor = (self.cursor + 1) % n;
            }
            if up {
                self.cursor = (self.cursor + n - 1) % n;
            }
            if up || down {
                if self.cursor < self.offset {
                    self.offset = self.cursor;
                }
                if self.cursor >= self.offset + rows {
                    self.offset = self.cursor + 1 - rows;
                }
            }
            if ctx.input(|i| i.key_pressed(Key::Enter)) {
                action = Some((
                    self.cursor,
                    if ctx.input(|i| i.modifiers.shift) {
                        Op::Reveal
                    } else {
                        Op::Open
                    },
                ));
            }
            if ctx.input(|i| i.modifiers.ctrl && i.key_pressed(Key::P))
                && self.items[self.results[self.cursor]].kind == Kind::Music
            {
                action = Some((self.cursor, Op::Play));
            }
            if ctx.input(copy_requested)
                && (ctx.input(|i| i.modifiers.shift)
                    || !TextEdit::load_state(&ctx, Id::new("query"))
                        .and_then(|state| state.cursor.char_range())
                        .is_some_and(|range| !range.is_empty()))
            {
                action = Some((
                    self.cursor,
                    if ctx.input(|i| i.modifiers.shift) {
                        Op::CopyPath
                    } else {
                        Op::Copy
                    },
                ));
            }
        }
        let scroll = ctx.input(|i| i.raw_scroll_delta.y);
        if scroll != 0. {
            let steps = if scroll.abs() > 80. { 3 } else { 1 };
            self.offset = if scroll < 0. {
                self.offset + steps
            } else {
                self.offset.saturating_sub(steps)
            }
            .min(n.saturating_sub(rows));
            if n > 0 {
                self.cursor = self
                    .cursor
                    .clamp(self.offset, (self.offset + rows - 1).min(n - 1));
            }
        }
        if n == 0 {
            let p = pos2(w / 2., (h + 98.) / 2.);
            icon(ui, p - vec2(0., 27.), 34., Icon::Search, t.main);
            let empty = if self.busy {
                tr(ru, "Собираю список файлов…", "Indexing filenames…")
            } else if self.items.is_empty() {
                tr(
                    ru,
                    "Выберите папки в настройках",
                    "Choose folders in Settings",
                )
            } else {
                tr(ru, "Совпадений нет", "No matches")
            };
            center(ui, p + vec2(0., 14.), empty, 19., true, t.fg);
            if !self.busy {
                center(
                    ui,
                    p + vec2(0., 41.),
                    tr(
                        ru,
                        "Проверьте имя и папки поиска",
                        "Check the spelling and your search folders",
                    ),
                    14.,
                    false,
                    t.muted,
                );
            }
        }
        for row in 0..rows.min(n.saturating_sub(self.offset)) {
            let i = row + self.offset;
            let item = &self.items[self.results[i]];
            let r = rect(15., 179. + rh * row as f32, w - 30., rh - 3.);
            let active = self.cursor == i;
            let hover = ui.rect_contains_pointer(r);
            let show = active || hover;
            let music = item.kind == Kind::Music;
            let right = if show {
                if music { 135. } else { 94. }
            } else {
                10.
            };
            let y = r.center().y;
            let active_level = ease(ui, Id::new(("highlight", row)), active, 0.11);
            let hover_level = ease(ui, Id::new(("hover", row)), hover, 0.08);
            if active_level > 0. || hover_level > 0. {
                ui.painter().rect_filled(
                    r,
                    17,
                    mix(t.soft.gamma_multiply(hover_level), t.select, active_level),
                );
            }
            let hit = ui
                .interact(
                    Rect::from_min_max(r.min, pos2(r.right() - right, r.bottom())),
                    Id::new(("row", i)),
                    Sense::click_and_drag(),
                )
                .on_hover_cursor(CursorIcon::Grab);
            if hit.drag_started_by(PointerButton::Primary) {
                self.cursor = i;
                action = Some((i, Op::Drag));
            }
            if hit.clicked_by(PointerButton::Primary) {
                self.cursor = i;
                action = Some((i, Op::Open));
            }
            hit.context_menu(|ui| {
                for (title, op) in [
                    (tr(ru, "Открыть", "Open"), Op::Open),
                    (tr(ru, "Показать в папке", "Show in folder"), Op::Reveal),
                    (tr(ru, "Копировать", "Copy item"), Op::Copy),
                    (tr(ru, "Копировать путь", "Copy path"), Op::CopyPath),
                    (tr(ru, "Переместить в папку…", "Move to folder…"), Op::Move),
                ] {
                    if matches!(op, Op::Move) && !matches!(item.kind, Kind::File | Kind::Music) {
                        continue;
                    }
                    if ui.button(title).clicked() {
                        action = Some((i, op));
                        ui.close();
                    }
                }
            });
            let middle = pos2(47., y);
            let (glyph, accent) = match item.kind {
                Kind::App => (Icon::App, 2),
                Kind::Music => (Icon::Music, 4),
                Kind::Folder => (Icon::Folder, 5),
                _ => (Icon::File, 1),
            };
            let app_icon = if item.kind == Kind::App {
                self.icons
                    .entry(item.path.clone())
                    .or_insert_with(|| {
                        system::app_icon(&item.path)
                            .map(|img| ctx.load_texture("app", img, TextureOptions::LINEAR))
                    })
                    .as_ref()
            } else {
                None
            };
            if let Some(texture) = app_icon {
                ui.painter().image(
                    texture.id(),
                    Rect::from_center_size(middle, Vec2::splat(31.)),
                    rect(0., 0., 1., 1.),
                    Color32::WHITE,
                );
            } else {
                let c = Theme::new(accent, t.dark).main;
                ui.painter().rect_filled(
                    Rect::from_center_size(middle, Vec2::splat(37.)),
                    12,
                    tint(c, 32),
                );
                icon(ui, middle, 20., glyph, c);
            }
            let width = r.right() - right - 85.;
            clipped(
                ui,
                rect(79., y - 20., width, 21.),
                &item.name,
                16.,
                true,
                t.fg,
            );
            let parent = item.path.parent().unwrap_or(&item.path);
            let path = parent.to_string_lossy();
            let short = if path.chars().count() > 42 {
                let mut tail = parent
                    .components()
                    .rev()
                    .take(3)
                    .map(|p| p.as_os_str().to_string_lossy())
                    .collect::<Vec<_>>();
                tail.reverse();
                format!("…   /   {}", tail.join("   /   "))
            } else {
                path.to_string()
            };
            clipped(
                ui,
                rect(79., y + 1., width, 19.),
                &short,
                12.5,
                false,
                t.muted,
            );
            if show {
                ui.push_id(i, |ui| {
                    if music {
                        let playing = self.playing.as_ref() == Some(&item.path);
                        let ico = if playing { Icon::Stop } else { Icon::Play };
                        if tool(
                            ui,
                            rect(w - 145., y - 18., 36., 36.),
                            "play",
                            ico,
                            tr(
                                ru,
                                "Прослушать / остановить   Ctrl+P",
                                "Preview / Stop   Ctrl+P",
                            ),
                            t,
                        ) {
                            self.cursor = i;
                            action = Some((i, Op::Play));
                        }
                    }
                    if tool(
                        ui,
                        rect(w - 104., y - 18., 36., 36.),
                        "copy",
                        Icon::Copy,
                        tr(ru, "Копировать объект", "Copy item"),
                        t,
                    ) {
                        action = Some((i, Op::Copy));
                    }
                    if tool(
                        ui,
                        rect(w - 63., y - 18., 36., 36.),
                        "reveal",
                        Icon::Folder,
                        tr(ru, "Показать в папке   Shift+Enter", "Reveal   Shift+Enter"),
                        t,
                    ) {
                        action = Some((i, Op::Reveal));
                    }
                });
            }
        }
        if n > rows {
            let track = rh * rows as f32;
            let thumb = (track * rows as f32 / n as f32).max(22.);
            let y = 179. + (track - thumb) * self.offset as f32 / (n - rows) as f32;
            pill(ui, rect(w - 10., y, 3., thumb), tint(t.muted, 110));
        }
        ui.painter()
            .hline(23.0..=w - 23., h - 44., Stroke::new(1.0_f32, t.line));
        if self.desk.registered.contains(&false) {
            label(
                ui,
                pos2(25., h - 22.),
                tr(
                    ru,
                    "Сочетание занято. Выберите другое в настройках",
                    "Shortcut in use. Choose another in Settings",
                ),
                13.,
                true,
                t.main,
            );
        } else {
            label(
                ui,
                pos2(24., h - 22.),
                tr(
                    ru,
                    "Enter   Открыть       Shift + Enter   Папка",
                    "Enter   Open       Shift + Enter   Show folder",
                ),
                13.,
                false,
                t.muted,
            );
            let tip = if self.playing.is_some() {
                tr(ru, "Играет   ·   Ctrl + P", "Playing   ·   Ctrl + P").into()
            } else {
                format!(
                    "{}    ·    {}",
                    LAUNCH_KEYS[self.cfg.shortcut], SCREEN_KEYS[self.cfg.screen_key]
                )
            };
            ui.painter().text(
                pos2(w - 25., h - 22.),
                Align2::RIGHT_CENTER,
                tip,
                font(13., true),
                t.main,
            );
        }
        if let Some((i, op)) = action {
            self.perform(&ctx, i, op);
        }
    }
}
