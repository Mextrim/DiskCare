use super::*;

pub(super) fn navigation(app: &mut App, ctx: &egui::Context) {
    egui::TopBottomPanel::top("steam-navigation")
        .show_separator_line(false)
        .frame(
            egui::Frame::new()
                .fill(c_nav())
                .inner_margin(egui::Margin::symmetric(20, 7)),
        )
        .show(ctx, |ui| {
            ui.horizontal_wrapped(|ui| {
                for (tab, label) in [
                    (Tab::Overview, "Обзор"),
                    (Tab::Cleanup, "Очистка"),
                    (Tab::Disks, "Дефрагментация"),
                    (Tab::Drivers, "Драйверы"),
                    (Tab::Applications, "Приложения"),
                    (Tab::Settings, "Настройки"),
                ] {
                    let selected = app.tab == tab;
                    let color = if selected { c_accent() } else { c_text() };
                    let galley = ui.painter().layout_no_wrap(
                        label.to_uppercase(),
                        FontId::proportional(15.0),
                        color,
                    );
                    let (r, response) = ui.allocate_exact_size(
                        egui::vec2(galley.size().x + 24.0, 34.0),
                        Sense::click(),
                    );
                    let p = ui.painter();
                    if response.hovered() {
                        p.rect_filled(r, 4, c_card());
                    }
                    p.galley(r.center() - galley.size() * 0.5, galley, color);
                    if selected {
                        p.rect_filled(
                            Rect::from_min_size(
                                r.left_bottom() - egui::vec2(0.0, 2.0),
                                egui::vec2(r.width(), 2.0),
                            ),
                            1,
                            c_accent(),
                        );
                    }
                    response.widget_info(|| {
                        egui::WidgetInfo::labeled(egui::WidgetType::Button, true, label)
                    });
                    if response.clicked() {
                        app.tab = tab;
                    }
                }
            });
        });
    egui::TopBottomPanel::top("steam-tools")
        .show_separator_line(false)
        .frame(
            egui::Frame::new()
                .fill(c_card())
                .inner_margin(egui::Margin::symmetric(20, 5)),
        )
        .show(ctx, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new("Инструменты").size(13.0).color(c_muted()));
                for (tab, name) in [(Tab::Space, "Анализ места"), (Tab::Activity, "Журнал")]
                {
                    if ui.selectable_label(app.tab == tab, name).clicked() {
                        app.tab = tab;
                    }
                }
            });
        });
    egui::TopBottomPanel::bottom("steam-status")
        .show_separator_line(false)
        .frame(
            egui::Frame::new()
                .fill(c_nav())
                .inner_margin(egui::Margin::symmetric(20, 6)),
        )
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new("●  DiskCare").size(13.0).color(c_accent()));
                ui.label(RichText::new("Локальный режим").size(13.0).color(c_muted()));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.label(
                        RichText::new(concat!("v", env!("CARGO_PKG_VERSION")))
                            .size(12.0)
                            .color(c_muted()),
                    );
                });
            });
        });
}

fn outlined(p: &egui::Painter, pos: Pos2, text: &str, size: f32, color: Color32) {
    let font = FontId::new(size, egui::FontFamily::Name("studio-bold".into()));
    for (x, y) in [(-2.0, 0.0), (2.0, 0.0), (0.0, -2.0), (0.0, 2.0)] {
        p.text(
            pos + egui::vec2(x, y),
            Align2::CENTER_CENTER,
            text,
            font.clone(),
            Color32::from_rgb(240, 244, 255),
        );
    }
    p.text(pos, Align2::CENTER_CENTER, text, font, color);
}

