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
    use theme::Theme::*;
    match theme {
        Studio => ('\u{f51f}', SOLID),
        Light => ('\u{f185}', SOLID),
        Oled => ('\u{f111}', SOLID),
        Xp | Win98 | Win7 | Win10 => ('\u{f17a}', BRANDS),
        Gta => ('\u{f11b}', SOLID),
        Vodka => ('\u{f0e7}', SOLID),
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
