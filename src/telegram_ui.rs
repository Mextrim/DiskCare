use super::*;
use theme::Theme;

fn icon(tab: Tab) -> usize {
    match tab {
        Tab::Overview => 0,
        Tab::Cleanup => 1,
        Tab::Disks => 2,
        Tab::Drivers => 3,
        Tab::Activity => 4,
        Tab::Space => 10,
        Tab::Settings => 14,
        Tab::Applications => 13,
    }
}

fn description(tab: Tab) -> &'static str {
    match tab {
        Tab::Overview => "Состояние системы",
        Tab::Cleanup => "Временные файлы и кэш",
        Tab::Disks => "Оптимизация накопителей",
        Tab::Drivers => "Поиск обновлений",
        Tab::Activity => "История операций",
        Tab::Space => "Крупные файлы и папки",
        Tab::Settings => "Оформление и параметры",
        Tab::Applications => "Программы и защита",
    }
}

pub(super) fn wallpaper(painter: &egui::Painter, rect: Rect) {
    let p = painter.with_clip_rect(rect);
    let ink = theme::mix(
        c_bg(),
        c_text(),
        if theme::current().light() {
            0.075
        } else {
            0.09
        },
    );
    let stroke = Stroke::new(1.0_f32, ink);
    let step = 56.0;
    let rows = (rect.height() / step).ceil() as usize + 1;
    let cols = (rect.width() / step).ceil() as usize + 1;
    for row in 0..rows {
        for col in 0..cols {
            let center = rect.min
                + egui::vec2(
                    col as f32 * step + if row % 2 == 0 { 14.0 } else { 38.0 },
                    row as f32 * step + 18.0,
                );
            match (row + col * 3) % 4 {
                0 => {
                    let at = |x, y| center + egui::vec2(x, y);
                    p.add(egui::Shape::line(
                        vec![
                            at(-10.0, -3.0),
                            at(10.0, -9.0),
                            at(3.0, 9.0),
                            at(-2.0, 1.0),
                            at(-10.0, -3.0),
                        ],
                        stroke,
                    ));
                    p.line_segment([at(-2.0, 1.0), at(10.0, -9.0)], stroke);
                }
                1 => {
                    p.circle_stroke(center, 7.0, stroke);
                    p.circle_stroke(center + egui::vec2(8.0, 6.0), 3.0, stroke);
                }
                2 => {
                    let at = |x, y| center + egui::vec2(x, y);
                    p.add(egui::Shape::line(
                        vec![
                            at(0.0, -10.0),
                            at(3.0, -3.0),
                            at(10.0, 0.0),
                            at(3.0, 3.0),
                            at(0.0, 10.0),
                            at(-3.0, 3.0),
                            at(-10.0, 0.0),
                            at(-3.0, -3.0),
                            at(0.0, -10.0),
                        ],
                        stroke,
                    ));
                }
                _ => {
                    p.rect_stroke(
                        Rect::from_center_size(center, egui::vec2(15.0, 11.0)),
                        4,
                        stroke,
                        StrokeKind::Inside,
                    );
                    p.line_segment(
                        [
                            center + egui::vec2(-4.0, 0.0),
                            center + egui::vec2(4.0, 0.0),
                        ],
                        stroke,
                    );
                }
            }
        }
    }
}

