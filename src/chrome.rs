use super::*;
use egui::{CursorIcon, ResizeDirection, ViewportCommand};

fn control(ui: &mut egui::Ui, r: Rect, kind: usize, maximized: bool, enabled: bool) {
    let response = ui.interact(
        r,
        ui.id().with(("window-control", kind)),
        if enabled {
            Sense::click()
        } else {
            Sense::hover()
        },
    );
    response.widget_info(|| {
        egui::WidgetInfo::labeled(
            egui::WidgetType::Button,
            enabled,
            match kind {
                0 => "Свернуть",
                1 if maximized => "Восстановить",
                1 => "Развернуть",
                _ => "Закрыть",
            },
        )
    });
    let p = ui.painter();
    if let Some(style) = os_controls::current() {
        os_controls::paint(
            p,
            r,
            style,
            kind,
            maximized,
            enabled,
            (response.hovered(), response.is_pointer_button_down_on()),
        );
    } else {
        let mac = theme::current() == theme::Theme::Mac;
        if mac {
            let color = match kind {
                0 => Color32::from_rgb(240, 186, 65),
                1 => Color32::from_rgb(65, 185, 91),
                _ => Color32::from_rgb(239, 92, 82),
            };
            let fill = if enabled && response.is_pointer_button_down_on() {
                theme::mix(color, Color32::BLACK, 0.18)
            } else if enabled {
                color
            } else {
                c_border()
            };
            p.circle_filled(r.center(), 8.0, fill);
            if response.hovered() && enabled {
                let glyph = match kind {
                    0 => '\u{f2d1}',
                    1 if maximized => '\u{f2d2}',
                    1 => '\u{f2d0}',
                    _ => '\u{f00d}',
                };
                fa_icons::paint_glyph(
                    p,
                    Rect::from_center_size(r.center(), egui::vec2(9.0, 9.0)),
                    glyph,
                    fa_icons::SOLID,
                    Color32::from_rgb(55, 42, 38),
                );
            }
        } else {
            let hovered = enabled && response.hovered();
            let pressed = enabled && response.is_pointer_button_down_on();
            let fill = if (hovered || pressed) && kind == 2 {
                theme::mix(
                    Color32::from_rgb(196, 43, 40),
                    Color32::BLACK,
                    if pressed { 0.18 } else { 0.0 },
                )
            } else if pressed || hovered {
                theme::mix(c_nav(), c_text(), if pressed { 0.22 } else { 0.12 })
            } else {
                c_nav()
            };
            if hovered || pressed {
                p.rect_filled(r, 8, fill);
            }
            let color = if !enabled {
                c_muted()
            } else if kind == 2 && (hovered || pressed) {
                Color32::WHITE
            } else {
                c_text()
            };
            os_controls::symbol(p, r, kind, maximized, color, fill, 1.7);
        }
    }
    if response.clicked() {
        ui.ctx().send_viewport_cmd(match kind {
            0 => ViewportCommand::Minimized(true),
            1 => ViewportCommand::Maximized(!maximized),
            _ => ViewportCommand::Close,
        });
    }
    response.on_hover_text(match kind {
        0 => "Свернуть",
        1 if maximized => "Восстановить",
        1 => "Развернуть",
        _ => "Закрыть",
    });
}

