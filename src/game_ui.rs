use super::*;
use theme::Theme;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Motif {
    DotaStone,
    RoyalSigil,
    SpeedDial,
    TacticalMap,
    ExileGem,
    NorthernPeak,
    Circuit,
    Orbit,
    Voxels,
    Arcade,
    Rune,
    Ocean,
    Horizon,
    Radar,
}

fn design(t: Theme) -> Option<(Motif, &'static str)> {
    Some(match t {
        Theme::Dota => (Motif::DotaStone, "DOTA 2"),
        Theme::Warcraft => (Motif::RoyalSigil, "AZEROTH"),
        Theme::NeedForSpeed => (Motif::SpeedDial, "NFS"),
        Theme::CounterStrike => (Motif::TacticalMap, "CS 2"),
        Theme::PathOfExile => (Motif::ExileGem, "EXILE"),
        Theme::Skyrim => (Motif::NorthernPeak, "SKYRIM"),
        Theme::NeonDrift => (Motif::Circuit, "DRIFT"),
        Theme::TurboCircuit => (Motif::Circuit, "CIRCUIT"),
        Theme::Starfield => (Motif::Orbit, "STAR MAP"),
        Theme::LunarRift => (Motif::Orbit, "LUNAR"),
        Theme::VoxelQuest => (Motif::Voxels, "VOXEL"),
        Theme::PixelArcade => (Motif::Arcade, "ARCADE"),
        Theme::RetroHandheld => (Motif::Arcade, "HANDHELD"),
        Theme::RuneRealm => (Motif::Rune, "RUNES"),
        Theme::CrystalRPG => (Motif::Rune, "CRYSTAL"),
        Theme::OceanDepths => (Motif::Ocean, "DEPTH"),
        Theme::SynthSunset => (Motif::Horizon, "SYNTH"),
        Theme::OrbitalHUD => (Motif::Radar, "RADAR"),
        _ => return None,
    })
}

struct Canvas<'a> {
    p: &'a egui::Painter,
    center: Pos2,
    ink: Color32,
    faint: Color32,
    secondary: Color32,
}
impl Canvas<'_> {
    fn at(&self, x: f32, y: f32) -> Pos2 {
        self.center + egui::vec2(x, y)
    }
    fn line(&self, points: &[(f32, f32)], color: Color32, width: f32) {
        self.p.add(egui::Shape::line(
            points.iter().map(|&(x, y)| self.at(x, y)).collect(),
            Stroke::new(width, color),
        ));
    }
    fn polygon(&self, points: &[(f32, f32)], fill: Color32, color: Color32) {
        self.p.add(egui::Shape::convex_polygon(
            points.iter().map(|&(x, y)| self.at(x, y)).collect(),
            fill,
            Stroke::new(1.3_f32, color),
        ));
    }
    fn ring(&self, x: f32, y: f32, radius: f32, color: Color32) {
        self.p
            .circle_stroke(self.at(x, y), radius, Stroke::new(1.2_f32, color));
    }
}