pub(super) fn navigation(app: &mut App, ctx: &egui::Context) {
    let compact = ctx.screen_rect().width() < 760.0;
    egui::SidePanel::left("telegram-list")
        .exact_width(if compact { 58.0 } else { 260.0 })
        .resizable(false)
        .frame(
            egui::Frame::new()
                .fill(c_nav())
                .inner_margin(egui::Margin::symmetric(8, 8)),
        )
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                if icon_button(ui, 23, "Меню") {
                    app.telegram_menu = true;
                }
                if !compact {
                    ui.add(
                        egui::TextEdit::singleline(&mut app.telegram_query)
                            .hint_text("Поиск раздела")
                            .desired_width((ui.available_width() - 8.0).max(40.0)),
                    );
                }
            });
            ui.add_space(8.0);
            egui::ScrollArea::vertical()
                .id_salt("telegram-sections")
                .show(ui, |ui| {
                    let query = app.telegram_query.trim().to_lowercase();
                    let mut matches = 0;
                    for (tab, label) in NAV_ITEMS {
                        if !compact && !query.is_empty() && !label.to_lowercase().contains(&query) {
                            continue;
                        }
                        matches += 1;
                        let (r, response) = ui.allocate_exact_size(
                            egui::vec2(ui.available_width(), 55.0),
                            Sense::click(),
                        );
                        let selected = app.tab == tab;
                        let p = ui.painter();
                        if selected || response.hovered() || response.has_focus() {
                            p.rect_filled(
                                r,
                                7,
                                if selected {
                                    c_accent()
                                } else {
                                    theme::mix(c_card(), c_accent(), 0.12)
                                },
                            );
                        }
                        let center = Pos2::new(
                            if compact {
                                r.center().x
                            } else {
                                r.left() + 25.0
                            },
                            r.center().y,
                        );
                        let badge = if selected {
                            theme::mix(c_accent(), c_text(), 0.12)
                        } else {
                            theme::mix(c_card(), c_accent(), 0.15)
                        };
                        p.circle_filled(center, 19.0, badge);
                        fa_icons::paint(
                            p,
                            Rect::from_center_size(center, egui::vec2(17.0, 17.0)),
                            icon(tab),
                            theme::ensure_contrast(
                                if selected { c_dark() } else { c_accent() },
                                badge,
                                c_text(),
                                3.0,
                            ),
                        );
                        if !compact {
                            let fg = if selected { c_dark() } else { c_text() };
                            p.text(
                                Pos2::new(r.left() + 51.0, r.top() + 18.0),
                                Align2::LEFT_CENTER,
                                label,
                                FontId::new(15.0, egui::FontFamily::Name("studio-bold".into())),
                                fg,
                            );
                            p.text(
                                Pos2::new(r.left() + 51.0, r.top() + 38.0),
                                Align2::LEFT_CENTER,
                                description(tab),
                                FontId::proportional(12.0),
                                if selected { c_dark() } else { c_muted() },
                            );
                        }
                        response.widget_info(|| {
                            egui::WidgetInfo::labeled(egui::WidgetType::Button, true, label)
                        });
                        if response.has_focus() {
                            p.rect_stroke(
                                r.shrink(1.0),
                                7,
                                Stroke::new(1.5_f32, c_accent()),
                                StrokeKind::Inside,
                            );
                        }
                        if response.clicked() {
                            app.tab = tab;
                            app.telegram_query.clear();
                        }
                        if compact {
                            response.on_hover_text(label);
                        }
                    }
                    if matches == 0 {
                        muted(ui, "Разделы не найдены.");
                        if secondary(ui, "Очистить", true) {
                            app.telegram_query.clear();
                        }
                    }
                });
        });
    if ctx.screen_rect().width() >= 1050.0 && app.tab == Tab::Overview {
        details(app, ctx);
    }
}

