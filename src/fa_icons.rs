use super::*;

// Font Awesome Free 6.7.2, https://fontawesome.com/license/free
pub const SOLID: &str = "fa-solid";
pub const BRANDS: &str = "fa-brands";
pub const ICON_COUNT: usize = 29;

pub fn register(fonts: &mut egui::FontDefinitions) {
    for (name, bytes) in [
        (
            SOLID,
            &include_bytes!("../assets/fontawesome/webfonts/fa-solid-900.ttf")[..],
        ),
        (
            BRANDS,
            &include_bytes!("../assets/fontawesome/webfonts/fa-brands-400.ttf")[..],
        ),
    ] {
        fonts
            .font_data
            .insert(name.into(), Arc::new(egui::FontData::from_static(bytes)));
        fonts
            .families
            .insert(egui::FontFamily::Name(name.into()), vec![name.into()]);
    }
}

pub fn glyph(kind: usize) -> Option<char> {
    if kind >= ICON_COUNT {
        return None;
    }
    Some(match kind {
        0 => '\u{f009}',  // table-cells-large
        1 => '\u{f51a}',  // broom
        2 => '\u{f0a0}',  // hard-drive
        3 => '\u{f2db}',  // microchip
        4 => '\u{f83e}',  // wave-square
        5 => '\u{f002}',  // magnifying-glass
        6 => '\u{f2ed}',  // trash-can
        7 => '\u{f019}',  // download
        8 => '\u{f021}',  // arrows-rotate
        9 => '\u{f00c}',  // check
        10 => '\u{e0e3}', // chart-column
        11 => '\u{f53f}', // palette
        12 => '\u{f7d9}', // screwdriver-wrench
        13 => '\u{f49e}', // box-open
        14 => '\u{f013}', // gear
        15 => '\u{f185}', // sun
        16 => '\u{f186}', // moon
        17 => '\u{f00d}', // xmark
        18 => '\u{f054}', // chevron-right
        19 => '\u{f07b}', // folder
        20 => '\u{f04b}', // play
        21 => '\u{f04d}', // stop
        22 => '\u{f05a}', // circle-info
        23 => '\u{f0c9}', // bars
        24 => '\u{f060}', // arrow-left
        25 => '\u{f005}', // star
        26 => '\u{f0c7}', // floppy-disk
        27 => '\u{f3ed}', // shield-halved
        28 => '\u{f0b0}', // filter
        _ => return None,
    })
}

pub fn paint_glyph(p: &egui::Painter, rect: Rect, glyph: char, family: &str, color: Color32) {
    if !rect.is_positive() {
        return;
    }
    let family = egui::FontFamily::Name(family.into());
    let size = rect.width().min(rect.height());
    let mut galley = p.layout_no_wrap(glyph.to_string(), FontId::new(size, family.clone()), color);
    // Font metrics include uneven side bearings. Center the rendered glyph bounds.
    let bounds = galley.mesh_bounds;
    if bounds.is_positive() {
        let scale = (rect.width() / bounds.width())
            .min(rect.height() / bounds.height())
            .min(1.0);
        if scale < 1.0 {
            galley = p.layout_no_wrap(
                glyph.to_string(),
                FontId::new((size * scale).max(1.0), family),
                color,
            );
        }
        let origin = rect.center() - galley.mesh_bounds.center().to_vec2();
        p.galley(origin, galley, color);
    }
}

pub fn paint(p: &egui::Painter, rect: Rect, kind: usize, color: Color32) {
    if let Some(glyph) = glyph(kind) {
        paint_glyph(p, rect, glyph, SOLID, color);
    }
}

pub fn star(p: &egui::Painter, rect: Rect, filled: bool, color: Color32) {
    let center = rect.center();
    let radius = rect.width().min(rect.height()) * 0.43;
    let points: Vec<_> = (0..10)
        .map(|i| {
            let angle = -std::f32::consts::FRAC_PI_2 + i as f32 * std::f32::consts::PI / 5.0;
            let r = if i % 2 == 0 { radius } else { radius * 0.45 };
            center + egui::vec2(angle.cos() * r, angle.sin() * r)
        })
        .collect();
    if filled {
        // A star is concave, so fill its ten triangles from the center.
        let mut mesh = egui::Mesh::default();
        mesh.colored_vertex(center, color);
        for &point in &points {
            mesh.colored_vertex(point, color);
        }
        for i in 0..10 {
            mesh.add_triangle(0, i + 1, (i + 1) % 10 + 1);
        }
        p.add(egui::Shape::mesh(mesh));
    } else {
        p.add(egui::Shape::closed_line(
            points,
            Stroke::new(1.5_f32, color),
        ));
    }
}

