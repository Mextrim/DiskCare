use super::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Style {
    Classic98,
    Xp,
    Aero7,
    Modern11,
    Gnome,
}
pub(super) fn current() -> Option<Style> {
    use theme::Theme::*;
    Some(match theme::current() {
        Win98 => Style::Classic98,
        Xp => Style::Xp,
        Win7 => Style::Aero7,
        Win11Light | Win11Dark => Style::Modern11,
        Linux => Style::Gnome,
        _ => return None,
    })
}
pub(super) fn rects(bar: Rect, style: Style) -> [Rect; 3] {
    let (w, h, gap, margin) = match style {
        Style::Classic98 => (24.0, 24.0, 2.0, 9.0),
        Style::Xp => (28.0, 26.0, 3.0, 9.0),
        Style::Aero7 => (34.0, 30.0, 1.0, 9.0),
        Style::Modern11 => (46.0, bar.height(), 0.0, 0.0),
        Style::Gnome => (32.0, 32.0, 5.0, 10.0),
    };
    std::array::from_fn(|i| {
        Rect::from_min_size(
            Pos2::new(
                bar.right() - margin - (3 - i) as f32 * w - (2 - i.min(2)) as f32 * gap,
                bar.center().y - h / 2.0,
            ),
            egui::vec2(w, h),
        )
    })
}
pub(super) fn symbol(
    p: &egui::Painter,
    r: Rect,
    kind: usize,
    maximized: bool,
    color: Color32,
    fill: Color32,
    thick: f32,
) {
    let c = r.center();
    let stroke = Stroke::new(thick, color);
    let pt = |x, y| c + egui::vec2(x, y) * 1.2;
    match kind {
        0 => {
            p.line_segment([pt(-5.0, 3.0), pt(5.0, 3.0)], stroke);
        }
        1 if maximized => {
            let back = Rect::from_center_size(pt(2.0, -2.0), egui::vec2(9.6, 9.6));
            let front = Rect::from_center_size(pt(-2.0, 2.0), egui::vec2(9.6, 9.6));
            p.rect_stroke(back, 0, stroke, StrokeKind::Inside);
            p.rect_filled(front, 0, fill);
            p.rect_stroke(front, 0, stroke, StrokeKind::Inside);
        }
        1 => {
            p.rect_stroke(
                Rect::from_center_size(c, egui::vec2(12.0, 12.0)),
                0,
                stroke,
                StrokeKind::Inside,
            );
        }
        _ => {
            p.line_segment([pt(-4.5, -4.5), pt(4.5, 4.5)], stroke);
            p.line_segment([pt(4.5, -4.5), pt(-4.5, 4.5)], stroke);
        }
    }
}
pub(super) fn paint(
    p: &egui::Painter,
    r: Rect,
    style: Style,
    kind: usize,
    maximized: bool,
    enabled: bool,
    interaction: (bool, bool),
) {
    let (hover, pressed) = interaction;
    let close = kind == 2;
    let (fill, color, thick) = match style {
        Style::Classic98 => {
            let fill = Color32::from_rgb(212, 208, 200);
            p.rect_filled(r, 0, fill);
            let (top, bottom) = if pressed {
                (Color32::from_rgb(100, 100, 100), Color32::WHITE)
            } else {
                (Color32::WHITE, Color32::from_rgb(90, 90, 90))
            };
            p.line_segment([r.left_bottom(), r.left_top()], Stroke::new(1.5_f32, top));
            p.line_segment([r.left_top(), r.right_top()], Stroke::new(1.5_f32, top));
            p.line_segment(
                [r.right_top(), r.right_bottom()],
                Stroke::new(1.5_f32, bottom),
            );
            p.line_segment(
                [r.left_bottom(), r.right_bottom()],
                Stroke::new(1.5_f32, bottom),
            );
            (
                fill,
                if enabled {
                    Color32::BLACK
                } else {
                    Color32::DARK_GRAY
                },
                1.6,
            )
        }
        Style::Xp | Style::Aero7 => {
            let base = if close {
                Color32::from_rgb(194, 64, 43)
            } else if style == Style::Xp {
                Color32::from_rgb(50, 112, 199)
            } else {
                Color32::from_rgb(65, 111, 155)
            };
            let fill = if pressed {
                theme::mix(base, Color32::BLACK, 0.25)
            } else if hover && enabled {
                theme::mix(base, Color32::WHITE, 0.20)
            } else {
                base
            };
            p.rect_filled(r, 4, fill);
            p.rect_stroke(
                r,
                4,
                Stroke::new(1.0_f32, theme::mix(fill, Color32::BLACK, 0.35)),
                StrokeKind::Inside,
            );
            p.line_segment(
                [
                    r.left_top() + egui::vec2(4.0, 2.0),
                    r.right_top() + egui::vec2(-4.0, 2.0),
                ],
                Stroke::new(1.0_f32, theme::mix(fill, Color32::WHITE, 0.45)),
            );
            (
                fill,
                if enabled {
                    Color32::WHITE
                } else {
                    Color32::LIGHT_GRAY
                },
                1.7,
            )
        }
        Style::Modern11 => {
            let fill = if (hover || pressed) && enabled {
                if close {
                    theme::mix(
                        Color32::from_rgb(196, 43, 28),
                        Color32::BLACK,
                        if pressed { 0.18 } else { 0.0 },
                    )
                } else {
                    theme::mix(c_nav(), c_text(), if pressed { 0.22 } else { 0.13 })
                }
            } else {
                c_nav()
            };
            if (hover || pressed) && enabled {
                p.rect_filled(r, 0, fill);
            }
            (
                fill,
                if close && (hover || pressed) && enabled {
                    Color32::WHITE
                } else if !enabled {
                    c_muted()
                } else {
                    c_text()
                },
                1.5,
            )
        }
        Style::Gnome => {
            let fill = if pressed && enabled {
                theme::mix(c_card(), c_text(), 0.26)
            } else if hover && enabled {
                theme::mix(c_card(), c_text(), 0.18)
            } else {
                theme::mix(c_nav(), c_text(), 0.09)
            };
            p.circle_filled(r.center(), 14.0, fill);
            (fill, if enabled { c_text() } else { c_muted() }, 1.6)
        }
    };
    symbol(p, r, kind, maximized, color, fill, thick);
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn controls_fit_without_overlap() {
        let bar = Rect::from_min_size(Pos2::ZERO, egui::vec2(860.0, 48.0));
        for style in [
            Style::Classic98,
            Style::Xp,
            Style::Aero7,
            Style::Modern11,
            Style::Gnome,
        ] {
            let r = rects(bar, style);
            assert!(r.iter().all(|v| bar.contains_rect(*v)));
            assert!(r[0].right() <= r[1].left() && r[1].right() <= r[2].left());
        }
    }
}
