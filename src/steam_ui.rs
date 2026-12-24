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

fn nav_button(app: &mut App, ui: &mut egui::Ui, tab: Tab, label: &str, small: bool) {
    let font = FontId::proportional(if small { 14.0 } else { 15.0 });
    let galley = ui.painter().layout_no_wrap(label.into(), font, c_text());
    let height = if small { 30.0 } else { 38.0 };
    let (r, response) = ui.allocate_exact_size(
        egui::vec2(galley.size().x + if small { 38.0 } else { 46.0 }, height),
        Sense::click(),
    );
    let selected = app.tab == tab;
    let p = ui.painter();
    if selected || response.hovered() {
        p.rect_filled(
            r,
            7,
            theme::mix(c_nav(), c_accent(), if selected { 0.19 } else { 0.09 }),
        );
    }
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
    let center = Pos2::new(r.left() + if small { 15.0 } else { 19.0 }, r.center().y);
    fa_icons::paint(
        p,
        Rect::from_center_size(center, egui::vec2(15.0, 15.0)),
        icon(tab),
        if selected { c_accent() } else { c_muted() },
    );
    p.galley_with_override_text_color(
        Pos2::new(center.x + 13.0, r.center().y - galley.size().y * 0.5),
        galley,
        if selected { c_accent() } else { c_text() },
    );
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, label));
    if response.clicked() {
        app.tab = tab;
    }
}