fn details(app: &mut App, ctx: &egui::Context) {
    egui::SidePanel::right("telegram-details")
        .exact_width(228.0)
        .resizable(false)
        .frame(egui::Frame::new().fill(c_nav()).inner_margin(14))
        .show(ctx, |ui| {
            egui::ScrollArea::vertical()
                .id_salt("telegram-details-scroll")
                .show(ui, |ui| {
                    ui.vertical_centered(|ui| {
                        let (r, _) = ui.allocate_exact_size(egui::vec2(66.0, 66.0), Sense::hover());
                        ui.painter().circle_filled(r.center(), 33.0, c_accent());
                        fa_icons::paint(ui.painter(), r.shrink(18.0), 2, c_dark());
                        ui.label(heading("DiskCare", 20.0));
                        muted(ui, "Локальный режим");
                    });
                    ui.add_space(10.0);
                    for (tab, label) in [
                        (Tab::Cleanup, "Очистка"),
                        (Tab::Drivers, "Драйверы"),
                        (Tab::Settings, "Настройки"),
                    ] {
                        let (r, response) = ui.allocate_exact_size(
                            egui::vec2(ui.available_width(), 34.0),
                            Sense::click(),
                        );
                        let p = ui.painter();
                        p.rect_filled(
                            r,
                            7,
                            if response.hovered() {
                                theme::mix(c_card(), c_accent(), 0.12)
                            } else {
                                c_card()
                            },
                        );
                        fa_icons::paint(
                            p,
                            Rect::from_center_size(
                                Pos2::new(r.left() + 17.0, r.center().y),
                                egui::vec2(16.0, 16.0),
                            ),
                            icon(tab),
                            c_accent(),
                        );
                        p.text(
                            Pos2::new(r.left() + 33.0, r.center().y),
                            Align2::LEFT_CENTER,
                            label,
                            FontId::proportional(14.0),
                            c_text(),
                        );
                        response.widget_info(|| {
                            egui::WidgetInfo::labeled(egui::WidgetType::Button, true, label)
                        });
                        if response.has_focus() {
                            p.rect_stroke(
                                r,
                                7,
                                Stroke::new(1.5_f32, c_accent()),
                                StrokeKind::Inside,
                            );
                        }
                        if response.clicked() {
                            app.tab = tab;
                        }
                    }
                    ui.separator();
                    ui.label(heading("Накопители", 17.0));
                    for d in &app.drives {
                        ui.label(
                            RichText::new(format!("Диск {}:", d.letter))
                                .strong()
                                .color(c_text()),
                        );
                        ui.label(
                            RichText::new(format!("Свободно {}", size(d.free)))
                                .size(13.0)
                                .color(c_muted()),
                        );
                        ui.add_space(4.0);
                    }
                    if app.drives.is_empty() {
                        muted(ui, "Нет данных о дисках.");
                    }
                    if secondary(ui, "Все диски", true) {
                        app.tab = Tab::Disks;
                    }
                    ui.separator();
                    ui.label(
                        RichText::new(concat!("Версия ", env!("CARGO_PKG_VERSION")))
                            .size(12.0)
                            .color(c_muted()),
                    );
                });
        });
}

pub(super) fn overview(app: &mut App, ui: &mut egui::Ui) {
    let width = ui.available_width();
    egui::Frame::new()
        .fill(c_card())
        .corner_radius(10)
        .inner_margin(12)
        .show(ui, |ui| {
            ui.set_min_width((width - 24.0).max(0.0));
            ui.horizontal(|ui| {
                let (r, _) = ui.allocate_exact_size(egui::vec2(18.0, 18.0), Sense::hover());
                fa_icons::paint(ui.painter(), r, 2, c_accent());
                ui.label(
                    RichText::new("Состояние системы")
                        .strong()
                        .color(c_accent()),
                );
            });
            if let Some(d) = app.drives.iter().find(|d| d.letter == 'C') {
                muted(
                    ui,
                    &format!("Диск C: · свободно {} из {}", size(d.free), size(d.total)),
                );
            } else {
                muted(
                    ui,
                    if app.drive_loading {
                        "Получаем сведения о дисках…"
                    } else {
                        "Диск C: недоступен."
                    },
                );
            }
        });
    ui.add_space(12.0);
    for (tab, label) in NAV_ITEMS {
        if matches!(tab, Tab::Overview | Tab::Settings) {
            continue;
        }
        let w = ui.available_width();
        let card = egui::Frame::new()
            .fill(c_card())
            .corner_radius(12)
            .inner_margin(12)
            .show(ui, |ui| {
                ui.set_min_width((w - 24.0).max(0.0));
                ui.horizontal(|ui| {
                    let (r, _) = ui.allocate_exact_size(egui::vec2(32.0, 32.0), Sense::hover());
                    ui.painter().circle_filled(
                        r.center(),
                        16.0,
                        theme::mix(c_card(), c_accent(), 0.17),
                    );
                    fa_icons::paint(ui.painter(), r.shrink(7.0), icon(tab), c_accent());
                    ui.vertical(|ui| {
                        ui.label(RichText::new(label).strong().color(c_accent()));
                        ui.label(RichText::new(description(tab)).size(13.0).color(c_muted()));
                    });
                });
                ui.separator();
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Открыть раздел").color(c_accent()));
                    let (r, _) = ui.allocate_exact_size(egui::vec2(12.0, 16.0), Sense::hover());
                    fa_icons::paint(ui.painter(), r, 18, c_accent());
                });
            });
        let response = card.response.interact(Sense::click());
        response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, label));
        if response.hovered() || response.has_focus() {
            ui.painter().rect_stroke(
                response.rect,
                12,
                Stroke::new(1.5_f32, c_accent()),
                StrokeKind::Inside,
            );
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        if response.clicked() {
            app.tab = tab;
        }
        ui.add_space(9.0);
    }
}

