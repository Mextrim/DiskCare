use super::*;

const SECTIONS: [(Tab, &str, usize); 8] = [
    (Tab::Overview, "Обзор", 0),
    (Tab::Cleanup, "Очистка", 1),
    (Tab::Disks, "Дефрагментация", 2),
    (Tab::Drivers, "Драйверы", 3),
    (Tab::Applications, "Приложения", 13),
    (Tab::Space, "Анализ места", 10),
    (Tab::Activity, "Журнал", 4),
    (Tab::Settings, "Настройки", 14),
];

pub(super) fn navigation(app: &mut App, ctx: &egui::Context) {
    let narrow = ctx.screen_rect().width() < 760.0;
    egui::SidePanel::left("steam-client-sidebar")
        .exact_width(if narrow { 52.0 } else { 220.0 })
        .resizable(false)
        .frame(egui::Frame::new().fill(c_nav()).inner_margin(0))
        .show(ctx, |ui| {
            ui.add_space(16.0);
            if !narrow {
                ui.add_space(18.0);
                ui.horizontal(|ui| {
                    ui.add_space(22.0);
                    ui.label(
                        RichText::new("DISKCARE")
                            .size(14.0)
                            .strong()
                            .color(c_accent()),
                    );
                });
                ui.add_space(10.0);
            }
            egui::ScrollArea::vertical()
                .id_salt("steam-client-nav")
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    for (tab, label, icon) in SECTIONS {
                        if tab == Tab::Settings {
                            ui.add_space(8.0);
                            ui.separator();
                            ui.add_space(8.0);
                        }
                        let (r, response) = ui.allocate_exact_size(
                            egui::vec2(
                                ui.available_width(),
                                if app.prefs.compact { 34.0 } else { 40.0 },
                            ),
                            Sense::click(),
                        );
                        let selected = app.tab == tab;
                        let p = ui.painter();
                        if selected || response.hovered() {
                            p.rect_filled(
                                r,
                                0,
                                if selected {
                                    theme::mix(c_nav(), c_text(), 0.13)
                                } else {
                                    theme::mix(c_nav(), c_text(), 0.07)
                                },
                            );
                        }
                        let center =
                            Pos2::new(r.left() + if narrow { 26.0 } else { 29.0 }, r.center().y);
                        fa_icons::paint(
                            p,
                            Rect::from_center_size(center, egui::vec2(17.0, 17.0)),
                            icon,
                            if selected { c_text() } else { c_muted() },
                        );
                        if !narrow {
                            p.text(
                                Pos2::new(r.left() + 55.0, r.center().y),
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
                        }
                        if narrow {
                            response.on_hover_text(label);
                        }
                    }
                });
        });
}

fn action_tile(app: &mut App, ui: &mut egui::Ui, width: f32, tab: Tab, label: &str, icon: usize) {
    let (r, response) = ui.allocate_exact_size(egui::vec2(width, 112.0), Sense::click());
    let p = ui.painter().with_clip_rect(r);
    p.rect_filled(
        r,
        2,
        if response.hovered() {
            theme::mix(c_card(), c_text(), 0.07)
        } else {
            c_card()
        },
    );
    fa_icons::paint(
        &p,
        Rect::from_center_size(
            Pos2::new(r.center().x, r.top() + 32.0),
            egui::vec2(27.0, 27.0),
        ),
        icon,
        c_text(),
    );
    p.text(
        Pos2::new(r.center().x, r.top() + 66.0),
        Align2::CENTER_CENTER,
        label,
        FontId::proportional(16.0),
        c_text(),
    );
    let description = match tab {
        Tab::Cleanup => "Поиск лишних файлов",
        Tab::Disks => "Обслуживание дисков",
        Tab::Drivers => "Поиск обновлений",
        _ => "",
    };
    p.text(
        Pos2::new(r.center().x, r.top() + 87.0),
        Align2::CENTER_CENTER,
        description,
        FontId::proportional(13.0),
        c_muted(),
    );
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, label));
    if response.clicked() {
        app.tab = tab;
    }
}

fn row(ui: &mut egui::Ui, title: &str, value: &str, action: &str) -> bool {
    let mut clicked = false;
    egui::Frame::new()
        .fill(c_card())
        .corner_radius(2)
        .inner_margin(egui::Margin::symmetric(16, 8))
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.label(RichText::new(title).size(16.0).color(c_text()));
                ui.label(RichText::new(value).size(14.0).color(c_muted()));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    clicked = ui
                        .add(
                            egui::Button::new(RichText::new(action).size(14.0).color(c_text()))
                                .fill(theme::mix(c_card(), c_text(), 0.08))
                                .corner_radius(2),
                        )
                        .clicked();
                });
            });
        });
    clicked
}

pub(super) fn overview(app: &mut App, ui: &mut egui::Ui) {
    app.header(
        ui,
        "Обзор",
        "Обслуживание накопителей и инструменты DiskCare.",
    );
    let actions = [
        (Tab::Cleanup, "Очистка", 1),
        (Tab::Disks, "Дефрагментация", 2),
        (Tab::Drivers, "Драйверы", 3),
    ];
    let width = ui.available_width();
    if width >= 540.0 {
        let w = (width - 2.0 * ui.spacing().item_spacing.x) / 3.0;
        ui.horizontal(|ui| {
            for (tab, label, icon) in actions {
                action_tile(app, ui, w, tab, label, icon);
            }
        });
    } else {
        for (tab, label, icon) in actions {
            action_tile(app, ui, width, tab, label, icon);
        }
    }
    ui.add_space(8.0);
    let disk = app
        .drives
        .iter()
        .find(|d| d.letter == 'C')
        .map(|d| format!("Свободно {} из {}", size(d.free), size(d.total)))
        .unwrap_or_else(|| {
            if app.drive_loading {
                "Получаем сведения…".into()
            } else {
                "Недоступен".into()
            }
        });
    if row(ui, "Диск C:", &disk, "Все диски") {
        app.tab = Tab::Disks;
    }
    if row(ui, "Приложения", "Удаление и автозагрузка", "Открыть")
    {
        app.tab = Tab::Applications;
    }
    if row(ui, "Оформление", theme::current().name(), "Изменить") {
        app.settings_section = settings_ui::Section::Appearance;
        app.tab = Tab::Settings;
    }
    if row(ui, "Журнал", "События текущего сеанса", "Открыть") {
        app.tab = Tab::Activity;
    }
}