pub(super) fn artwork(ui: &egui::Ui, p: &egui::Painter, center: Pos2, reduced: bool) -> bool {
    let Some((motif, label)) = design(theme::current()) else {
        return false;
    };
    let frame = Rect::from_center_size(center, egui::vec2(160.0, 120.0));
    let p = p.with_clip_rect(frame);
    let base = theme::mix(c_nav(), c_accent(), 0.10);
    let faint = theme::mix(base, c_accent(), 0.30);
    p.rect_filled(frame, 10, base);
    p.rect_stroke(frame, 10, Stroke::new(1.0_f32, faint), StrokeKind::Inside);
    let c = Canvas {
        p: &p,
        center: center + egui::vec2(0.0, -8.0),
        ink: c_accent(),
        faint,
        secondary: c_violet(),
    };
    match motif {
        Motif::DotaStone => {
            c.polygon(
                &[(-28.0, -29.0), (18.0, -29.0), (-28.0, 17.0)],
                c.faint,
                c.ink,
            );
            c.polygon(&[(28.0, -19.0), (28.0, 29.0), (-20.0, 29.0)], base, c.ink);
            c.line(&[(-22.0, -18.0), (5.0, -25.0)], c.secondary, 1.6);
            c.line(&[(0.0, 23.0), (21.0, 14.0)], c.secondary, 1.6);
        }
        Motif::RoyalSigil => {
            c.ring(0.0, 0.0, 32.0, c.ink);
            c.ring(0.0, 0.0, 25.0, c.faint);
            for i in 0..12 {
                let a = i as f32 * std::f32::consts::TAU / 12.0;
                c.line(
                    &[
                        (27.0 * a.cos(), 27.0 * a.sin()),
                        (31.0 * a.cos(), 31.0 * a.sin()),
                    ],
                    c.ink,
                    1.4,
                );
            }
            c.line(
                &[
                    (-17.0, 7.0),
                    (-12.0, -10.0),
                    (0.0, 0.0),
                    (12.0, -10.0),
                    (17.0, 7.0),
                    (-17.0, 7.0),
                ],
                c.ink,
                1.8,
            );
            c.line(&[(-15.0, 12.0), (15.0, 12.0)], c.secondary, 2.0);
        }
        Motif::SpeedDial => {
            let arc: Vec<_> = (0..=48)
                .map(|i| {
                    let a = 2.5 + i as f32 / 48.0 * 4.4;
                    c.at(34.0 * a.cos(), 34.0 * a.sin())
                })
                .collect();
            c.p.add(egui::Shape::line(arc, Stroke::new(2.0_f32, c.ink)));
            for i in 0..11 {
                let a = 2.5 + i as f32 / 10.0 * 4.4;
                c.line(
                    &[
                        (27.0 * a.cos(), 27.0 * a.sin()),
                        (32.0 * a.cos(), 32.0 * a.sin()),
                    ],
                    c.faint,
                    1.6,
                );
            }
            c.line(&[(0.0, 0.0), (20.0, -19.0)], c.secondary, 2.5);
            c.p.circle_filled(c.at(0.0, 0.0), 4.0, c.ink);
        }
        Motif::TacticalMap => {
            for x in [-42.0, -28.0, -14.0, 0.0, 14.0, 28.0, 42.0] {
                c.line(&[(x, -30.0), (x, 30.0)], c.faint, 0.8);
            }
            for y in [-28.0, -14.0, 0.0, 14.0, 28.0] {
                c.line(&[(-44.0, y), (44.0, y)], c.faint, 0.8);
            }
            c.line(
                &[
                    (-37.0, 17.0),
                    (-18.0, 17.0),
                    (-18.0, -13.0),
                    (3.0, -13.0),
                    (3.0, 5.0),
                    (30.0, 5.0),
                    (30.0, -21.0),
                ],
                c.ink,
                2.2,
            );
            c.p.circle_filled(c.at(30.0, -21.0), 3.0, c.secondary);
        }
        Motif::ExileGem => {
            c.polygon(
                &[
                    (0.0, -35.0),
                    (23.0, -12.0),
                    (17.0, 20.0),
                    (0.0, 34.0),
                    (-17.0, 20.0),
                    (-23.0, -12.0),
                ],
                base,
                c.ink,
            );
            c.line(&[(-23.0, -12.0), (0.0, -5.0), (23.0, -12.0)], c.ink, 1.6);
            c.line(
                &[(0.0, -35.0), (0.0, -5.0), (-8.0, 18.0), (0.0, 34.0)],
                c.secondary,
                1.5,
            );
            c.line(&[(0.0, -5.0), (9.0, 18.0), (0.0, 34.0)], c.ink, 1.5);
        }
        Motif::NorthernPeak => {
            c.line(
                &[
                    (-49.0, 23.0),
                    (-25.0, -9.0),
                    (-14.0, 3.0),
                    (4.0, -32.0),
                    (30.0, 7.0),
                    (39.0, -3.0),
                    (51.0, 23.0),
                ],
                c.ink,
                2.2,
            );
            c.line(
                &[(-8.0, -8.0), (4.0, -16.0), (16.0, -3.0)],
                c.secondary,
                1.8,
            );
            c.line(&[(-43.0, 29.0), (45.0, 29.0)], c.faint, 1.5);
            c.ring(4.0, -4.0, 37.0, c.faint);
        }
        Motif::Circuit => {
            for offset in [0.0, 5.0, 10.0] {
                c.line(
                    &[
                        (-60.0 + offset, 21.0),
                        (-34.0 + offset, -20.0),
                        (23.0, -25.0 + offset),
                        (54.0 - offset, -5.0),
                        (36.0, 20.0 - offset),
                    ],
                    if offset == 5.0 { c.ink } else { c.faint },
                    1.8,
                );
            }
            c.line(
                &[(-55.0, 30.0), (-27.0, 22.0), (18.0, 23.0)],
                c.secondary,
                2.0,
            );
        }
        Motif::Orbit => {
            for radius in [12.0, 23.0, 35.0] {
                c.ring(0.0, 0.0, radius, c.faint);
            }
            c.p.circle_filled(c.at(0.0, 0.0), 7.0, c.ink);
            for (x, y) in [(22.0, -27.0), (-32.0, 12.0), (10.0, 20.0)] {
                c.p.circle_filled(c.at(x, y), 3.0, c.secondary);
            }
            c.line(&[(-52.0, 0.0), (-41.0, 0.0)], c.ink, 1.5);
            c.line(&[(41.0, 0.0), (52.0, 0.0)], c.ink, 1.5);
        }
        Motif::Voxels => {
            for (x, y) in [(-27.0, 8.0), (27.0, 8.0), (0.0, -12.0)] {
                c.polygon(
                    &[
                        (x, y - 15.0),
                        (x + 18.0, y - 5.0),
                        (x, y + 5.0),
                        (x - 18.0, y - 5.0),
                    ],
                    base,
                    c.ink,
                );
                c.polygon(
                    &[
                        (x - 18.0, y - 5.0),
                        (x, y + 5.0),
                        (x, y + 21.0),
                        (x - 18.0, y + 11.0),
                    ],
                    c.faint,
                    c.ink,
                );
                c.polygon(
                    &[
                        (x, y + 5.0),
                        (x + 18.0, y - 5.0),
                        (x + 18.0, y + 11.0),
                        (x, y + 21.0),
                    ],
                    base,
                    c.ink,
                );
            }
        }
        Motif::Arcade => {
            let screen = Rect::from_center_size(c.center, egui::vec2(70.0, 54.0));
            c.p.rect_stroke(screen, 6, Stroke::new(2.0_f32, c.ink), StrokeKind::Inside);
            for (x, y) in [
                (-19.0, 8.0),
                (-9.0, 8.0),
                (1.0, 8.0),
                (1.0, -2.0),
                (1.0, -12.0),
                (11.0, -12.0),
            ] {
                c.p.rect_filled(
                    Rect::from_center_size(c.at(x, y), egui::vec2(7.0, 7.0)),
                    1,
                    c.secondary,
                );
            }
            c.line(&[(-21.0, 35.0), (21.0, 35.0)], c.faint, 2.0);
        }
        Motif::Rune => {
            c.polygon(
                &[
                    (0.0, -36.0),
                    (23.0, -12.0),
                    (15.0, 22.0),
                    (0.0, 34.0),
                    (-15.0, 22.0),
                    (-23.0, -12.0),
                ],
                base,
                c.ink,
            );
            c.line(&[(0.0, -31.0), (0.0, 27.0)], c.secondary, 1.8);
            c.line(&[(-16.0, -10.0), (0.0, 3.0), (16.0, -10.0)], c.ink, 2.0);
            c.ring(0.0, 0.0, 40.0, c.faint);
        }
        Motif::Ocean => {
            for y in [-22.0, -8.0, 6.0, 20.0] {
                let points: Vec<_> = (0..=40)
                    .map(|i| {
                        let x = -54.0 + i as f32 * 2.7;
                        c.at(x, y + (x * 0.10 + y * 0.12).sin() * 5.0)
                    })
                    .collect();
                c.p.add(egui::Shape::line(
                    points,
                    Stroke::new(1.6_f32, if y == -8.0 { c.ink } else { c.faint }),
                ));
            }
            for (x, y) in [(-26.0, -30.0), (12.0, -20.0), (31.0, 0.0)] {
                c.ring(x, y, 3.0, c.secondary);
            }
        }
        Motif::Horizon => {
            c.ring(0.0, -7.0, 21.0, c.ink);
            c.line(&[(-54.0, 10.0), (54.0, 10.0)], c.ink, 1.8);
            for x in [-48.0, -24.0, 0.0, 24.0, 48.0] {
                c.line(&[(x * 0.4, 10.0), (x, 32.0)], c.faint, 1.3);
            }
            for y in [17.0, 24.0, 32.0] {
                c.line(&[(-52.0, y), (52.0, y)], c.faint, 1.2);
            }
        }
        Motif::Radar => {
            for radius in [10.0, 21.0, 33.0] {
                c.ring(0.0, 0.0, radius, c.faint);
            }
            c.line(&[(-38.0, 0.0), (38.0, 0.0)], c.faint, 1.2);
            c.line(&[(0.0, -38.0), (0.0, 38.0)], c.faint, 1.2);
            c.line(&[(0.0, 0.0), (24.0, -24.0)], c.ink, 2.0);
            c.p.circle_filled(c.at(-13.0, 14.0), 3.0, c.secondary);
        }
    }
    p.text(
        frame.center_bottom() - egui::vec2(0.0, 8.0),
        Align2::CENTER_BOTTOM,
        label,
        FontId::monospace(10.0),
        c_muted(),
    );
    if !reduced {
        let time = ui.input(|i| i.time);
        let x = frame.left() + 8.0 + ((time / 4.0).fract() as f32) * (frame.width() - 16.0);
        p.line_segment(
            [
                Pos2::new(x, frame.top() + 5.0),
                Pos2::new(x, frame.bottom() - 20.0),
            ],
            Stroke::new(1.0_f32, theme::mix(base, c_accent(), 0.23)),
        );
        ui.ctx().request_repaint_after(Duration::from_millis(100));
    }
    true
}

pub(super) fn segmented_track(p: &egui::Painter, track: Rect, used: f32) {
    const SEGMENTS: usize = 24;
    let step = track.width() / SEGMENTS as f32;
    for i in 0..SEGMENTS {
        let fraction = (used.clamp(0.0, 1.0) * SEGMENTS as f32 - i as f32).clamp(0.0, 1.0);
        let r = Rect::from_min_size(
            track.min + egui::vec2(i as f32 * step, 0.0),
            egui::vec2((step - 2.0).max(0.0), track.height()),
        );
        p.rect_filled(r, 1, c_border());
        if fraction > 0.0 {
            p.rect_filled(
                Rect::from_min_size(r.min, egui::vec2(r.width() * fraction, r.height())),
                1,
                theme::mix(c_accent(), c_violet(), i as f32 / SEGMENTS as f32 * 0.35),
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn all_game_pack_themes_have_artwork() {
        for t in Theme::ALL {
            assert_eq!(t.game_pack(), design(t).is_some(), "{}", t.id());
        }
    }
}