pub(super) fn navigation(app: &mut App, ctx: &egui::Context) {
    egui::TopBottomPanel::top("steam-navigation")
        .show_separator_line(false)
        .frame(
            egui::Frame::new()
                .fill(c_nav())
                .inner_margin(egui::Margin::symmetric(16, 5)),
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
                    nav_button(app, ui, tab, label, false);
                }
            });
        });
    egui::TopBottomPanel::top("steam-tools")
        .show_separator_line(false)
        .frame(
            egui::Frame::new()
                .fill(c_card())
                .inner_margin(egui::Margin::symmetric(16, 3)),
        )
        .show(ctx, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new("Инструменты").size(13.0).color(c_muted()));
                nav_button(app, ui, Tab::Space, "Анализ места", true);
                nav_button(app, ui, Tab::Activity, "Журнал", true);
            });
        });
    egui::TopBottomPanel::bottom("steam-status")
        .show_separator_line(false)
        .frame(
            egui::Frame::new()
                .fill(c_nav())
                .inner_margin(egui::Margin::symmetric(20, 5)),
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

// A transparent-to-navy shade keeps the illustration visible behind readable text.
fn shade(p: &egui::Painter, r: Rect) {
    let mut mesh = egui::Mesh::default();
    let radius = 10.0_f32;
    for i in 0..=48 {
        let t = i as f32 / 48.0;
        let x = r.left() + r.width() * (0.38 + 0.62 * t);
        let u = (x - r.left()) / r.width();
        let fade = ((u - 0.38) / 0.30).clamp(0.0, 1.0);
        let alpha = (fade * fade * (3.0 - 2.0 * fade) * 224.0) as u8;
        let edge = (r.right() - x).min(x - r.left());
        let inset = if edge < radius {
            radius - (radius * radius - (radius - edge).powi(2)).max(0.0).sqrt()
        } else {
            0.0
        };
        let color = Color32::from_rgba_unmultiplied(15, 27, 47, alpha);
        mesh.colored_vertex(Pos2::new(x, r.top() + inset), color);
        mesh.colored_vertex(Pos2::new(x, r.bottom() - inset), color);
        if i > 0 {
            let n = i * 2;
            mesh.add_triangle(n - 2, n - 1, n);
            mesh.add_triangle(n - 1, n + 1, n);
        }
    }
    p.add(egui::Shape::mesh(mesh));
}

fn banner(app: &mut App, ui: &mut egui::Ui) {
    if !app.steam_hero_loaded {
        app.steam_hero_loaded = true;
        app.steam_hero = image::load_from_memory_with_format(
            include_bytes!("../assets/steam-frost.jpg"),
            image::ImageFormat::Jpeg,
        )
        .ok()
        .map(|img| {
            let rgba = img.to_rgba8();
            ui.ctx().load_texture(
                "steam-frost",
                egui::ColorImage::from_rgba_unmultiplied(
                    [rgba.width() as usize, rgba.height() as usize],
                    rgba.as_raw(),
                ),
                egui::TextureOptions::LINEAR,
            )
        });
    }
    let width = ui.available_width();
    let height = (width * 0.34).clamp(270.0, 365.0);
    let (r, _) = ui.allocate_exact_size(egui::vec2(width, height), Sense::hover());
    if let Some(texture) = &app.steam_hero {
        egui::Image::from_texture((texture.id(), texture.size_vec2()))
            .uv(launcher_ui::cover_uv(texture.size_vec2(), r.size()))
            .corner_radius(10)
            .paint_at(ui, r);
    } else {
        ui.painter().rect_filled(r, 10, c_card());
    }
    let p = ui.painter().with_clip_rect(r);
    shade(&p, r);
    if app.prefs.game_effects {
        let time = if app.prefs.reduced_motion {
            0.0
        } else {
            ui.input(|i| i.time) as f32
        };
        for i in 0..24 {
            let seed = i as f32;
            let x = (seed * 83.17 + (time * 0.5 + seed).sin() * 12.0).rem_euclid(r.width() * 0.46);
            let y = (seed * 47.31 + time * (8.0 + seed % 5.0 * 2.0)).rem_euclid(r.height());
            p.circle_filled(
                r.min + egui::vec2(x, y),
                1.0 + (i % 3) as f32 * 0.4,
                Color32::from_white_alpha(145),
            );
        }
        if !app.prefs.reduced_motion {
            ui.ctx().request_repaint_after(Duration::from_millis(100));
        }
    }
    let left = r.left() + width * 0.55;
    let available = (r.right() - left - 22.0).max(1.0);
    let badge = Rect::from_min_size(
        Pos2::new(left, r.top() + height * 0.17),
        egui::vec2(118.0, 25.0),
    );
    p.rect_filled(badge, 12, Color32::from_rgba_unmultiplied(92, 175, 235, 65));
    p.text(
        badge.center(),
        Align2::CENTER_CENTER,
        "STEAM FROST",
        FontId::proportional(11.0),
        Color32::from_rgb(204, 237, 255),
    );
    let title = "DiskCare 2026-2027 Winter";
    let font = |s| FontId::new(s, egui::FontFamily::Name("studio-bold".into()));
    let measured = p
        .layout_no_wrap(title.into(), font(32.0), Color32::WHITE)
        .size()
        .x;
    let title_size = (32.0 * available / measured.max(1.0)).clamp(18.0, 32.0);
    p.text(
        Pos2::new(left, r.top() + height * 0.40),
        Align2::LEFT_CENTER,
        title,
        font(title_size),
        Color32::WHITE,
    );
    p.text(
        Pos2::new(left, r.top() + height * 0.54),
        Align2::LEFT_CENTER,
        "Обслуживание системы",
        FontId::proportional(16.0),
        Color32::from_rgb(207, 226, 244),
    );
    let button = Rect::from_min_size(
        Pos2::new(left, r.top() + height * 0.70),
        egui::vec2(available.min(160.0), 38.0),
    );
    if placed_button(
        ui,
        button,
        "steam-cleanup",
        egui::Button::new(
            RichText::new("Открыть очистку")
                .size(14.0)
                .strong()
                .color(c_dark()),
        )
        .fill(c_accent())
        .corner_radius(8),
    )
    .clicked()
    {
        app.tab = Tab::Cleanup;
    }
    if available >= 265.0 {
        let button = Rect::from_min_size(
            Pos2::new(button.right() + 8.0, button.top()),
            egui::vec2(94.0, 38.0),
        );
        if placed_button(
            ui,
            button,
            "steam-disks",
            egui::Button::new(RichText::new("Диски").color(Color32::WHITE))
                .fill(Color32::from_rgb(39, 61, 83))
                .corner_radius(8),
        )
        .clicked()
        {
            app.tab = Tab::Disks;
        }
    }
}

fn tile(app: &mut App, ui: &mut egui::Ui, width: f32, entry: (Tab, &str, &str, Color32)) {
    let (tab, label, desc, color) = entry;
    let (r, response) = ui.allocate_exact_size(egui::vec2(width, 105.0), Sense::click());
    let p = ui.painter().with_clip_rect(r);
    let base = theme::mix(
        c_card(),
        color,
        if response.hovered() { 0.22 } else { 0.10 },
    );
    p.rect_filled(r, 10, base);
    p.rect_stroke(
        r,
        10,
        Stroke::new(1.0_f32, theme::mix(c_border(), color, 0.24)),
        StrokeKind::Inside,
    );
    let icon_rect = Rect::from_min_size(r.min + egui::vec2(13.0, 12.0), egui::vec2(30.0, 30.0));
    p.rect_filled(icon_rect, 8, theme::mix(base, color, 0.23));
    fa_icons::paint(&p, icon_rect.shrink(7.0), icon(tab), color);
    p.text(
        r.min + egui::vec2(14.0, 58.0),
        Align2::LEFT_CENTER,
        label,
        FontId::new(18.0, egui::FontFamily::Name("studio-bold".into())),
        c_text(),
    );
    p.text(
        r.min + egui::vec2(14.0, 83.0),
        Align2::LEFT_CENTER,
        desc,
        FontId::proportional(13.0),
        c_muted(),
    );
    p.text(
        Pos2::new(r.right() - 13.0, r.top() + 27.0),
        Align2::RIGHT_CENTER,
        "›",
        FontId::proportional(23.0),
        color,
    );
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, label));
    if response.clicked() {
        app.tab = tab;
    }
}

pub(super) fn overview(app: &mut App, ui: &mut egui::Ui) {
    banner(app, ui);
    ui.add_space(13.0);
    ui.label(heading("Инструменты DiskCare", 22.0));
    ui.add_space(3.0);
    let width = ui.available_width();
    let entries = [
        (Tab::Cleanup, "Очистка", "Поиск лишних файлов", c_accent()),
        (Tab::Disks, "Дефрагментация", "Оптимизация дисков", c_blue()),
        (Tab::Drivers, "Драйверы", "Поиск обновлений", c_violet()),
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
    ui.add_space(13.0);
    ui.horizontal(|ui| {
        ui.label(heading("Накопители", 22.0));
        if secondary(ui, "Все диски", true) {
            app.tab = Tab::Disks;
        }
    });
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
