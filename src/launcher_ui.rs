use super::*;

// Crop the illustration to fill the card while preserving its aspect ratio.
pub(super) fn cover_uv(image: egui::Vec2, frame: egui::Vec2) -> Rect {
    let image_ratio = image.x / image.y.max(1.0);
    let frame_ratio = frame.x / frame.y.max(1.0);
    let half = if frame_ratio > image_ratio {
        egui::vec2(0.5, 0.5 * image_ratio / frame_ratio.max(0.001))
    } else {
        egui::vec2(0.5 * frame_ratio / image_ratio.max(0.001), 0.5)
    };
    Rect::from_center_size(Pos2::new(0.5, 0.5), half * 2.0)
}

fn hero(app: &mut App, ui: &mut egui::Ui) {
    if !app.launcher_hero_loaded {
        app.launcher_hero_loaded = true;
        app.launcher_hero = image::load_from_memory_with_format(
            include_bytes!("../assets/americas-coast.jpg"),
            image::ImageFormat::Jpeg,
        )
        .ok()
        .map(|img| {
            let rgba = img.to_rgba8();
            let image = egui::ColorImage::from_rgba_unmultiplied(
                [rgba.width() as usize, rgba.height() as usize],
                rgba.as_raw(),
            );
            ui.ctx()
                .load_texture("americas-coast", image, egui::TextureOptions::LINEAR)
        });
    }
    let width = ui.available_width();
    let height = (width * 0.69).clamp(260.0, 490.0);
    let (r, _) = ui.allocate_exact_size(egui::vec2(width, height), Sense::hover());
    if let Some(texture) = &app.launcher_hero {
        egui::Image::from_texture((texture.id(), texture.size_vec2()))
            .uv(cover_uv(texture.size_vec2(), r.size()))
            .corner_radius(12)
            .paint_at(ui, r);
    } else {
        ui.painter().rect_filled(r, 12, c_card());
    }
    let p = ui.painter();
    p.rect_filled(r, 12, Color32::from_black_alpha(38));
    // Keep the text readable over the artwork.
    let fade = Rect::from_min_max(
        Pos2::new(r.left() + 10.0, r.top() + r.height() * 0.40),
        r.max - egui::vec2(10.0, 10.0),
    );
    let mut mesh = egui::Mesh::default();
    mesh.colored_vertex(fade.left_top(), Color32::TRANSPARENT);
    mesh.colored_vertex(fade.right_top(), Color32::TRANSPARENT);
    mesh.colored_vertex(fade.right_bottom(), Color32::from_black_alpha(220));
    mesh.colored_vertex(fade.left_bottom(), Color32::from_black_alpha(220));
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(0, 2, 3);
    p.add(egui::Shape::mesh(mesh));
    let bottom = r.bottom();
    p.text(
        Pos2::new(r.left() + 20.0, bottom - 100.0),
        Align2::LEFT_CENTER,
        "DISKCARE  /  CONTROL CENTER",
        FontId::proportional(11.0),
        Color32::from_rgb(125, 225, 255),
    );
    p.text(
        Pos2::new(r.left() + 20.0, bottom - 76.0),
        Align2::LEFT_CENTER,
        "Центр управления",
        FontId::new(26.0, egui::FontFamily::Name("studio-bold".into())),
        Color32::WHITE,
    );
    let button = Rect::from_min_size(
        Pos2::new(r.left() + 20.0, bottom - 49.0),
        egui::vec2(166.0, 36.0),
    );
    if ui
        .put(
            button,
            egui::Button::new(
                RichText::new("Открыть очистку")
                    .size(14.0)
                    .color(c_dark())
                    .strong(),
            )
            .fill(c_accent())
            .corner_radius(8),
        )
        .clicked()
    {
        app.tab = Tab::Cleanup;
    }
}