pub fn theme_glyph(theme: theme::Theme) -> (char, &'static str) {
    match theme {
        theme::Theme::TelegramLight | theme::Theme::TelegramDark => ('\u{f1d8}', SOLID),
        theme::Theme::VkNight => ('\u{f1e0}', SOLID),
        theme::Theme::CurseForge => ('\u{f121}', SOLID),
        theme::Theme::SteamFrost => ('\u{f2dc}', SOLID),
        theme::Theme::SteamClient => ('\u{f1b6}', BRANDS),
        theme::Theme::Americas => ('\u{f302}', SOLID),
        theme::Theme::Dota => ('\u{f06d}', SOLID),
        theme::Theme::Warcraft => ('\u{f19c}', SOLID),
        theme::Theme::NeedForSpeed => ('\u{f1b9}', SOLID),
        theme::Theme::CounterStrike => ('\u{f140}', SOLID),
        theme::Theme::PathOfExile => ('\u{f219}', SOLID),
        theme::Theme::Skyrim => ('\u{f2dc}', SOLID),
        theme::Theme::NeonDrift => ('\u{f1b9}', SOLID),
        theme::Theme::TurboCircuit => ('\u{f0e7}', SOLID),
        theme::Theme::Starfield => ('\u{f135}', SOLID),
        theme::Theme::LunarRift => ('\u{f186}', SOLID),
        theme::Theme::VoxelQuest => ('\u{f1b3}', SOLID),
        theme::Theme::PixelArcade => ('\u{f11b}', SOLID),
        theme::Theme::RetroHandheld => ('\u{f11b}', SOLID),
        theme::Theme::RuneRealm => ('\u{f6e8}', SOLID),
        theme::Theme::CrystalRPG => ('\u{f219}', SOLID),
        theme::Theme::OceanDepths => ('\u{f773}', SOLID),
        theme::Theme::SynthSunset => ('\u{f185}', SOLID),
        theme::Theme::OrbitalHUD => ('\u{f140}', SOLID),
        theme::Theme::Aurora => ('\u{f0e7}', SOLID),
        theme::Theme::Ember => ('\u{f06d}', SOLID),
        theme::Theme::Midnight => ('\u{f186}', SOLID),
        theme::Theme::Plum => ('\u{f004}', SOLID),
        theme::Theme::Forest => ('\u{f1bb}', SOLID),
        theme::Theme::Neptune => ('\u{f043}', SOLID),
        theme::Theme::Copper => ('\u{f0e3}', SOLID),
        theme::Theme::Graphite => ('\u{f013}', SOLID),
        theme::Theme::Sakura => ('\u{f004}', SOLID),
        theme::Theme::SolarFlare => ('\u{f185}', SOLID),
        theme::Theme::Glacier => ('\u{f2dc}', SOLID),
        theme::Theme::Pearl => ('\u{f0eb}', SOLID),
        theme::Theme::Sandstone => ('\u{f6fc}', SOLID),
        theme::Theme::Lavender => ('\u{f06c}', SOLID),
        theme::Theme::Mint => ('\u{f06c}', SOLID),
        theme::Theme::Peach => ('\u{f185}', SOLID),
        theme::Theme::Ice => ('\u{f2dc}', SOLID),
        theme::Theme::Ivory => ('\u{f02d}', SOLID),
        theme::Theme::NeonGrid => ('\u{f0e7}', SOLID),
        theme::Theme::Studio => ('\u{f51f}', SOLID),
        theme::Theme::Xp
        | theme::Theme::Win98
        | theme::Theme::Win7
        | theme::Theme::Win11Light
        | theme::Theme::Win11Dark => ('\u{f17a}', BRANDS),
        theme::Theme::Mac => ('\u{f179}', BRANDS),
        theme::Theme::Linux => ('\u{f17c}', BRANDS),
        theme::Theme::Minecraft => ('\u{f1b3}', SOLID),
        theme::Theme::Gta => ('\u{f11b}', SOLID),
        theme::Theme::Nord => ('\u{f2dc}', SOLID),
        theme::Theme::Dracula => ('\u{f186}', SOLID),
        theme::Theme::Tokyo => ('\u{f64f}', SOLID),
        theme::Theme::Solarized => ('\u{f185}', SOLID),
        theme::Theme::Ocean => ('\u{f773}', SOLID),
        theme::Theme::Cyberpunk => ('\u{f0e7}', SOLID),
        theme::Theme::Matrix => ('\u{f120}', SOLID),
        theme::Theme::Rose => ('\u{f004}', SOLID),
        theme::Theme::Oled => ('\u{f111}', SOLID),
        theme::Theme::Vodka => ('\u{f0e7}', SOLID),
        theme::Theme::Light => ('\u{f185}', SOLID),
        theme::Theme::Dark => ('\u{f186}', SOLID),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ab_glyph::{Font, FontRef};
    #[test]
    fn bundled_fonts_cover_every_theme_icon() {
        let solid = FontRef::try_from_slice(include_bytes!(
            "../assets/fontawesome/webfonts/fa-solid-900.ttf"
        ))
        .unwrap();
        let brands = FontRef::try_from_slice(include_bytes!(
            "../assets/fontawesome/webfonts/fa-brands-400.ttf"
        ))
        .unwrap();
        for theme in theme::Theme::ALL {
            let (glyph, family) = theme_glyph(theme);
            let font = if family == SOLID { &solid } else { &brands };
            assert_ne!(font.glyph_id(glyph).0, 0, "{}: {glyph:?}", theme.id());
        }
        for kind in 0..ICON_COUNT {
            assert_ne!(solid.glyph_id(glyph(kind).unwrap()).0, 0, "icon {kind}");
        }
    }
    #[test]
    fn all_navigation_icons_are_distinct() {
        for i in 0..ICON_COUNT {
            let g = glyph(i).unwrap();
            assert!((0xe000..=0xf8ff).contains(&(g as u32)));
            assert!((0..i).all(|j| glyph(j) != Some(g)));
        }
        assert!(glyph(ICON_COUNT).is_none());
    }
}
