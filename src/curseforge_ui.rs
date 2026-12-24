use super::*;

fn icon_index(tab: Tab) -> usize {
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

fn tab_name(tab: Tab) -> &'static str {
    NAV_ITEMS
        .iter()
        .find(|(t, _)| *t == tab)
        .map_or("DiskCare", |(_, n)| *n)
}

pub(super) fn navigation(app: &mut App, ctx: &egui::Context) {
    egui::SidePanel::left("curseforge-rail")
        .exact_width(60.0)
        .resizable(false)
        .frame(
            egui::Frame::new()
                .fill(c_nav())
                .inner_margin(egui::Margin::symmetric(5, 9)),
        )
        .show(ctx, |ui| {
            let (r, _) =
                ui.allocate_exact_size(egui::vec2(ui.available_width(), 43.0), Sense::hover());
            egui::Image::from_texture((app.brand.id(), app.brand.size_vec2()))
                .fit_to_exact_size(egui::vec2(30.0, 30.0))
                .paint_at(
                    ui,
                    Rect::from_center_size(r.center(), egui::vec2(30.0, 30.0)),
                );
            ui.add_space(12.0);
            for (tab, label) in NAV_ITEMS {
                if tab == Tab::Settings {
                    ui.add_space(8.0);
                    ui.separator();
                    ui.add_space(5.0);
                }
                let (r, response) =
                    ui.allocate_exact_size(egui::vec2(ui.available_width(), 42.0), Sense::click());
                let selected = app.tab == tab;
                let p = ui.painter();
                if selected || response.hovered() {
                    p.rect_filled(r, 3, c_card());
                }
                if selected {
                    p.rect_filled(
                        Rect::from_min_size(r.min, egui::vec2(3.0, r.height())),
                        1,
                        c_accent(),
                    );
                }
                fa_icons::paint(
                    p,
                    Rect::from_center_size(r.center(), egui::vec2(19.0, 19.0)),
                    icon_index(tab),
                    if selected { c_accent() } else { c_muted() },
                );
                response.widget_info(|| {
                    egui::WidgetInfo::labeled(egui::WidgetType::Button, true, label)
                });
                if response.clicked() {
                    app.tab = tab;
                    app.curseforge_query.clear();
                }
                response.on_hover_text(label);
            }
        });
    if ctx.screen_rect().width() >= 1050.0
        && ctx.screen_rect().height() >= 480.0
        && matches!(app.tab, Tab::Overview | Tab::Drivers | Tab::Applications)
    {
        artwork(app, ctx);
    }
    egui::TopBottomPanel::top("curseforge-toolbar")
        .show_separator_line(false)
        .frame(
            egui::Frame::new()
                .fill(c_nav())
                .inner_margin(egui::Margin::symmetric(18, 8)),
        )
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(tab_name(app.tab))
                        .size(18.0)
                        .strong()
                        .color(c_text()),
                );
                ui.add_space(8.0);
                ui.add(
                    egui::TextEdit::singleline(&mut app.curseforge_query)
                        .hint_text("Найти раздел…")
                        .desired_width(180.0),
                );
                if !app.curseforge_query.is_empty() && icon_button(ui, 17, "Очистить поиск")
                {
                    app.curseforge_query.clear();
                }
            });
            let query = app.curseforge_query.trim().to_lowercase();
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
                    app.curseforge_query.clear();
                }
            }
        });
}

