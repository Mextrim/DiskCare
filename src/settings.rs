use serde_json::{json, Value};
use std::path::PathBuf;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum StartPage {
    #[default]
    Overview,
    Cleanup,
    Disks,
    Drivers,
    Space,
    Settings,
}
impl StartPage {
    pub const ALL: [Self; 6] = [
        Self::Overview,
        Self::Cleanup,
        Self::Disks,
        Self::Drivers,
        Self::Space,
        Self::Settings,
    ];
    pub fn id(self) -> &'static str {
        match self {
            Self::Overview => "overview",
            Self::Cleanup => "cleanup",
            Self::Disks => "disks",
            Self::Drivers => "drivers",
            Self::Space => "space",
            Self::Settings => "settings",
        }
    }
    pub fn name(self) -> &'static str {
        match self {
            Self::Overview => "Обзор",
            Self::Cleanup => "Очистка",
            Self::Disks => "Дефрагментация",
            Self::Drivers => "Драйверы",
            Self::Space => "Анализ места",
            Self::Settings => "Настройки",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Preferences {
    pub zoom: u16,
    pub compact: bool,
    pub reduced_motion: bool,
    pub game_effects: bool,
    pub auto_updates: bool,
    pub log_timestamps: bool,
    pub open_log_after_work: bool,
    pub startup: StartPage,
    pub favorite_themes: Vec<String>,
}
impl Default for Preferences {
    fn default() -> Self {
        Self {
            zoom: 100,
            compact: false,
            reduced_motion: false,
            game_effects: true,
            auto_updates: true,
            log_timestamps: true,
            open_log_after_work: false,
            startup: StartPage::Overview,
            favorite_themes: Vec::new(),
        }
    }
}
impl Preferences {
    pub const ZOOMS: [u16; 5] = [90, 100, 110, 125, 150];
    fn from_json(v: &Value) -> Self {
        let defaults = Self::default();
        Self {
            zoom: v["zoom"]
                .as_u64()
                .and_then(|n| u16::try_from(n).ok())
                .filter(|n| Self::ZOOMS.contains(n))
                .unwrap_or(defaults.zoom),
            compact: v["compact"].as_bool().unwrap_or(defaults.compact),
            reduced_motion: v["reduced_motion"]
                .as_bool()
                .unwrap_or(defaults.reduced_motion),
            game_effects: v["game_effects"].as_bool().unwrap_or(defaults.game_effects),
            auto_updates: v["auto_updates"].as_bool().unwrap_or(defaults.auto_updates),
            log_timestamps: v["log_timestamps"]
                .as_bool()
                .unwrap_or(defaults.log_timestamps),
            open_log_after_work: v["open_log_after_work"]
                .as_bool()
                .unwrap_or(defaults.open_log_after_work),
            startup: StartPage::ALL
                .into_iter()
                .find(|p| Some(p.id()) == v["startup"].as_str())
                .unwrap_or_default(),
            favorite_themes: crate::theme::Theme::ALL
                .into_iter()
                .filter(|t| {
                    v["favorite_themes"]
                        .as_array()
                        .is_some_and(|ids| ids.iter().any(|id| id.as_str() == Some(t.id())))
                })
                .map(|t| t.id().to_owned())
                .collect(),
        }
    }
    fn to_json(&self) -> Value {
        json!({"zoom":self.zoom,"compact":self.compact,"reduced_motion":self.reduced_motion,"game_effects":self.game_effects,"auto_updates":self.auto_updates,
            "log_timestamps":self.log_timestamps,"open_log_after_work":self.open_log_after_work,"startup":self.startup.id(),
            "favorite_themes":self.favorite_themes})
    }
}
fn path() -> Option<PathBuf> {
    std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .map(|p| p.join("DiskCare").join("settings.json"))
}
pub fn load() -> Preferences {
    path()
        .and_then(|p| std::fs::read(p).ok())
        .and_then(|bytes| serde_json::from_slice::<Value>(&bytes).ok())
        .map(|v| Preferences::from_json(&v))
        .unwrap_or_default()
}
pub fn save(prefs: &Preferences) -> Result<(), String> {
    let path = path().ok_or("Не найдена папка LOCALAPPDATA.")?;
    let bytes = serde_json::to_vec_pretty(&prefs.to_json()).map_err(|e| e.to_string())?;
    crate::config_file::write(&path, &bytes)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn preferences_round_trip_and_reject_invalid_values() {
        let p = Preferences {
            zoom: 125,
            compact: true,
            startup: StartPage::Drivers,
            favorite_themes: vec!["nord".into(), "dracula".into()],
            ..Preferences::default()
        };
        assert_eq!(Preferences::from_json(&p.to_json()), p);
        assert_eq!(
            Preferences::from_json(&json!({"zoom":999,"startup":"unknown"})),
            Preferences::default()
        );
        assert_eq!(Preferences::from_json(&Value::Null), Preferences::default());
        assert_eq!(
            Preferences::from_json(&json!({"favorite_themes":["nord","nord","missing"]}))
                .favorite_themes,
            vec!["nord"]
        );
    }
}
