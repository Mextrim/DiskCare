use super::*;
use std::f32::consts::PI;

fn blend(a: Color32, b: Color32, t: f32) -> Color32 {
    let c = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    Color32::from_rgb(c(a.r(), b.r()), c(a.g(), b.g()), c(a.b(), b.b()))
}

fn gradient(p: &egui::Painter, r: Rect, radius: f32, a: Color32, b: Color32) {
    let mut mesh = egui::Mesh::default();
    let center = r.center();
    mesh.colored_vertex(center, blend(a, b, 0.5));
    let corners = [
        (Pos2::new(r.left() + radius, r.top() + radius), PI),
        (Pos2::new(r.right() - radius, r.top() + radius), 1.5 * PI),
        (Pos2::new(r.right() - radius, r.bottom() - radius), 0.0),
        (Pos2::new(r.left() + radius, r.bottom() - radius), 0.5 * PI),
    ];
    for (c, start) in corners {
        for n in 0..=8 {
            let angle = start + n as f32 * PI / 16.0;
            let v = c + egui::vec2(angle.cos(), angle.sin()) * radius;
            mesh.colored_vertex(
                v,
                blend(a, b, ((v.x - r.left()) / r.width()).clamp(0.0, 1.0)),
            );
        }
    }
    let count = mesh.vertices.len() as u32;
    for i in 1..count {
        mesh.add_triangle(0, i, if i + 1 == count { 1 } else { i + 1 });
    }
    p.add(egui::Shape::mesh(mesh));
}

fn ellipse(c: Pos2, x: f32, y: f32) -> Vec<Pos2> {
    (0..64)
        .map(|i| {
            let a = i as f32 * 2.0 * PI / 64.0;
            c + egui::vec2(x * a.cos(), y * a.sin())
        })
        .collect()
}

fn disk_art(p: &egui::Painter, c: Pos2, scale: f32) {
    let w = 67.0 * scale;
    let h = 27.0 * scale;
    for layer in (0..3).rev() {
        let y = c.y + (layer as f32 * 16.0 - 17.0) * scale;
        let mid = Pos2::new(c.x, y);
        p.add(egui::Shape::convex_polygon(
            ellipse(mid + egui::vec2(0.0, 8.0 * scale), w, h),
            theme::mix(c_nav(), c_accent(), 0.23),
            Stroke::new(1.0 * scale, theme::mix(c_border(), c_accent(), 0.60)),
        ));
        p.add(egui::Shape::convex_polygon(
            ellipse(mid, w, h),
            if layer == 0 {
                theme::mix(c_card(), c_accent(), 0.65)
            } else {
                theme::mix(c_card(), c_accent(), 0.35)
            },
            Stroke::new(1.4 * scale, c_accent()),
        ));
        if layer == 0 {
            for ratio in [0.83, 0.63, 0.40] {
                let mut points = ellipse(mid, w * ratio, h * ratio);
                points.push(points[0]);
                p.add(egui::Shape::line(
                    points,
                    Stroke::new(1.0 * scale, theme::mix(c_accent(), c_text(), 0.15)),
                ));
            }
            p.add(egui::Shape::convex_polygon(
                ellipse(mid, 13.0 * scale, 5.2 * scale),
                theme::mix(c_nav(), c_accent(), 0.20),
                Stroke::new(1.5 * scale, c_accent()),
            ));
        }
    }
}

fn sunset_art(p: &egui::Painter, center: Pos2) {
    let r = Rect::from_center_size(center, egui::vec2(154.0, 112.0));
    let p = p.with_clip_rect(r);
    p.rect_filled(r, 10, Color32::from_rgb(35, 22, 61));
    let sun = center + egui::vec2(0.0, -13.0);
    p.circle_filled(sun, 32.0, Color32::from_rgb(255, 139, 173));
    for y in [0.0, 5.0, 11.0, 18.0] {
        p.line_segment(
            [sun + egui::vec2(-34.0, y), sun + egui::vec2(34.0, y)],
            Stroke::new(1.5_f32, Color32::from_rgb(73, 35, 82)),
        );
    }
    let ground = r.bottom() - 13.0;
    for (i, height) in [21.0, 34.0, 25.0, 42.0, 29.0, 39.0, 23.0, 32.0, 19.0]
        .into_iter()
        .enumerate()
    {
        let x = r.left() + i as f32 * 17.2;
        p.rect_filled(
            Rect::from_min_max(Pos2::new(x, ground - height), Pos2::new(x + 14.0, ground)),
            0,
            Color32::from_rgb(27, 21, 46),
        );
        for row in 0..3 {
            if (i + row) % 3 != 0 {
                let y = ground - height + 5.0 + row as f32 * 7.0;
                p.line_segment(
                    [Pos2::new(x + 4.0, y), Pos2::new(x + 8.0, y)],
                    Stroke::new(1.0_f32, Color32::from_rgb(208, 122, 200)),
                );
            }
        }
    }
    p.line_segment(
        [Pos2::new(r.left(), ground), Pos2::new(r.right(), ground)],
        Stroke::new(1.5_f32, c_accent()),
    );
}