fn storage(ui: &mut egui::Ui, app: &App) {
    panel(ui, |ui| {
        ui.label(heading("Накопитель", 19.0));
        if let Some(d) = app.drives.iter().find(|d| d.letter == 'C') {
            ui.label(
                RichText::new("Диск C:")
                    .strong()
                    .size(20.0)
                    .color(c_accent()),
            );
            muted(
                ui,
                &format!("Свободно {} из {}", size(d.free), size(d.total)),
            );
            let used = if d.total > 0 {
                1.0 - d.free as f32 / d.total as f32
            } else {
                0.0
            };
            bar(ui, used, c_accent());
            muted(
                ui,
                &format!("{:.0}% занято · {}", used.clamp(0.0, 1.0) * 100.0, d.fs),
            );
        } else {
            muted(
                ui,
                if app.drive_loading {
                    "Получаем сведения…"
                } else {
                    "Диск C: недоступен."
                },
            );
        }
    });
}

fn actions(app: &mut App, ui: &mut egui::Ui) {
    ui.label(heading("Инструменты", 19.0));
    ui.add_space(6.0);
    for (tab, label, icon) in [
        (Tab::Cleanup, "Очистка", 1),
        (Tab::Disks, "Дефрагментация", 2),
        (Tab::Drivers, "Драйверы", 3),
        (Tab::Applications, "Приложения", 13),
    ] {
        let (r, response) =
            ui.allocate_exact_size(egui::vec2(ui.available_width(), 36.0), Sense::click());
        let p = ui.painter();
        p.rect_filled(
            r,
            7,
            if response.hovered() {
                theme::mix(c_card(), c_accent(), 0.15)
            } else {
                c_nav()
            },
        );
        fa_icons::paint(
            p,
            Rect::from_center_size(
                r.left_center() + egui::vec2(15.0, 0.0),
                egui::vec2(17.0, 17.0),
            ),
            icon,
            c_accent(),
        );
        p.text(
            r.left_center() + egui::vec2(29.0, 0.0),
            Align2::LEFT_CENTER,
            label,
            FontId::proportional(14.0),
            c_text(),
        );
        response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, label));
        if response.clicked() {
            app.tab = tab;
        }
        ui.add_space(3.0);
    }
}

pub(super) fn overview(app: &mut App, ui: &mut egui::Ui) {
    ui.label(
        RichText::new("DISKCARE  /  AMERICAS")
            .size(11.0)
            .strong()
            .color(c_accent()),
    );
    ui.add_space(6.0);
    let width = ui.available_width();
    if width >= 720.0 {
        let left = width - 220.0 - ui.spacing().item_spacing.x;
        ui.horizontal_top(|ui| {
            ui.allocate_ui_with_layout(egui::vec2(left, 0.0), Layout::top_down(Align::Min), |ui| {
                ui.set_width(left);
                hero(app, ui);
                ui.add_space(14.0);
                ui.label(heading("Инструменты", 22.0));
                ui.horizontal_wrapped(|ui| {
                    if secondary(ui, "Анализ места", true) {
                        app.tab = Tab::Space;
                    }
                    if secondary(ui, "Дефрагментация", true) {
                        app.tab = Tab::Disks;
                    }
                });
            });
            ui.allocate_ui_with_layout(
                egui::vec2(220.0, 0.0),
                Layout::top_down(Align::Min),
                |ui| {
                    ui.set_width(220.0);
                    storage(ui, app);
                    ui.add_space(12.0);
                    panel(ui, |ui| actions(app, ui));
                },
            );
        });
    } else {
        hero(app, ui);
        ui.add_space(12.0);
        storage(ui, app);
        ui.add_space(12.0);
        panel(ui, |ui| actions(app, ui));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cover_stays_in_texture() {
        for size in [egui::vec2(300.0, 500.0), egui::vec2(1000.0, 250.0)] {
            let uv = cover_uv(egui::vec2(1672.0, 941.0), size);
            assert!(Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)).contains_rect(uv));
        }
    }
}
