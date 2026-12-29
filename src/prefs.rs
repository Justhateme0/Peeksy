use super::*;

fn segments(ui: &mut Ui, r: Rect, id: &str, items: &[&str], value: &mut usize, t: Theme) -> bool {
    pill(ui, r, t.soft);
    let mut changed = false;
    let width = (r.width() - 6.) / items.len() as f32;
    let active = *value as f32;
    let offset = if ui.style().animation_time > 0. {
        ui.ctx()
            .animate_value_with_time(Id::new((id, "thumb")), active, 0.17)
    } else {
        active
    };
    let thumb = rect(
        r.left() + 3. + width * offset,
        r.top() + 3.,
        width,
        r.height() - 6.,
    );
    pill(ui, thumb, t.main);
    for (i, text) in items.iter().enumerate() {
        let cell = rect(
            r.left() + 3. + width * i as f32,
            r.top() + 3.,
            width,
            r.height() - 6.,
        );
        let resp = ui
            .interact(cell, Id::new((id, i)), Sense::click())
            .on_hover_cursor(CursorIcon::PointingHand);
        let selected = *value == i;
        if resp.clicked() && !selected {
            *value = i;
            changed = true;
        }
        if !selected && resp.hovered() {
            pill(ui, cell, tint(t.main, 24));
        }
        center(ui, cell.center(), text, 14., true, t.fg);
        ui.painter()
            .with_clip_rect(thumb.intersect(ui.clip_rect()))
            .text(
                cell.center(),
                Align2::CENTER_CENTER,
                text,
                font(14., true),
                t.on,
            );
    }
    changed
}
impl Peeksy {
    pub(super) fn settings(&mut self, ui: &mut Ui) {
        let t = self.theme;
        let ru = self.cfg.ru();
        let h = ui.max_rect().height();
        let w = ui.max_rect().width();
        let ctx = ui.ctx().clone();
        let mut changed = false;
        let previous_blur = self.cfg.blur;
        let mut reindex = false;
        segments(
            ui,
            rect(22., 64., w - 44., 46.),
            "category",
            if ru {
                &["Внешний вид", "Папки", "Клавиши и OCR"]
            } else {
                &["Appearance", "Folders", "Shortcuts & OCR"]
            },
            &mut self.preferences,
            t,
        );
        match self.preferences {
            0 => {
                label(
                    ui,
                    pos2(30., 144.),
                    tr(ru, "Цветовая палитра", "Color palette"),
                    18.,
                    true,
                    t.fg,
                );
                let sw = (w - 60. - 5. * 9.) / 6.;
                for i in 0..6 {
                    let r = rect(30. + (sw + 9.) * (i as f32), 163., sw, 92.);
                    let response = ui
                        .interact(r, Id::new(("color", i)), Sense::click())
                        .on_hover_cursor(CursorIcon::PointingHand);
                    if response.clicked() {
                        self.cfg.palette = i;
                        changed = true;
                    }
                    let active = self.cfg.palette == i;
                    let p = Theme::new(i, t.dark);
                    ui.painter().rect_filled(
                        r,
                        22,
                        if active || response.hovered() {
                            p.select
                        } else {
                            t.soft
                        },
                    );
                    let pop = ease(ui, Id::new(("selected-seed", i)), active, 0.16);
                    let at = r.center() - vec2(0., 10. + 3. * pop);
                    let (light, dark) = SEEDS[i];
                    ui.painter().circle_filled(at, 23. + 2. * pop, rgb(light));
                    ui.painter()
                        .circle_filled(at + vec2(-9., 6.), 12., rgb(dark));
                    ui.painter().circle_filled(
                        at + vec2(10., 7.),
                        9.,
                        rgb(light).lerp_to_gamma(Color32::WHITE, 0.65),
                    );
                    if active {
                        ui.painter().rect_stroke(
                            r,
                            22,
                            Stroke::new(1.7_f32, t.main),
                            StrokeKind::Inside,
                        );
                        ui.painter().circle_filled(at, 11. + 4. * pop, p.on);
                        icon(ui, at, 14. + 5. * pop, Icon::Check, p.main);
                    }
                    let names = if ru {
                        ["Матча", "Мята", "Небо", "Сирень", "Пион", "Персик"]
                    } else {
                        ["Matcha", "Mint", "Sky", "Lilac", "Peony", "Peach"]
                    };
                    center(
                        ui,
                        r.center() + vec2(0., 31.),
                        names[i],
                        13.5,
                        true,
                        if active { p.main } else { t.fg },
                    );
                }
                label(
                    ui,
                    pos2(30., 286.),
                    tr(ru, "Оформление", "Theme"),
                    16.,
                    true,
                    t.fg,
                );
                changed |= segments(
                    ui,
                    rect(w - 454., 267., 424., 38.),
                    "light",
                    if ru {
                        &["Система", "Светлое", "Тёмное"]
                    } else {
                        &["System", "Light", "Dark"]
                    },
                    &mut self.cfg.mode,
                    t,
                );
                label(
                    ui,
                    pos2(30., 333.),
                    tr(ru, "Язык интерфейса", "Interface language"),
                    16.,
                    true,
                    t.fg,
                );
                changed |= segments(
                    ui,
                    rect(w - 454., 314., 424., 38.),
                    "language",
                    if ru {
                        &["Система", "Русский", "English"]
                    } else {
                        &["System", "Русский", "English"]
                    },
                    &mut self.cfg.language,
                    t,
                );
                label(
                    ui,
                    pos2(30., 380.),
                    tr(ru, "Анимации", "Animations"),
                    16.,
                    true,
                    t.fg,
                );
                changed |= segments(
                    ui,
                    rect(w - 454., 361., 424., 38.),
                    "motion",
                    if ru {
                        &["Система", "Вкл", "Выкл"]
                    } else {
                        &["System", "On", "Off"]
                    },
                    &mut self.cfg.motion,
                    t,
                );
                label(
                    ui,
                    pos2(30., 427.),
                    tr(ru, "Размытие фона", "Background blur"),
                    16.,
                    true,
                    t.fg,
                );
                changed |= segments(
                    ui,
                    rect(w - 454., 408., 424., 38.),
                    "blur",
                    if ru {
                        &["Выкл", "Лёгкое", "Среднее", "Сильное"]
                    } else {
                        &["Off", "Light", "Medium", "Strong"]
                    },
                    &mut self.cfg.blur,
                    t,
                );
            }
            1 => {
                label(
                    ui,
                    pos2(30., 144.),
                    tr(ru, "Папки поиска", "Search folders"),
                    18.,
                    true,
                    t.fg,
                );
                if button(
                    ui,
                    rect(w - 177., 125., 147., 38.),
                    "add",
                    tr(ru, "Добавить", "Add folder"),
                    Some(Icon::Plus),
                    true,
                    t,
                ) {
                    let picker = rfd::FileDialog::new().set_parent(&self.desk).set_title(tr(
                        ru,
                        "Папка поиска",
                        "Search folder",
                    ));
                    if let Some(paths) = picker.pick_folders() {
                        for path in paths {
                            if !self.cfg.folders.contains(&path) {
                                self.cfg.folders.push(path);
                                reindex = true;
                            }
                        }
                    }
                }
                let mut remove = None;
                ui.scope_builder(
                    UiBuilder::new().max_rect(rect(26., 178., w - 52., 196.)),
                    |ui| {
                        ScrollArea::vertical()
                            .id_salt("paths")
                            .auto_shrink([false, false])
                            .show(ui, |ui| {
                                for (i, path) in self.cfg.folders.iter().enumerate() {
                                    let (_, r) = ui.allocate_space(vec2(w - 68., 43.));
                                    ui.painter().rect_filled(r, 14, t.soft);
                                    icon(
                                        ui,
                                        r.left_center() + vec2(24., 0.),
                                        18.,
                                        Icon::Folder,
                                        t.main,
                                    );
                                    clipped(
                                        ui,
                                        r.shrink2(vec2(46., 0.)),
                                        &path.to_string_lossy(),
                                        14.,
                                        false,
                                        t.fg,
                                    );
                                    if tool(
                                        ui,
                                        Rect::from_center_size(
                                            r.right_center() - vec2(22., 0.),
                                            Vec2::splat(33.),
                                        ),
                                        &format!("remove{i}"),
                                        Icon::Close,
                                        tr(ru, "Исключить из поиска", "Remove from search"),
                                        t,
                                    ) {
                                        remove = Some(i);
                                    }
                                }
                            });
                    },
                );
                if let Some(i) = remove {
                    self.cfg.folders.remove(i);
                    reindex = true;
                }
                label(
                    ui,
                    pos2(30., 411.),
                    tr(ru, "Приложения из меню «Пуск»", "Start menu apps"),
                    16.,
                    true,
                    t.fg,
                );
                let mut value = usize::from(self.cfg.apps);
                if segments(
                    ui,
                    rect(w - 222., 391., 192., 40.),
                    "apps",
                    if ru {
                        &["Выкл", "Вкл"]
                    } else {
                        &["Off", "On"]
                    },
                    &mut value,
                    t,
                ) {
                    self.cfg.apps = value == 1;
                    reindex = true;
                }
            }
            _ => {
                for (i, (caption, names, choice)) in [
                    (
                        tr(ru, "Открыть Peeksy", "Open Peeksy"),
                        LAUNCH_KEYS,
                        &mut self.cfg.shortcut,
                    ),
                    (
                        tr(ru, "Поиск на экране", "Find on screen"),
                        SCREEN_KEYS,
                        &mut self.cfg.screen_key,
                    ),
                ]
                .into_iter()
                .enumerate()
                {
                    let y = 140. + i as f32 * 96.;
                    label(ui, pos2(30., y), caption, 16., true, t.fg);
                    if !self.desk.registered[i] {
                        label(
                            ui,
                            pos2(255., y),
                            tr(ru, "Занято другим приложением", "In use by another app"),
                            14.,
                            true,
                            t.main,
                        );
                    }
                    changed |= segments(
                        ui,
                        rect(26., y + 18., w - 52., 44.),
                        caption,
                        &names,
                        choice,
                        t,
                    );
                }
                label(
                    ui,
                    pos2(30., 332.),
                    tr(ru, "Распознавание текста", "Text recognition"),
                    16.,
                    true,
                    t.fg,
                );
                changed |= segments(
                    ui,
                    rect(26., 350., w - 52., 44.),
                    "ocr",
                    &["RU + EN", "Русский", "English"],
                    &mut self.cfg.ocr,
                    t,
                );
                label(
                    ui,
                    pos2(30., 418.),
                    tr(
                        ru,
                        "Используются языковые пакеты Windows. Снимки не сохраняются.",
                        "Uses Windows language packs. Screenshots are never saved.",
                    ),
                    13.5,
                    false,
                    t.muted,
                );
            }
        }
        if changed || reindex {
            if self.cfg.blur != previous_blur {
                if self.cfg.blur == 0 {
                    self.backdrop = None;
                } else if let Some(glass) = self.backdrop.as_mut() {
                    glass.set_strength(self.cfg.blur);
                } else {
                    self.capture_backdrop(&ctx, &system::window_monitor(self.desk.hwnd));
                }
            }
            self.apply_theme(&ctx);
            self.desk.bind(&self.cfg);
            if self.cfg.save().is_err() {
                self.notify(
                    &ctx,
                    tr(
                        ru,
                        "Не удалось сохранить настройки",
                        "Could not save settings",
                    ),
                );
            }
            if reindex {
                self.index(&ctx);
            }
            ctx.request_repaint();
        }
        ui.painter()
            .hline(24.0..=w - 24., h - 63., Stroke::new(1.0_f32, t.line));
        let status = format!(
            concat!("Peeksy  ", env!("CARGO_PKG_VERSION"), "   ·   {} {}"),
            self.items.len(),
            tr(ru, "в индексе", "indexed")
        );
        label(ui, pos2(30., h - 32.), &status, 13., false, t.muted);
        if button(
            ui,
            rect(w - 201., h - 51., 177., 37.),
            "exit",
            tr(ru, "Выйти из Peeksy", "Quit Peeksy"),
            Some(Icon::Power),
            false,
            t,
        ) {
            ctx.send_viewport_cmd(ViewportCommand::Close);
        }
    }
}