pub(super) fn titlebar(ctx: &egui::Context, brand: egui::TextureId, busy: bool) -> bool {
    let maximized = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
    let mut show_version = false;
    egui::TopBottomPanel::top("diskcare-titlebar")
        .exact_height(48.0)
        .show_separator_line(false)
        .frame(egui::Frame::new().fill(c_nav()))
        .show(ctx, |ui| {
            let (r, _) =
                ui.allocate_exact_size(egui::vec2(ui.available_width(), 48.0), Sense::hover());
            let p = ui.painter();
            let classic = theme::current().retro();
            if classic {
                let base = match theme::current() {
                    theme::Theme::Xp => Color32::from_rgb(30, 78, 171),
                    theme::Theme::Win7 => Color32::from_rgb(29, 72, 117),
                    _ => Color32::from_rgb(0, 0, 128),
                };
                for i in 0..32 {
                    let width = r.width() / 32.0;
                    p.rect_filled(
                        Rect::from_min_size(
                            r.min + egui::vec2(i as f32 * width, 0.0),
                            egui::vec2(width + 1.0, r.height()),
                        ),
                        0,
                        theme::mix(base, Color32::from_rgb(71, 139, 232), i as f32 / 64.0),
                    );
                }
            }
            p.line_segment(
                [r.left_bottom(), r.right_bottom()],
                Stroke::new(1.0_f32, c_border()),
            );
            let logo_rect = Rect::from_center_size(
                Pos2::new(r.left() + 26.0, r.center().y),
                egui::vec2(27.0, 27.0),
            );
            if theme::current().angular() {
                vodka_ui::brand(p, logo_rect);
            } else {
                logo(p, logo_rect, brand);
            }
            p.text(
                Pos2::new(r.left() + 47.0, r.center().y),
                Align2::LEFT_CENTER,
                "DiskCare",
                FontId::new(18.0, egui::FontFamily::Name("studio-bold".into())),
                if classic { Color32::WHITE } else { c_text() },
            );
            let controls = if let Some(style) = os_controls::current() {
                os_controls::rects(r, style)
            } else {
                std::array::from_fn(|kind| {
                    Rect::from_center_size(
                        Pos2::new(r.right() - 27.0 - (2 - kind) as f32 * 46.0, r.center().y),
                        egui::vec2(40.0, 32.0),
                    )
                })
            };
            let drag = Rect::from_min_max(
                r.min + egui::vec2(4.0, 3.0),
                Pos2::new(controls[0].left() - 4.0, r.bottom() - 2.0),
            );
            let response = ui.interact(drag, ui.id().with("window-drag"), Sense::click_and_drag());
            if response.double_clicked() {
                ctx.send_viewport_cmd(ViewportCommand::Maximized(!maximized));
            } else if response.drag_started() {
                ctx.send_viewport_cmd(ViewportCommand::StartDrag);
            }
            let version = Rect::from_min_size(
                Pos2::new(r.left() + 128.0, r.center().y - 12.0),
                egui::vec2(79.0, 24.0),
            );
            let version_response =
                ui.interact(version, ui.id().with("app-version"), Sense::click());
            let fill = if version_response.hovered() {
                theme::mix(c_nav(), c_accent(), 0.24)
            } else {
                theme::mix(c_nav(), c_accent(), 0.12)
            };
            p.rect_filled(version, 8, fill);
            p.text(
                version.center(),
                Align2::CENTER_CENTER,
                concat!("v", env!("CARGO_PKG_VERSION")),
                FontId::proportional(13.0),
                theme::ensure_contrast(c_accent(), fill, c_text(), 4.5),
            );
            version_response.widget_info(|| {
                egui::WidgetInfo::labeled(egui::WidgetType::Button, true, "Версия DiskCare")
            });
            show_version = version_response.clicked();
            version_response.on_hover_text("Открыть сведения о версии");
            for (kind, rect) in controls.into_iter().enumerate() {
                control(ui, rect, kind, maximized, kind != 2 || !busy);
            }
        });
    show_version
}

pub(super) fn resize_edges(ctx: &egui::Context) {
    if ctx.input(|i| i.viewport().maximized.unwrap_or(false)) {
        return;
    }
    let screen = ctx.screen_rect();
    let (l, t, r, b) = (screen.left(), screen.top(), screen.right(), screen.bottom());
    let edge = 4.0;
    let corner = 12.0;
    let rect = |x1, y1, x2, y2| Rect::from_min_max(Pos2::new(x1, y1), Pos2::new(x2, y2));
    let zones = [
        (
            rect(l, t, l + corner, t + corner),
            ResizeDirection::NorthWest,
            CursorIcon::ResizeNwSe,
        ),
        (
            rect(r - corner, t, r, t + corner),
            ResizeDirection::NorthEast,
            CursorIcon::ResizeNeSw,
        ),
        (
            rect(l, b - corner, l + corner, b),
            ResizeDirection::SouthWest,
            CursorIcon::ResizeNeSw,
        ),
        (
            rect(r - corner, b - corner, r, b),
            ResizeDirection::SouthEast,
            CursorIcon::ResizeNwSe,
        ),
        (
            rect(l + corner, t, r - corner, t + edge),
            ResizeDirection::North,
            CursorIcon::ResizeVertical,
        ),
        (
            rect(l + corner, b - edge, r - corner, b),
            ResizeDirection::South,
            CursorIcon::ResizeVertical,
        ),
        (
            rect(l, t + corner, l + edge, b - corner),
            ResizeDirection::West,
            CursorIcon::ResizeHorizontal,
        ),
        (
            rect(r - edge, t + corner, r, b - corner),
            ResizeDirection::East,
            CursorIcon::ResizeHorizontal,
        ),
    ];
    for (i, (zone, direction, cursor)) in zones.into_iter().enumerate() {
        egui::Area::new(egui::Id::new(("resize-edge", i)))
            .order(egui::Order::Foreground)
            .fixed_pos(zone.min)
            .default_size(zone.size())
            .fade_in(false)
            .movable(false)
            .constrain(false)
            .show(ctx, |ui| {
                let (_, response) = ui.allocate_exact_size(zone.size(), Sense::drag());
                if response.hovered() {
                    ctx.set_cursor_icon(cursor);
                }
                if response.drag_started() {
                    ctx.send_viewport_cmd(ViewportCommand::BeginResize(direction));
                }
            });
    }
}
