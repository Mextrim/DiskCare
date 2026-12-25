use eframe::egui::Color32;
use std::{cell::Cell, path::PathBuf};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Theme {
    #[default]
    Studio,
    Light,
    Oled,
    Xp,
    Win98,
    Win7,
    Win10,
    Gta,
    Vodka,
}

#[derive(Clone, Copy)]
pub struct Palette {
    pub bg: Color32,
    pub nav: Color32,
    pub card: Color32,
    pub border: Color32,
    pub text: Color32,
    pub muted: Color32,
    pub accent: Color32,
    pub dark: Color32,
    pub blue: Color32,
    pub violet: Color32,
    pub warn: Color32,
    pub red: Color32,
}

const fn rgb(n: u32) -> Color32 {
    Color32::from_rgb((n >> 16) as u8, (n >> 8) as u8, n as u8)
}

impl Theme {
    pub const ALL: [Self; 9] = [
        Self::Studio,
        Self::Light,
        Self::Oled,
        Self::Xp,
        Self::Win98,
        Self::Win7,
        Self::Win10,
        Self::Gta,
        Self::Vodka,
    ];
    pub fn id(self) -> &'static str {
        match self {
            Self::Studio => "studio",
            Self::Light => "light",
            Self::Oled => "oled",
            Self::Xp => "xp",
            Self::Win98 => "win98",
            Self::Win7 => "win7",
            Self::Win10 => "win10",
            Self::Gta => "gta6",
            Self::Vodka => "vodka-orange",
        }
    }
    pub fn from_id(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|theme| theme.id() == id)
    }
    pub fn name(self) -> &'static str {
        match self {
            Self::Studio => "DiskCare · Тёмная",
            Self::Light => "DiskCare · Светлая",
            Self::Oled => "OLED Black",
            Self::Xp => "Windows XP",
            Self::Win98 => "Windows 98",
            Self::Win7 => "Windows 7",
            Self::Win10 => "Windows 10",
            Self::Gta => "GTA 6",
            Self::Vodka => "VODKA Orange",
        }
    }
    pub fn description(self) -> &'static str {
        match self {
            Self::Studio => "Оригинальный тёмный графит и бирюзовый акцент",
            Self::Light => "Белые панели и бирюзовый акцент",
            Self::Oled => "Чёрный фон и серебряные акценты",
            Self::Xp => "Голубые панели и классические кнопки",
            Self::Win98 => "Серебристые панели и объёмные кнопки",
            Self::Win7 => "Стеклянный синий и светлые панели",
            Self::Win10 => "Плоские светлые панели и синий акцент",
            Self::Gta => "Неоновый розовый и фиолетовый",
            Self::Vodka => "Угольный фон и яркие оранжевые кнопки",
        }
    }
    pub fn light(self) -> bool {
        matches!(
            self,
            Self::Light | Self::Xp | Self::Win98 | Self::Win7 | Self::Win10
        )
    }
    pub fn retro(self) -> bool {
        matches!(self, Self::Xp | Self::Win98 | Self::Win7)
    }
    pub fn game(self) -> bool {
        matches!(self, Self::Gta | Self::Vodka)
    }
    pub fn angular(self) -> bool {
        self == Self::Vodka
    }
    pub fn radius(self) -> u8 {
        match self {
            Self::Studio => 18,
            Self::Light => 18,
            Self::Oled => 12,
            Self::Win98 => 1,
            Self::Xp => 6,
            Self::Win7 => 9,
            Self::Win10 => 4,
            Self::Gta => 14,
            Self::Vodka => 3,
        }
    }
    pub fn palette(self) -> Palette {
        let colors: [u32; 12] = match self {
            Self::Studio => [
                0x0f121e, 0x131727, 0x191e30, 0x2d364d, 0xedf1ff, 0x9eabc4, 0x4ce2c7, 0x0d2b2a,
                0x69a3ff, 0xad95ff, 0xffb95c, 0xff7079,
            ],
            Self::Light => [
                0xf3f6fa, 0xe7edf4, 0xffffff, 0xc8d3df, 0x172434, 0x46576c, 0x006f68, 0xffffff,
                0x205aa7, 0x6744a0, 0x805000, 0xab2639,
            ],
            Self::Oled => [
                0x000000, 0x080808, 0x111111, 0x303030, 0xf5f5f5, 0xb5b5b5, 0xd8e4ed, 0x17222b,
                0x91beff, 0xc3adff, 0xffc774, 0xff858d,
            ],
            Self::Xp => [
                0xe8f1ff, 0xc8dcfa, 0xf5f8ff, 0x9bb7df, 0x182b48, 0x425c7e, 0x2461b4, 0xffffff,
                0x1858b0, 0x7045aa, 0x946000, 0xb52c35,
            ],
            Self::Win98 => [
                0xd4d0c8, 0xbebbb3, 0xe5e2dc, 0x88857f, 0x171717, 0x4c4945, 0x000080, 0xffffff,
                0x174ea6, 0x65458d, 0x785000, 0xa8222c,
            ],
            Self::Win7 => [
                0xe7f0fa, 0xcddff3, 0xf5f9ff, 0x9db6d2, 0x192f48, 0x405a74, 0x175fa9, 0xffffff,
                0x185aa3, 0x6844a0, 0x795000, 0xa82232,
            ],
            Self::Win10 => [
                0xf2f2f2, 0xe4e4e4, 0xffffff, 0xc3c3c3, 0x202020, 0x484848, 0x0067b8, 0xffffff,
                0x005a9e, 0x65439a, 0x805000, 0xa92539,
            ],
            Self::Gta => [
                0x171226, 0x20172e, 0x2c2140, 0x49365f, 0xf8edff, 0xc5afd4, 0xff85c4, 0x36172c,
                0x84b9ff, 0xc89aff, 0xffc46c, 0xff7389,
            ],
            Self::Vodka => [
                0x10100f, 0x151310, 0x1f1b17, 0x39322a, 0xf6f1e9, 0xb9aa9b, 0xff861c, 0x1a1008,
                0xe7ad71, 0xffb35a, 0xffc247, 0xff776a,
            ],
        };
        let [bg, nav, card, border, text, muted, accent, dark, blue, violet, warn, red] =
            colors.map(rgb);
        Palette {
            bg,
            nav,
            card,
            border,
            text,
            muted,
            accent,
            dark,
            blue,
            violet,
            warn,
            red,
        }
    }
}

