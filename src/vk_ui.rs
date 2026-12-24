use super::*;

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

pub(super) fn cover(painter: &egui::Painter, rect: Rect) {
    let p = painter.with_clip_rect(rect);
    for i in 0..24 {
        let y = rect.top() + rect.height() * i as f32 / 24.0;
        let bottom = rect.top() + rect.height() * (i + 1) as f32 / 24.0;
        p.rect_filled(
            Rect::from_min_max(
                Pos2::new(rect.left(), y),
                Pos2::new(rect.right(), bottom + 0.5),
            ),
            0,
            theme::mix(
                Color32::from_rgb(6, 9, 39),
                Color32::from_rgb(9, 24, 66),
                i as f32 / 24.0,
            ),
        );
    }
    let point = |x: f32, y: f32| rect.min + egui::vec2(x * rect.width(), y * rect.height());
    for i in 0..27 {
        let n = i as f32;
        let curve = |t: f32| {
            let phase = n * 1.71;
            let wave = t * std::f32::consts::TAU * (1.0 + (i % 3) as f32 * 0.5);
            point(
                -0.18 + 1.36 * t + 0.13 * (wave * 1.7 + phase).sin(),
                0.5 + 0.30 * (wave + phase).sin()
                    + 0.32 * (t * 3.8 + n * 2.13).cos()
                    + 0.32 * (n * 1.37).sin(),
            )
        };
        let points: Vec<_> = (0..=64).map(|j| curve(j as f32 / 64.0)).collect();
        let scale = (rect.height() / 190.0).clamp(0.35, 1.3);
        p.add(egui::Shape::line(
            points.clone(),
            Stroke::new(
                3.0 * scale,
                Color32::from_rgba_unmultiplied(19, 85, 255, 24),
            ),
        ));
        p.add(egui::Shape::line(
            points,
            Stroke::new(
                if i % 5 == 0 {
                    1.3 * scale
                } else {
                    0.75 * scale
                },
                if i % 5 == 0 {
                    Color32::from_rgb(27, 128, 255)
                } else {
                    Color32::from_rgb(25, 63, 165)
                },
            ),
        ));
        if i % 4 == 0 {
            let t = 0.18 + (n * 1.31).sin().abs() * 0.62;
            let glow: Vec<_> = (0..=8)
                .map(|j| curve((t + j as f32 * 0.004).min(1.0)))
                .collect();
            p.add(egui::Shape::line(
                glow.clone(),
                Stroke::new(
                    7.0 * scale,
                    Color32::from_rgba_unmultiplied(28, 112, 255, 60),
                ),
            ));
            p.add(egui::Shape::line(
                glow,
                Stroke::new(2.4 * scale, Color32::from_rgb(60, 161, 255)),
            ));
        }
    }
}

pub(super) fn navigation(app: &mut App, ctx: &egui::Context) {
    egui::TopBottomPanel::top("vk-toolbar")
        .show_separator_line(false)
        .frame(
            egui::Frame::new()
                .fill(c_nav())
                .inner_margin(egui::Margin::symmetric(14, 6)),
        )
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                let (r, _) = ui.allocate_exact_size(egui::vec2(28.0, 28.0), Sense::hover());
                ui.painter().rect_filled(r, 7, c_accent());
                fa_icons::paint(ui.painter(), r.shrink(5.0), 2, c_dark());
                ui.label(heading("DiskCare", 17.0));
                ui.add_space(12.0);
                ui.add(
                    egui::TextEdit::singleline(&mut app.vk_query)
                        .hint_text("Найти раздел…")
                        .desired_width(200.0),
                );
                if !app.vk_query.is_empty() && icon_button(ui, 17, "Очистить поиск") {
                    app.vk_query.clear();
                }
            });
            let query = app.vk_query.trim().to_lowercase();
            if !query.is_empty() {
                let mut selected = None;
                ui.horizontal_wrapped(|ui| {
                    for (tab, label) in NAV_ITEMS {
                        if label.to_lowercase().contains(&query) && ui.button(label).clicked() {
                            selected = Some(tab);
                        }
                    }
                });
                if let Some(tab) = selected {
                    app.tab = tab;
                    app.vk_query.clear();
                }
            }
        });
    let compact = ctx.screen_rect().width() < 850.0;
    egui::SidePanel::left("vk-navigation")
        .exact_width(if compact { 56.0 } else { 190.0 })
        .resizable(false)
        .frame(
            egui::Frame::new()
                .fill(c_nav())
                .inner_margin(egui::Margin::symmetric(6, 10)),
        )
        .show(ctx, |ui| {
            egui::ScrollArea::vertical()
                .id_salt("vk-navigation-scroll")
                .show(ui, |ui| {
                    for (tab, label) in NAV_ITEMS {
                        if tab == Tab::Settings {
                            ui.add_space(6.0);
                            ui.separator();
                            ui.add_space(6.0);
                        }
                        let (r, response) = ui.allocate_exact_size(
                            egui::vec2(ui.available_width(), 37.0),
                            Sense::click(),
                        );
                        let selected = app.tab == tab;
                        let p = ui.painter();
                        if selected || response.hovered() {
                            p.rect_filled(
                                r,
                                8,
                                if selected {
                                    theme::mix(c_nav(), c_accent(), 0.17)
                                } else {
                                    c_card()
                                },
                            );
                        }
                        let center = Pos2::new(
                            if compact {
                                r.center().x
                            } else {
                                r.left() + 18.0
                            },
                            r.center().y,
                        );
                        fa_icons::paint(
                            p,
                            Rect::from_center_size(center, egui::vec2(17.0, 17.0)),
                            icon(tab),
                            if selected { c_accent() } else { c_muted() },
                        );
                        if !compact {
                            p.text(
                                Pos2::new(r.left() + 36.0, r.center().y),
                                Align2::LEFT_CENTER,
                                label,
                                FontId::proportional(15.0),
                                if selected { c_text() } else { c_muted() },
                            );
                        }
                        response.widget_info(|| {
                            egui::WidgetInfo::labeled(egui::WidgetType::Button, true, label)
                        });
                        if response.clicked() {
                            app.tab = tab;
                            app.vk_query.clear();
                        }
                        if compact {
                            response.on_hover_text(label);
                        }
                    }
                });
        });
}