fn banner(app: &mut App, ui: &mut egui::Ui) {
    if !app.steam_hero_loaded {
        app.steam_hero_loaded = true;
        app.steam_hero = image::load_from_memory_with_format(
            include_bytes!("../assets/steam-frost.png"),
            image::ImageFormat::Png,
        )
        .ok()
        .map(|img| {
            let rgba = img.to_rgba8();
            let image = egui::ColorImage::from_rgba_unmultiplied(
                [rgba.width() as usize, rgba.height() as usize],
                rgba.as_raw(),
            );
            ui.ctx()
                .load_texture("steam-frost", image, egui::TextureOptions::LINEAR)
        });
    }
    let width = ui.available_width();
    let height = (width * 0.43).clamp(260.0, 480.0);
    let (r, _) = ui.allocate_exact_size(egui::vec2(width, height), Sense::hover());
    if let Some(texture) = &app.steam_hero {
        egui::Image::from_texture((texture.id(), texture.size_vec2()))
            .uv(launcher_ui::cover_uv(texture.size_vec2(), r.size()))
            .corner_radius(8)
            .paint_at(ui, r);
    } else {
        ui.painter().rect_filled(r, 8, c_card());
    }
    let p = ui.painter().with_clip_rect(r.shrink(5.0));
    if app.prefs.game_effects {
        let time = if app.prefs.reduced_motion {
            0.0
        } else {
            ui.input(|i| i.time) as f32
        };
        for i in 0..32 {
            let seed = i as f32;
            let x = (seed * 83.17 + (time * 0.5 + seed).sin() * 12.0).rem_euclid(r.width());
            let y = (seed * 47.31 + time * (8.0 + seed % 5.0 * 2.0)).rem_euclid(r.height());
            p.circle_filled(
                r.min + egui::vec2(x, y),
                1.0 + (i % 3) as f32 * 0.45,
                Color32::from_white_alpha(145),
            );
        }
        if !app.prefs.reduced_motion {
            ui.ctx().request_repaint_after(Duration::from_millis(100));
        }
    }
    if width >= 640.0 {
        let center = Pos2::new(r.left() + width * 0.75, r.top() + height * 0.38);
        let title = "DiskCare 2026-2027 Winter";
        let title_width = p
            .layout_no_wrap(
                title.into(),
                FontId::new(34.0, egui::FontFamily::Name("studio-bold".into())),
                c_text(),
            )
            .size()
            .x;
        let title_size = (34.0 * (width * 0.48 - 12.0) / title_width).min(34.0);
        outlined(
            &p,
            center - egui::vec2(0.0, 21.0),
            title,
            title_size,
            Color32::from_rgb(87, 48, 113),
        );
        outlined(
            &p,
            center + egui::vec2(0.0, 16.0),
            "Обслуживание системы",
            18.0,
            Color32::from_rgb(71, 46, 99),
        );
        let button = Rect::from_center_size(
            Pos2::new(center.x, r.bottom() - 34.0),
            egui::vec2(162.0, 36.0),
        );
        if ui
            .put(
                button,
                egui::Button::new(
                    RichText::new("Открыть очистку")
                        .size(14.0)
                        .strong()
                        .color(c_dark()),
                )
                .fill(c_accent())
                .corner_radius(4),
            )
            .clicked()
        {
            app.tab = Tab::Cleanup;
        }
    }
}

fn tile(app: &mut App, ui: &mut egui::Ui, width: f32, entry: (Tab, &str, &str, usize, Color32)) {
    let (tab, label, desc, icon, color) = entry;
    let (r, response) = ui.allocate_exact_size(egui::vec2(width, 124.0), Sense::click());
    let p = ui.painter().with_clip_rect(r);
    let base = theme::mix(
        c_card(),
        color,
        if response.hovered() { 0.27 } else { 0.14 },
    );
    p.rect_filled(r, 6, base);
    p.circle_stroke(
        Pos2::new(r.right() - 28.0, r.top() + 35.0),
        29.0,
        Stroke::new(1.0_f32, theme::mix(base, color, 0.45)),
    );
    fa_icons::paint(
        &p,
        Rect::from_center_size(
            Pos2::new(r.right() - 28.0, r.top() + 35.0),
            egui::vec2(27.0, 27.0),
        ),
        icon,
        color,
    );
    p.text(
        r.min + egui::vec2(14.0, 65.0),
        Align2::LEFT_CENTER,
        label,
        FontId::new(19.0, egui::FontFamily::Name("studio-bold".into())),
        c_text(),
    );
    p.text(
        r.min + egui::vec2(14.0, 94.0),
        Align2::LEFT_CENTER,
        desc,
        FontId::proportional(13.0),
        c_muted(),
    );
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, label));
    if response.clicked() {
        app.tab = tab;
    }
}

pub(super) fn overview(app: &mut App, ui: &mut egui::Ui) {
    banner(app, ui);
    ui.add_space(16.0);
    ui.label(heading("Инструменты DiskCare", 23.0));
    ui.add_space(6.0);
    let width = ui.available_width();
    let entries = [
        (
            Tab::Cleanup,
            "Очистка",
            "Поиск лишних файлов",
            1,
            c_accent(),
        ),
        (
            Tab::Disks,
            "Дефрагментация",
            "Оптимизация дисков",
            2,
            c_blue(),
        ),
        (Tab::Drivers, "Драйверы", "Поиск обновлений", 3, c_violet()),
    ];
    if width >= 690.0 {
        let w = (width - 2.0 * ui.spacing().item_spacing.x) / 3.0;
        ui.horizontal(|ui| {
            for entry in entries {
                tile(app, ui, w, entry);
            }
        });
    } else {
        for entry in entries {
            tile(app, ui, width, entry);
        }
    }
    ui.add_space(16.0);
    if let Some(d) = app.drives.iter().find(|d| d.letter == 'C') {
        appearance::system_card(ui, d, app.prefs.game_effects, app.prefs.reduced_motion);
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
}