thread_local! { static CURRENT: Cell<Theme> = const { Cell::new(Theme::Studio) }; }
pub fn current() -> Theme {
    CURRENT.with(Cell::get)
}
pub fn set(theme: Theme) {
    CURRENT.with(|value| value.set(theme));
}
macro_rules! colors {
    ($($name:ident => $field:ident),* $(,)?) => { $(pub fn $name() -> Color32 { current().palette().$field })* };
}
colors!(c_bg=>bg,c_nav=>nav,c_card=>card,c_border=>border,c_text=>text,c_muted=>muted,c_accent=>accent,c_dark=>dark,c_blue=>blue,c_violet=>violet,c_warn=>warn,c_red=>red);

pub fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    let c = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t.clamp(0.0, 1.0)).round() as u8;
    Color32::from_rgb(c(a.r(), b.r()), c(a.g(), b.g()), c(a.b(), b.b()))
}
fn luminance(c: Color32) -> f64 {
    let linear = |v: u8| {
        let x = f64::from(v) / 255.0;
        if x <= 0.04045 {
            x / 12.92
        } else {
            ((x + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * linear(c.r()) + 0.7152 * linear(c.g()) + 0.0722 * linear(c.b())
}
pub fn contrast(a: Color32, b: Color32) -> f64 {
    let (a, b) = (luminance(a), luminance(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}
pub fn ensure_contrast(fg: Color32, bg: Color32, preferred: Color32, minimum: f64) -> Color32 {
    if contrast(fg, bg) >= minimum {
        return fg;
    }
    let fallback = if contrast(preferred, bg) >= minimum {
        preferred
    } else if contrast(Color32::WHITE, bg) > contrast(Color32::BLACK, bg) {
        Color32::WHITE
    } else {
        Color32::BLACK
    };
    for step in 1..=10 {
        let candidate = mix(fg, fallback, step as f32 / 10.0);
        if contrast(candidate, bg) >= minimum {
            return candidate;
        }
    }
    fallback
}
fn settings_path() -> Option<PathBuf> {
    std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .map(|p| p.join("DiskCare").join("theme.txt"))
}
pub fn load() -> Theme {
    let value = settings_path()
        .and_then(|p| std::fs::read_to_string(p).ok())
        .unwrap_or_default();
    Theme::from_id(value.trim()).unwrap_or_default()
}
pub fn save(theme: Theme) -> Result<(), String> {
    let path = settings_path().ok_or("Не найдена папка LOCALAPPDATA.")?;
    crate::config_file::write(&path, theme.id().as_bytes())
}
#[cfg(test)]
mod tests {
    use super::*;
    fn luminance(c: Color32) -> f64 {
        let linear = |v: u8| {
            let s = v as f64 / 255.0;
            if s <= 0.04045 {
                s / 12.92
            } else {
                ((s + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * linear(c.r()) + 0.7152 * linear(c.g()) + 0.0722 * linear(c.b())
    }
    fn contrast(a: Color32, b: Color32) -> f64 {
        let (a, b) = (luminance(a), luminance(b));
        (a.max(b) + 0.05) / (a.min(b) + 0.05)
    }
    #[test]
    fn palettes_have_readable_text_and_buttons() {
        for theme in Theme::ALL {
            let p = theme.palette();
            for (name, fg, bg) in [
                ("text/bg", p.text, p.bg),
                ("text/card", p.text, p.card),
                ("text/nav", p.text, p.nav),
                ("muted/bg", p.muted, p.bg),
                ("muted/card", p.muted, p.card),
                ("muted/nav", p.muted, p.nav),
                ("accent/bg", p.accent, p.bg),
                ("accent/card", p.accent, p.card),
                ("button", p.dark, p.accent),
                ("warning/bg", p.warn, p.bg),
                ("error/bg", p.red, p.bg),
                ("warning/card", p.warn, p.card),
                ("error/card", p.red, p.card),
                ("hover text", p.text, mix(p.card, p.accent, 0.24)),
                ("hover button", p.dark, mix(p.accent, p.text, 0.20)),
            ] {
                assert!(
                    contrast(fg, bg) >= 4.5,
                    "{} {name}: {:.2}",
                    theme.id(),
                    contrast(fg, bg)
                );
            }
        }
    }
    #[test]
    fn ids_are_unique_and_text_is_distinct() {
        for (i, t) in Theme::ALL.iter().enumerate() {
            assert!(!Theme::ALL[..i].iter().any(|other| other.id() == t.id()));
            assert_eq!(Theme::from_id(t.id()), Some(*t));
            let p = t.palette();
            assert_ne!(p.text, p.bg);
            assert_ne!(p.dark, p.accent);
        }
    }
    #[test]
    fn interactive_colors_remain_readable_on_every_surface() {
        for theme in Theme::ALL {
            let p = theme.palette();
            for bg in [p.bg, p.nav, p.card, p.accent, mix(p.card, p.accent, 0.22)] {
                for fg in [p.text, p.muted, p.accent, p.dark] {
                    let adjusted = ensure_contrast(fg, bg, p.text, 4.5);
                    assert!(contrast(adjusted, bg) >= 4.5, "{}", theme.id());
                }
            }
        }
    }

    #[test]
    fn only_supported_themes_are_loaded() {
        assert_eq!(Theme::ALL.len(), 9);
        for theme in Theme::ALL {
            assert_eq!(Theme::from_id(theme.id()), Some(theme));
        }
        for removed in ["telegram-light", "steam-frost", "win11-light", "nord"] {
            assert_eq!(Theme::from_id(removed), None);
        }
        assert_eq!(Theme::default(), Theme::Studio);
    }
}