fn profile(app: &mut App, ui: &mut egui::Ui) {
    let width = ui.available_width();
    let height = (width * 0.26).clamp(120.0, 220.0);
    let (r, _) = ui.allocate_exact_size(egui::vec2(width, height), Sense::hover());
    cover(ui.painter(), r);
    let (bar, _) = ui.allocate_exact_size(egui::vec2(width, 76.0), Sense::hover());
    let p = ui.painter();
    p.rect_filled(bar, 8, c_card());
    let avatar = Pos2::new(bar.left() + 44.0, bar.top() + 1.0);
    p.circle_filled(avatar, 37.0, c_nav());
    p.circle_filled(
        avatar,
        32.0,
        theme::mix(c_accent(), Color32::from_rgb(12, 35, 81), 0.65),
    );
    fa_icons::paint(
        p,
        Rect::from_center_size(avatar, egui::vec2(28.0, 28.0)),
        2,
        Color32::WHITE,
    );
    p.text(
        Pos2::new(bar.left() + 91.0, bar.top() + 24.0),
        Align2::LEFT_CENTER,
        "DiskCare",
        FontId::new(23.0, egui::FontFamily::Name("studio-bold".into())),
        c_text(),
    );
    p.text(
        Pos2::new(bar.left() + 91.0, bar.top() + 49.0),
        Align2::LEFT_CENTER,
        "Обслуживание системы",
        FontId::proportional(14.0),
        c_muted(),
    );
    if width >= 600.0 {
        let button = Rect::from_min_size(
            Pos2::new(bar.right() - 140.0, bar.top() + 22.0),
            egui::vec2(126.0, 34.0),
        );
        if placed_button(
            ui,
            button,
            "vk-settings",
            egui::Button::new("Настройки").corner_radius(7),
        )
        .clicked()
        {
            app.tab = Tab::Settings;
        }
    }
}

fn tools(ui: &mut egui::Ui) -> Option<Tab> {
    let mut selected = None;
    panel(ui, |ui| {
        ui.label(heading("Инструменты", 21.0));
        ui.add_space(6.0);
        for (tab, label) in NAV_ITEMS {
            if tab == Tab::Overview || tab == Tab::Settings {
                continue;
            }
            let (r, response) =
                ui.allocate_exact_size(egui::vec2(ui.available_width(), 39.0), Sense::click());
            let p = ui.painter();
            if response.hovered() {
                p.rect_filled(r, 6, theme::mix(c_card(), c_accent(), 0.12));
            }
            let center = Pos2::new(r.left() + 15.0, r.center().y);
            p.circle_filled(center, 13.0, theme::mix(c_card(), c_accent(), 0.20));
            fa_icons::paint(
                p,
                Rect::from_center_size(center, egui::vec2(14.0, 14.0)),
                icon(tab),
                c_accent(),
            );
            p.text(
                Pos2::new(r.left() + 36.0, r.center().y),
                Align2::LEFT_CENTER,
                label,
                FontId::proportional(15.0),
                c_text(),
            );
            response
                .widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, label));
            if response.clicked() {
                selected = Some(tab);
            }
        }
    });
    selected
}

fn system(app: &mut App, ui: &mut egui::Ui) {
    panel(ui, |ui| {
        ui.label(heading("Накопители", 21.0));
        ui.add_space(6.0);
        if app.drives.is_empty() {
            muted(
                ui,
                if app.drive_loading {
                    "Получаем сведения…"
                } else {
                    "Диски не найдены."
                },
            );
        }
        for d in &app.drives {
            ui.label(
                RichText::new(format!("Диск {}:", d.letter))
                    .strong()
                    .color(c_text()),
            );
            muted(
                ui,
                &format!("Свободно {} из {}", size(d.free), size(d.total)),
            );
            let used = if d.total == 0 {
                0.0
            } else {
                1.0 - d.free as f32 / d.total as f32
            };
            bar(ui, used, c_accent());
            ui.add_space(6.0);
        }
        if secondary(ui, "Дефрагментация", true) {
            app.tab = Tab::Disks;
        }
    });
}

pub(super) fn overview(app: &mut App, ui: &mut egui::Ui) {
    profile(app, ui);
    ui.add_space(14.0);
    let selected = if ui.available_width() >= 700.0 {
        let mut selected = None;
        ui.columns(2, |cols| {
            selected = tools(&mut cols[0]);
            system(app, &mut cols[1]);
        });
        selected
    } else {
        let selected = tools(ui);
        ui.add_space(12.0);
        system(app, ui);
        selected
    };
    if let Some(tab) = selected {
        app.tab = tab;
    }
}