fn artwork(app: &mut App, ctx: &egui::Context) {
    if !app.curseforge_hero_loaded {
        app.curseforge_hero_loaded = true;
        app.curseforge_hero = image::load_from_memory_with_format(
            include_bytes!("../assets/curseforge-realm.jpg"),
            image::ImageFormat::Jpeg,
        )
        .ok()
        .map(|img| {
            let rgba = img.to_rgba8();
            ctx.load_texture(
                "curseforge-realm",
                egui::ColorImage::from_rgba_unmultiplied(
                    [rgba.width() as usize, rgba.height() as usize],
                    rgba.as_raw(),
                ),
                egui::TextureOptions::LINEAR,
            )
        });
    }
    egui::SidePanel::right("curseforge-art")
        .exact_width(270.0)
        .resizable(false)
        .frame(egui::Frame::new().fill(c_card()).inner_margin(0))
        .show(ctx, |ui| {
            let (r, _) = ui.allocate_exact_size(ui.available_size(), Sense::hover());
            if let Some(texture) = &app.curseforge_hero {
                egui::Image::from_texture((texture.id(), texture.size_vec2()))
                    .uv(launcher_ui::cover_uv(texture.size_vec2(), r.size()))
                    .paint_at(ui, r);
            }
            let p = ui.painter();
            for i in 0..20 {
                let top = r.top() + r.height() * (0.50 + i as f32 * 0.025);
                let bottom = r.top() + r.height() * (0.50 + (i + 1) as f32 * 0.025);
                p.rect_filled(
                    Rect::from_min_max(Pos2::new(r.left(), top), Pos2::new(r.right(), bottom)),
                    0,
                    Color32::from_black_alpha((i as f32 / 19.0 * 235.0) as u8),
                );
            }
            p.text(
                Pos2::new(r.left() + 16.0, r.bottom() - 92.0),
                Align2::LEFT_CENTER,
                "DiskCare",
                FontId::new(23.0, egui::FontFamily::Name("studio-bold".into())),
                Color32::WHITE,
            );
            p.text(
                Pos2::new(r.left() + 16.0, r.bottom() - 65.0),
                Align2::LEFT_CENTER,
                "Обслуживание системы",
                FontId::proportional(14.0),
                Color32::from_gray(215),
            );
            let button = Rect::from_min_size(
                Pos2::new(r.left() + 16.0, r.bottom() - 43.0),
                egui::vec2((r.width() - 32.0).max(0.0), 32.0),
            );
            if placed_button(
                ui,
                button,
                "curseforge-cleanup",
                egui::Button::new(RichText::new("Открыть очистку").color(c_dark()).strong())
                    .fill(c_accent())
                    .corner_radius(3),
            )
            .clicked()
            {
                app.tab = Tab::Cleanup;
            }
        });
}

pub(super) fn overview(app: &mut App, ui: &mut egui::Ui) {
    ui.label(heading("Рабочее пространство", 28.0));
    muted(ui, "Инструменты DiskCare и состояние системы.");
    ui.add_space(14.0);
    if let Some(d) = app.drives.iter().find(|d| d.letter == 'C') {
        appearance::system_card(ui, d, app.prefs.game_effects, app.prefs.reduced_motion);
        ui.add_space(16.0);
    }
    ui.label(heading("Инструменты", 22.0));
    ui.add_space(6.0);
    for (tab, description, action) in [
        (Tab::Cleanup, "Поиск временных файлов и кэша", "Открыть"),
        (Tab::Disks, "Анализ и оптимизация накопителей", "Открыть"),
        (Tab::Drivers, "Поиск и установка драйверов", "Открыть"),
        (
            Tab::Applications,
            "Установленные приложения и защита",
            "Открыть",
        ),
        (Tab::Space, "Поиск крупных файлов и папок", "Открыть"),
        (Tab::Activity, "История операций DiskCare", "Открыть"),
    ] {
        let response = egui::Frame::new()
            .fill(c_card())
            .inner_margin(10)
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    let (r, _) = ui.allocate_exact_size(egui::vec2(28.0, 34.0), Sense::hover());
                    fa_icons::paint(ui.painter(), r, icon_index(tab), c_accent());
                    ui.vertical(|ui| {
                        ui.label(RichText::new(tab_name(tab)).strong().color(c_text()));
                        ui.label(RichText::new(description).size(13.0).color(c_muted()));
                    });
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.button(action).clicked()
                    })
                    .inner
                })
                .inner
            });
        if response.inner {
            app.tab = tab;
        }
        ui.add_space(4.0);
    }
}