pub(super) fn system_card(ui: &mut egui::Ui, d: &disks::Drive, effects: bool) {
    let (r, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 184.0), Sense::hover());
    let p = ui.painter().with_clip_rect(r);
    gradient(
        &p,
        r,
        theme::current().radius() as f32,
        theme::mix(
            c_card(),
            c_accent(),
            if theme::current() == theme::Theme::Oled {
                0.06
            } else {
                0.16
            },
        ),
        if theme::current() == theme::Theme::Oled {
            theme::mix(c_card(), c_text(), 0.06)
        } else {
            theme::mix(c_card(), c_violet(), 0.16)
        },
    );
    let art = Pos2::new(r.right() - 108.0, r.center().y);
    if r.width() >= 580.0 && effects && theme::current() == theme::Theme::Gta {
        sunset_art(&p, art);
    } else if r.width() >= 580.0 {
        for radius in [51.0, 68.0, 85.0] {
            p.circle_stroke(art, radius, Stroke::new(1.0_f32, c_border()));
        }
        disk_art(&p, art, 0.92);
    }
    let pos = r.min + egui::vec2(22.0, 18.0);
    p.text(
        pos,
        Align2::LEFT_TOP,
        "СИСТЕМНЫЙ НАКОПИТЕЛЬ",
        FontId::proportional(11.0),
        c_accent(),
    );
    p.text(
        pos + egui::vec2(0.0, 19.0),
        Align2::LEFT_TOP,
        "Диск C:",
        FontId::new(28.0, egui::FontFamily::Name("studio-bold".into())),
        c_text(),
    );
    p.text(
        pos + egui::vec2(0.0, 58.0),
        Align2::LEFT_TOP,
        format!("Свободно {} из {}", size(d.free), size(d.total)),
        FontId::proportional(16.0),
        c_text(),
    );
    let track = Rect::from_min_size(
        r.min + egui::vec2(22.0, 122.0),
        egui::vec2(
            (r.width() - if r.width() >= 580.0 { 235.0 } else { 44.0 }).max(40.0),
            8.0,
        ),
    );
    let used = if d.total > 0 {
        1.0 - d.free as f32 / d.total as f32
    } else {
        0.0
    };
    p.rect_filled(track, 4, c_border());
    if used > 0.0 {
        p.rect_filled(
            Rect::from_min_size(
                track.min,
                egui::vec2(track.width() * used.clamp(0.0, 1.0), 8.0),
            ),
            4,
            c_accent(),
        );
    }
    p.text(
        r.min + egui::vec2(22.0, 140.0),
        Align2::LEFT_TOP,
        format!("Занято {:.0}%  ·  {}", used * 100.0, d.fs),
        FontId::proportional(13.0),
        c_muted(),
    );
}

pub(super) fn quick_tile(
    ui: &mut egui::Ui,
    width: f32,
    title: &str,
    desc: &str,
    kind: usize,
    color: Color32,
    enabled: bool,
) -> bool {
    let (r, response) = ui.allocate_exact_size(
        egui::vec2(width, 112.0),
        if enabled {
            Sense::click()
        } else {
            Sense::hover()
        },
    );
    let p = ui.painter().with_clip_rect(r);
    p.rect_filled(
        r,
        theme::current().radius(),
        if response.hovered() && enabled {
            theme::mix(c_card(), c_accent(), 0.10)
        } else {
            c_card()
        },
    );
    p.rect_stroke(
        r,
        theme::current().radius(),
        Stroke::new(
            1.0_f32,
            if response.hovered() && enabled {
                color
            } else {
                c_border()
            },
        ),
        StrokeKind::Inside,
    );
    let tile = Rect::from_min_size(r.min + egui::vec2(13.0, 12.0), egui::vec2(32.0, 32.0));
    paint_section_icon(&p, tile, kind, color);
    p.text(
        r.min + egui::vec2(13.0, 50.0),
        Align2::LEFT_TOP,
        title,
        FontId::new(
            if width < 210.0 && title.chars().count() > 12 {
                14.0
            } else {
                17.0
            },
            egui::FontFamily::Name("studio-bold".into()),
        ),
        c_text(),
    );
    p.text(
        r.min + egui::vec2(13.0, 76.0),
        Align2::LEFT_TOP,
        desc,
        FontId::proportional(12.0),
        c_muted(),
    );
    p.text(
        Pos2::new(r.right() - 15.0, r.top() + 27.0),
        Align2::CENTER_CENTER,
        "›",
        FontId::proportional(22.0),
        color,
    );
    response.clicked()
}