pub(super) fn menu(app: &mut App, ctx: &egui::Context) {
    let screen = ctx.screen_rect();
    let origin = Pos2::new(screen.left(), screen.top() + 48.0);
    let size = egui::vec2(screen.width(), (screen.height() - 48.0).max(0.0));
    let drawer = Rect::from_min_size(origin, egui::vec2(260.0_f32.min(size.x), size.y));
    let mut choice = None;
    egui::Area::new(egui::Id::new("telegram-menu-overlay"))
        .order(egui::Order::Foreground)
        .fixed_pos(origin)
        .movable(false)
        .show(ctx, |ui| {
            let (background, _) = ui.allocate_exact_size(size, Sense::click());
            ui.painter()
                .rect_filled(background, 0, Color32::from_black_alpha(110));
            ui.painter().rect_filled(drawer, 0, c_nav());
            let mut child = ui.new_child(
                egui::UiBuilder::new()
                    .max_rect(drawer.shrink(15.0))
                    .layout(Layout::top_down(Align::Min)),
            );
            egui::ScrollArea::vertical()
                .id_salt("telegram-drawer-scroll")
                .show(&mut child, |ui| {
                    ui.horizontal(|ui| {
                        let (r, _) = ui.allocate_exact_size(egui::vec2(38.0, 38.0), Sense::hover());
                        ui.painter().circle_filled(r.center(), 19.0, c_accent());
                        fa_icons::paint(ui.painter(), r.shrink(10.0), 2, c_dark());
                        ui.label(heading("DiskCare", 22.0));
                    });
                    ui.label(
                        RichText::new("Локальное приложение")
                            .size(13.0)
                            .color(c_muted()),
                    );
                    ui.separator();
                    for (tab, label) in NAV_ITEMS {
                        let (r, response) = ui.allocate_exact_size(
                            egui::vec2(ui.available_width(), 36.0),
                            Sense::click(),
                        );
                        let p = ui.painter();
                        if response.hovered() {
                            p.rect_filled(r, 6, c_card());
                        }
                        fa_icons::paint(
                            p,
                            Rect::from_center_size(
                                Pos2::new(r.left() + 13.0, r.center().y),
                                egui::vec2(17.0, 17.0),
                            ),
                            icon(tab),
                            c_accent(),
                        );
                        p.text(
                            Pos2::new(r.left() + 34.0, r.center().y),
                            Align2::LEFT_CENTER,
                            label,
                            FontId::proportional(15.0),
                            c_text(),
                        );
                        response.widget_info(|| {
                            egui::WidgetInfo::labeled(egui::WidgetType::Button, true, label)
                        });
                        if response.clicked() {
                            app.tab = tab;
                            app.telegram_menu = false;
                            app.telegram_query.clear();
                        }
                    }
                    ui.separator();
                    let mut dark = theme::current() == Theme::TelegramDark;
                    if ui.checkbox(&mut dark, "Ночной режим").changed() {
                        choice = Some(if dark {
                            Theme::TelegramDark
                        } else {
                            Theme::TelegramLight
                        });
                        app.telegram_menu = false;
                    }
                });
        });
    if ctx.input(|i| {
        i.key_pressed(egui::Key::Escape)
            || (i.pointer.any_click()
                && i.pointer
                    .interact_pos()
                    .is_some_and(|p| !drawer.contains(p)))
    }) {
        app.telegram_menu = false;
    }
    if let Some(theme) = choice {
        app.apply_theme(theme, ctx);
    }
}
