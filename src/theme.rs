use eframe::egui::Color32;
use std::{cell::Cell, path::PathBuf};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Theme {
    #[default]
    Studio,
    Xp,
    Win98,
    Mac,
    Linux,
    Minecraft,
    Gta,
    Win7,
    Win11Light,
    Win11Dark,
    Nord,
    Dracula,
    Tokyo,
    Solarized,
    Ocean,
    Cyberpunk,
    Matrix,
    Rose,
    Oled,
    Vodka,
    Light,
    Dark,
    Aurora,
    Ember,
    Midnight,
    Plum,
    Forest,
    Neptune,
    Copper,
    Graphite,
    Sakura,
    SolarFlare,
    Glacier,
    Pearl,
    Sandstone,
    Lavender,
    Mint,
    Peach,
    Ice,
    Ivory,
    NeonGrid,
    NeonDrift,
    TurboCircuit,
    Starfield,
    LunarRift,
    VoxelQuest,
    PixelArcade,
    RetroHandheld,
    RuneRealm,
    CrystalRPG,
    OceanDepths,
    SynthSunset,
    OrbitalHUD,
    Dota,
    Warcraft,
    NeedForSpeed,
    CounterStrike,
    PathOfExile,
    Skyrim,
    Americas,
    SteamFrost,
    SteamClient,
    CurseForge,
    VkNight,
    TelegramLight,
    TelegramDark,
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
    pub const ALL: [Self; 66] = [
        Self::Studio,
        Self::Light,
        Self::Dark,
        Self::Americas,
        Self::SteamFrost,
        Self::SteamClient,
        Self::CurseForge,
        Self::VkNight,
        Self::TelegramLight,
        Self::TelegramDark,
        Self::Dota,
        Self::Warcraft,
        Self::NeedForSpeed,
        Self::CounterStrike,
        Self::PathOfExile,
        Self::Skyrim,
        Self::NeonDrift,
        Self::TurboCircuit,
        Self::Starfield,
        Self::LunarRift,
        Self::VoxelQuest,
        Self::PixelArcade,
        Self::RetroHandheld,
        Self::RuneRealm,
        Self::CrystalRPG,
        Self::OceanDepths,
        Self::SynthSunset,
        Self::OrbitalHUD,
        Self::Aurora,
        Self::Ember,
        Self::Midnight,
        Self::Plum,
        Self::Forest,
        Self::Neptune,
        Self::Copper,
        Self::Graphite,
        Self::Sakura,
        Self::SolarFlare,
        Self::Glacier,
        Self::Pearl,
        Self::Sandstone,
        Self::Lavender,
        Self::Mint,
        Self::Peach,
        Self::Ice,
        Self::Ivory,
        Self::NeonGrid,
        Self::Xp,
        Self::Win98,
        Self::Mac,
        Self::Linux,
        Self::Minecraft,
        Self::Gta,
        Self::Win7,
        Self::Win11Light,
        Self::Win11Dark,
        Self::Nord,
        Self::Dracula,
        Self::Tokyo,
        Self::Solarized,
        Self::Ocean,
        Self::Cyberpunk,
        Self::Matrix,
        Self::Rose,
        Self::Oled,
        Self::Vodka,
    ];
    pub fn id(self) -> &'static str {
        match self {
            Self::TelegramLight => "telegram-light",
            Self::TelegramDark => "telegram-dark",
            Self::VkNight => "vk-night",
            Self::CurseForge => "curseforge",
            Self::SteamFrost => "steam-frost",
            Self::SteamClient => "steam-client",
            Self::Americas => "americas-launcher",
            Self::Aurora => "aurora",
            Self::Ember => "ember",
            Self::Midnight => "midnight",
            Self::Plum => "plum",
            Self::Forest => "forest",
            Self::Neptune => "neptune",
            Self::Copper => "copper",
            Self::Graphite => "graphite",
            Self::Sakura => "sakura",
            Self::SolarFlare => "solar-flare",
            Self::Glacier => "glacier",
            Self::Pearl => "pearl",
            Self::Sandstone => "sandstone",
            Self::Lavender => "lavender",
            Self::Mint => "mint",
            Self::Peach => "peach",
            Self::Ice => "ice",
            Self::Ivory => "ivory",
            Self::NeonGrid => "neon-grid",
            Self::NeonDrift => "neon-drift",
            Self::TurboCircuit => "turbo-circuit",
            Self::Starfield => "starfield",
            Self::LunarRift => "lunar-rift",
            Self::VoxelQuest => "voxel-quest",
            Self::PixelArcade => "pixel-arcade",
            Self::RetroHandheld => "retro-handheld",
            Self::RuneRealm => "rune-realm",
            Self::CrystalRPG => "crystal-rpg",
            Self::OceanDepths => "ocean-depths",
            Self::SynthSunset => "synth-sunset",
            Self::OrbitalHUD => "orbital-hud",
            Self::Dota => "dota-2",
            Self::Warcraft => "world-of-warcraft",
            Self::NeedForSpeed => "need-for-speed",
            Self::CounterStrike => "counter-strike",
            Self::PathOfExile => "path-of-exile",
            Self::Skyrim => "skyrim",
            Self::Studio => "studio",
            Self::Xp => "xp",
            Self::Win98 => "win98",
            Self::Mac => "mac",
            Self::Linux => "linux",
            Self::Minecraft => "minecraft",
            Self::Gta => "gta6",
            Self::Win7 => "win7",
            Self::Win11Light => "win11-light",
            Self::Win11Dark => "win11-dark",
            Self::Nord => "nord",
            Self::Dracula => "dracula",
            Self::Tokyo => "tokyo-night",
            Self::Solarized => "solarized-light",
            Self::Ocean => "ocean",
            Self::Cyberpunk => "cyberpunk",
            Self::Matrix => "matrix",
            Self::Rose => "rose",
            Self::Oled => "oled",
            Self::Vodka => "vodka-orange",
            Self::Light => "light",
            Self::Dark => "dark",
        }
    }
    pub fn from_id(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|theme| theme.id() == id)
    }
    pub fn name(self) -> &'static str {
        match self {
            Self::TelegramLight => "Telegram · Светлая",
            Self::TelegramDark => "Telegram · Тёмная",
            Self::VkNight => "ВКонтакте · Ночь",
            Self::CurseForge => "CurseForge",
            Self::SteamFrost => "Steam Frost",
            Self::SteamClient => "Steam Client",
            Self::Americas => "Americas Launcher",
            Self::Aurora => "Aurora",
            Self::Ember => "Ember",
            Self::Midnight => "Midnight",
            Self::Plum => "Velvet Plum",
            Self::Forest => "Evergreen",
            Self::Neptune => "Neptune",
            Self::Copper => "Copper",
            Self::Graphite => "Graphite Pro",
            Self::Sakura => "Sakura Night",
            Self::SolarFlare => "Solar Flare",
            Self::Glacier => "Glacier",
            Self::Pearl => "Pearl",
            Self::Sandstone => "Sandstone",
            Self::Lavender => "Lavender",
            Self::Mint => "Mint Studio",
            Self::Peach => "Peach Day",
            Self::Ice => "Ice Crystal",
            Self::Ivory => "Ivory",
            Self::NeonGrid => "Neon Grid",
            Self::NeonDrift => "Neon Drift",
            Self::TurboCircuit => "Turbo Circuit",
            Self::Starfield => "Starfield",
            Self::LunarRift => "Lunar Rift",
            Self::VoxelQuest => "Voxel Quest",
            Self::PixelArcade => "Pixel Arcade",
            Self::RetroHandheld => "Retro Handheld",
            Self::RuneRealm => "Rune Realm",
            Self::CrystalRPG => "Crystal RPG",
            Self::OceanDepths => "Ocean Depths",
            Self::SynthSunset => "Synth Sunset",
            Self::OrbitalHUD => "Orbital HUD",
            Self::Dota => "Dota 2",
            Self::Warcraft => "World of Warcraft",
            Self::NeedForSpeed => "Need for Speed",
            Self::CounterStrike => "Counter-Strike 2",
            Self::PathOfExile => "Path of Exile",
            Self::Skyrim => "The Elder Scrolls V: Skyrim",
            Self::Studio => "DiskCare",
            Self::Xp => "Windows XP",
            Self::Win98 => "Windows 98",
            Self::Mac => "macOS",
            Self::Linux => "Linux",
            Self::Minecraft => "Minecraft",
            Self::Gta => "GTA 6",
            Self::Win7 => "Windows 7",
            Self::Win11Light => "Windows 11 Light",
            Self::Win11Dark => "Windows 11 Dark",
            Self::Nord => "Nord",
            Self::Dracula => "Dracula",
            Self::Tokyo => "Tokyo Night",
            Self::Solarized => "Solarized Light",
            Self::Ocean => "Ocean",
            Self::Cyberpunk => "Cyberpunk",
            Self::Matrix => "Matrix",
            Self::Rose => "Rose Quartz",
            Self::Oled => "OLED Black",
            Self::Vodka => "VODKA Orange",
            Self::Light => "Светлая",
            Self::Dark => "Тёмная",
        }
    }
    pub fn description(self) -> &'static str {
        match self {
            Self::TelegramLight => "Светлые панели Telegram, голубые сообщения и зелёные обои",
            Self::TelegramDark => "Тёмные панели Telegram, синие акценты и ночные обои",
            Self::VkNight => "Тёмные панели ВКонтакте, синие акценты и неоновая обложка",
            Self::CurseForge => "Тёмные списки, оранжевые акценты и фэнтезийная обложка",
            Self::SteamFrost => "Сине-угольный интерфейс и зимняя игровая обложка",
            Self::SteamClient => "Графитовые панели Steam, голубые акценты и боковое меню",
            Self::Americas => "Угольный интерфейс, неоновый берег и обложка города",
            Self::Aurora => "Полярное сияние, мята и индиго",
            Self::Ember => "Тёплый уголь и свет янтаря",
            Self::Midnight => "Полуночный синий и сапфир",
            Self::Plum => "Бархатная слива и лиловый свет",
            Self::Forest => "Лесной графит и свежий нефрит",
            Self::Neptune => "Глубокая лагуна и яркий циан",
            Self::Copper => "Тёмная бронза и медный блеск",
            Self::Graphite => "Нейтральный графит и ледяной акцент",
            Self::Sakura => "Ночной вишнёвый и цвет сакуры",
            Self::SolarFlare => "Тёмная охра и солнечное золото",
            Self::Glacier => "Ледяной фарфор и синий кобальт",
            Self::Pearl => "Жемчужный белый и морская волна",
            Self::Sandstone => "Песочный камень и тёплая охра",
            Self::Lavender => "Светлая лаванда и фиолетовый",
            Self::Mint => "Мятный фарфор и глубокий нефрит",
            Self::Peach => "Персиковый свет и терракота",
            Self::Ice => "Чистый лёд и бирюзовый синий",
            Self::Ivory => "Слоновая кость и тёмная бронза",
            Self::NeonGrid => "Тёмный индиго, лазурь и маджента",
            Self::NeonDrift => "Гоночные трассы, розовый и циан",
            Self::TurboCircuit => "Асфальт, гоночный жёлтый и красный",
            Self::Starfield => "Космическая навигация и звёздный янтарь",
            Self::LunarRift => "Лунная станция и холодный ультрамарин",
            Self::VoxelQuest => "Пиксельный мир и зелёные кристаллы",
            Self::PixelArcade => "Аркадный автомат и неоновая малина",
            Self::RetroHandheld => "Оливковый экран портативной консоли",
            Self::RuneRealm => "Руны, тёмный камень и магическое золото",
            Self::CrystalRPG => "Кристаллы, лазурь и фиолетовая магия",
            Self::OceanDepths => "Подводная станция и биолюминесценция",
            Self::SynthSunset => "Синтвейв, закат и оранжевый горизонт",
            Self::OrbitalHUD => "Орбитальный радар и зелёный сигнал",
            Self::Dota => "Тёмный сланец, ржаво-красный и медь",
            Self::Warcraft => "Ночное королевство, золото и королевский синий",
            Self::NeedForSpeed => "Ночной асфальт, электрический циан и лайм",
            Self::CounterStrike => "Графит, песчаный янтарь и сталь",
            Self::PathOfExile => "Обсидиан, багряный самоцвет и бронза",
            Self::Skyrim => "Северный камень, серебро и ледяной свет",
            Self::Studio => "Тёмный графит и бирюзовый",
            Self::Xp => "Голубой, зелёный и светлые панели",
            Self::Win98 => "Серебристые панели и синий",
            Self::Mac => "Светлый графит и мягкий голубой",
            Self::Linux => "Тёмный графит и оранжевый",
            Self::Minecraft => "Зелёный мох и тёмный камень",
            Self::Gta => "Неоновый розовый и фиолетовый",
            Self::Win7 => "Стеклянный синий и светлые панели",
            Self::Win11Light => "Светлый фарфор и синий акцент",
            Self::Win11Dark => "Тёмный сланец и голубой акцент",
            Self::Nord => "Арктический сланец и ледяной голубой",
            Self::Dracula => "Угольный фон и яркая сирень",
            Self::Tokyo => "Ночной индиго и лавандовый свет",
            Self::Solarized => "Тёплая бумага и морская зелень",
            Self::Ocean => "Глубокий океан и бирюзовый",
            Self::Cyberpunk => "Электрический жёлтый и тёмный графит",
            Self::Matrix => "Чёрный терминал и зелёный свет",
            Self::Rose => "Розовый кварц и сливовые акценты",
            Self::Oled => "Чёрный фон и серебряные акценты",
            Self::Vodka => "Угольный фон, яркий оранжевый и угловые кнопки",
            Self::Light => "Белые панели, светлый фон и бирюзовый акцент",
            Self::Dark => "Тёмный графит, мягкий бирюзовый акцент",
        }
    }
    pub fn light(self) -> bool {
        matches!(
            self,
            Self::Xp
                | Self::TelegramLight
                | Self::Light
                | Self::Win98
                | Self::Mac
                | Self::Win7
                | Self::Win11Light
                | Self::Solarized
                | Self::Rose
                | Self::RetroHandheld
                | Self::Glacier
                | Self::Pearl
                | Self::Sandstone
                | Self::Lavender
                | Self::Mint
                | Self::Peach
                | Self::Ice
                | Self::Ivory
        )
    }
    pub fn retro(self) -> bool {
        matches!(self, Self::Xp | Self::Win98 | Self::Win7)
    }
    pub fn telegram(self) -> bool {
        matches!(self, Self::TelegramLight | Self::TelegramDark)
    }
    pub fn game_series(self) -> bool {
        matches!(
            self,
            Self::Dota
                | Self::Warcraft
                | Self::NeedForSpeed
                | Self::CounterStrike
                | Self::PathOfExile
                | Self::Skyrim
        )
    }
    pub fn game_pack(self) -> bool {
        self.game_series()
            || matches!(
                self,
                Self::NeonDrift
                    | Self::TurboCircuit
                    | Self::Starfield
                    | Self::LunarRift
                    | Self::VoxelQuest
                    | Self::PixelArcade
                    | Self::RetroHandheld
                    | Self::RuneRealm
                    | Self::CrystalRPG
                    | Self::OceanDepths
                    | Self::SynthSunset
                    | Self::OrbitalHUD
            )
    }
    pub fn game(self) -> bool {
        matches!(
            self,
            Self::Minecraft | Self::Gta | Self::Cyberpunk | Self::Vodka | Self::NeonGrid
        ) || self.game_pack()
            || matches!(
                self,
                Self::Americas | Self::SteamFrost | Self::SteamClient | Self::CurseForge
            )
    }
    pub fn newly_added(self) -> bool {
        matches!(
            self,
            Self::Americas
                | Self::SteamFrost
                | Self::SteamClient
                | Self::CurseForge
                | Self::VkNight
                | Self::TelegramLight
                | Self::TelegramDark
        ) || self.game_pack()
            || matches!(
                self,
                Self::Aurora
                    | Self::Ember
                    | Self::Midnight
                    | Self::Plum
                    | Self::Forest
                    | Self::Neptune
                    | Self::Copper
                    | Self::Graphite
                    | Self::Sakura
                    | Self::SolarFlare
                    | Self::Glacier
                    | Self::Pearl
                    | Self::Sandstone
                    | Self::Lavender
                    | Self::Mint
                    | Self::Peach
                    | Self::Ice
                    | Self::Ivory
                    | Self::NeonGrid
            )
    }
    pub fn radius(self) -> u8 {
        match self {
            Self::TelegramLight | Self::TelegramDark => 12,
            Self::VkNight => 10,
            Self::CurseForge => 3,
            Self::SteamFrost => 6,
            Self::SteamClient => 2,
            Self::Americas => 12,
            Self::NeonDrift => 6,
            Self::TurboCircuit => 5,
            Self::Starfield => 12,
            Self::LunarRift => 14,
            Self::VoxelQuest => 3,
            Self::PixelArcade => 3,
            Self::RetroHandheld => 5,
            Self::RuneRealm => 10,
            Self::CrystalRPG => 16,
            Self::OceanDepths => 18,
            Self::SynthSunset => 8,
            Self::OrbitalHUD => 4,
            Self::Dota => 7,
            Self::Warcraft => 14,
            Self::NeedForSpeed => 5,
            Self::CounterStrike => 6,
            Self::PathOfExile => 9,
            Self::Skyrim => 8,
            Self::Aurora => 18,
            Self::Ember => 12,
            Self::Midnight => 14,
            Self::Plum => 20,
            Self::Forest => 14,
            Self::Neptune => 16,
            Self::Copper => 8,
            Self::Graphite => 10,
            Self::Sakura => 18,
            Self::SolarFlare => 7,
            Self::Glacier => 14,
            Self::Pearl => 20,
            Self::Sandstone => 8,
            Self::Lavender => 18,
            Self::Mint => 16,
            Self::Peach => 18,
            Self::Ice => 12,
            Self::Ivory => 6,
            Self::NeonGrid => 4,

            Self::Win98 => 1,
            Self::Xp | Self::Solarized => 6,
            Self::Win7 => 9,
            Self::Minecraft | Self::Cyberpunk | Self::Matrix | Self::Vodka => 3,
            Self::Win11Light | Self::Win11Dark | Self::Oled => 12,
            Self::Rose => 20,
            Self::Nord | Self::Dracula | Self::Tokyo | Self::Ocean => 15,
            _ => 18,
        }
    }
    pub fn angular(self) -> bool {
        self == Self::Vodka
    }
    pub fn palette(self) -> Palette {
        let colors: [u32; 12] = match self {
            Self::TelegramLight => [
                0xd7e8c8, 0xf6f7f8, 0xffffff, 0xd9dfe4, 0x18232d, 0x465563, 0x1267a3, 0xffffff,
                0x1267a3, 0x67439a, 0x805000, 0xa92539,
            ],
            Self::TelegramDark => [
                0x182633, 0x202e3a, 0x263746, 0x394b59, 0xf1f5f8, 0xb5c4d0, 0x75b9f4, 0x12283b,
                0x75b9f4, 0xb8a5f2, 0xffc36e, 0xff8590,
            ],
            Self::VkNight => [
                0x171717, 0x202020, 0x252525, 0x3a3b3e, 0xf1f3f5, 0xb1b5bc, 0x529fff, 0x10243d,
                0x80b8ff, 0xb4a0ff, 0xffc36e, 0xff8590,
            ],
            Self::CurseForge => [
                0x141414, 0x202020, 0x242424, 0x383838, 0xf1f1f1, 0xb5b5b5, 0xff7629, 0x241409,
                0x85b8ff, 0xb29bff, 0xffc36e, 0xff8590,
            ],
            Self::SteamFrost => [
                0x141d29, 0x19232e, 0x223140, 0x35495c, 0xe9f3ff, 0xa9bfd2, 0x58c8ff, 0x102734,
                0x80b6ff, 0xd5a0eb, 0xffc36e, 0xff8590,
            ],
            Self::SteamClient => [
                0x1b2228, 0x2a2f35, 0x242a30, 0x3b444d, 0xf0f3f6, 0xb1bdc8, 0x56b9f5, 0x102536,
                0x73bcff, 0xb4a1ef, 0xffc36e, 0xff8590,
            ],
            Self::Americas => [
                0x111216, 0x17181d, 0x202126, 0x34363e, 0xf1f4fa, 0xb1b8c8, 0x55d6f5, 0x102932,
                0x83aaff, 0xe298f4, 0xffc36e, 0xff8590,
            ],
            Self::Aurora => [
                0x11182c, 0x18223b, 0x202d47, 0x384b65, 0xeaf4ff, 0xaabfd5, 0x67e6c1, 0x102c28,
                0x81b7ff, 0xb5a0ff, 0xffc36e, 0xff8590,
            ],
            Self::Ember => [
                0x201412, 0x2a1c19, 0x362521, 0x593b32, 0xffeee5, 0xd3b3a5, 0xffaa70, 0x351b0e,
                0x89bfff, 0xeaa2cc, 0xffc36e, 0xff8590,
            ],
            Self::Midnight => [
                0x0c1428, 0x111e38, 0x192947, 0x304568, 0xe8f0ff, 0xaabbd7, 0x84b2ff, 0x102342,
                0x84b2ff, 0xbda6ff, 0xffc36e, 0xff8590,
            ],
            Self::Plum => [
                0x211326, 0x2b1b33, 0x372440, 0x55395e, 0xf9eaff, 0xd0b4d7, 0xe5a0ed, 0x321338,
                0x89baff, 0xbda0ff, 0xffc36e, 0xff8590,
            ],
            Self::Forest => [
                0x102119, 0x172b22, 0x20382c, 0x365445, 0xe7f7eb, 0xb1cbb9, 0x7de2a5, 0x102b1c,
                0x83bfff, 0xc3a5f5, 0xffc36e, 0xff8590,
            ],
            Self::Neptune => [
                0x0b1c25, 0x102832, 0x173541, 0x2e505e, 0xe3f7ff, 0xa6c8d3, 0x62dcec, 0x102d33,
                0x82b6ff, 0xb7a6ff, 0xffc36e, 0xff8590,
            ],
            Self::Copper => [
                0x211914, 0x2a211b, 0x362a23, 0x554034, 0xfff0e4, 0xd3bca9, 0xf0af7c, 0x302010,
                0x8abaff, 0xc8a5ee, 0xffc36e, 0xff8590,
            ],
            Self::Graphite => [
                0x181b1e, 0x202429, 0x2a3036, 0x414951, 0xf1f5f8, 0xb3c0ca, 0x9edce8, 0x122b31,
                0x86b9ff, 0xbfa7ff, 0xffc36e, 0xff8590,
            ],
            Self::Sakura => [
                0x261724, 0x322033, 0x402a40, 0x60405c, 0xffebf6, 0xd5b4c9, 0xffa4cd, 0x39162a,
                0x8db8ff, 0xc9a2ff, 0xffc36e, 0xff8590,
            ],
            Self::SolarFlare => [
                0x211b10, 0x2c2516, 0x39301e, 0x57482e, 0xfff4df, 0xd1c2a3, 0xffcc66, 0x302209,
                0x89baff, 0xd3a7ff, 0xffc36e, 0xff8590,
            ],
            Self::Glacier => [
                0xeaf4fa, 0xd8e8f3, 0xf8fcff, 0xa8c3d6, 0x173147, 0x405e75, 0x155aa0, 0xffffff,
                0x155aa0, 0x6844a0, 0x805000, 0xa92539,
            ],
            Self::Pearl => [
                0xf3f4f1, 0xe4e9e4, 0xffffff, 0xbdc9c1, 0x24352f, 0x485f55, 0x006a59, 0xffffff,
                0x245da0, 0x69439c, 0x805000, 0xa92539,
            ],
            Self::Sandstone => [
                0xf4ead8, 0xe9dcc3, 0xfff7e8, 0xc4b394, 0x362a1a, 0x5e4b33, 0x855000, 0xffffff,
                0x225b9b, 0x69419a, 0x805000, 0xa92539,
            ],
            Self::Lavender => [
                0xf0ecfa, 0xe3dcf4, 0xfaf7ff, 0xc2b3d9, 0x302344, 0x594871, 0x6840a4, 0xffffff,
                0x225ca5, 0x6840a4, 0x805000, 0xa92539,
            ],
            Self::Mint => [
                0xe5f4ed, 0xd3eadd, 0xf5fff9, 0xa7c8b6, 0x18382a, 0x405e4e, 0x006b46, 0xffffff,
                0x205ca0, 0x69439c, 0x805000, 0xa92539,
            ],
            Self::Peach => [
                0xfbeddf, 0xf1decc, 0xfff7ee, 0xd1b7a3, 0x40291e, 0x6a4b3b, 0x9b4424, 0xffffff,
                0x245ca0, 0x71439a, 0x805000, 0xa92539,
            ],
            Self::Ice => [
                0xe6f4f5, 0xd3e9ec, 0xf4ffff, 0xa5c6ca, 0x18343c, 0x405e67, 0x006570, 0xffffff,
                0x245ca0, 0x69439c, 0x805000, 0xa92539,
            ],
            Self::Ivory => [
                0xf5f0e4, 0xe9e1d0, 0xfffbf0, 0xc7b99d, 0x332b1f, 0x5a4d39, 0x79501b, 0xffffff,
                0x245ca0, 0x69439c, 0x805000, 0xa92539,
            ],
            Self::NeonGrid => [
                0x16132b, 0x201b39, 0x2b244a, 0x483e68, 0xf0ebff, 0xbdb3dd, 0x6ce1ff, 0x102b38,
                0x86b7ff, 0xf39de8, 0xffc36e, 0xff8590,
            ],
            Self::NeonDrift => [
                0x181128, 0x211735, 0x302246, 0x503666, 0xf8edff, 0xc9b2df, 0xff8ed2, 0x35152a,
                0x64dfff, 0xc8a0ff, 0xffc36e, 0xff8590,
            ],
            Self::TurboCircuit => [
                0x191a20, 0x23242c, 0x2e303a, 0x494b58, 0xf4f2e9, 0xbcbcc5, 0xffd25c, 0x302508,
                0x82baff, 0xff909a, 0xffc36e, 0xff8590,
            ],
            Self::Starfield => [
                0x101728, 0x172038, 0x202c48, 0x374765, 0xeaf1ff, 0xaebedb, 0xffc777, 0x30200b,
                0x85b4ff, 0xbba5ff, 0xffc36e, 0xff8590,
            ],
            Self::LunarRift => [
                0x11152a, 0x1a2039, 0x252b49, 0x3e4969, 0xeceeff, 0xb7c0df, 0x9baaff, 0x1a2243,
                0x85c5ff, 0xdc9fff, 0xffc36e, 0xff8590,
            ],
            Self::VoxelQuest => [
                0x142018, 0x1c2c20, 0x263a2a, 0x40583e, 0xeff9e9, 0xb9cdb0, 0xa3e676, 0x20310e,
                0x8ac6ff, 0xd4a9ff, 0xffc36e, 0xff8590,
            ],
            Self::PixelArcade => [
                0x20132d, 0x2b1b3c, 0x3a254e, 0x593966, 0xfbeeff, 0xd2b6df, 0xff91c4, 0x351329,
                0x79d9ff, 0xb4a0ff, 0xffc36e, 0xff8590,
            ],
            Self::RetroHandheld => [
                0xe7edcc, 0xd7e0b7, 0xf3f6db, 0xa5b17d, 0x28331b, 0x485633, 0x48651d, 0xffffff,
                0x265b8e, 0x654394, 0x805000, 0xa92539,
            ],
            Self::RuneRealm => [
                0x1d1921, 0x28232c, 0x342d37, 0x51424e, 0xf8efe5, 0xcdbbb3, 0xebc17c, 0x30200a,
                0x94baff, 0xd3a6ef, 0xffc36e, 0xff8590,
            ],
            Self::CrystalRPG => [
                0x17162e, 0x211e3b, 0x2d294d, 0x484167, 0xf0edff, 0xbcb5e0, 0x9be8f5, 0x142c35,
                0x94b8ff, 0xd5a0ff, 0xffc36e, 0xff8590,
            ],
            Self::OceanDepths => [
                0x0b2025, 0x102c32, 0x183940, 0x2d5660, 0xe3f9f8, 0xa8cecc, 0x69e4cd, 0x0c3028,
                0x84bcff, 0xb9a5ff, 0xffc36e, 0xff8590,
            ],
            Self::SynthSunset => [
                0x23142b, 0x301c39, 0x40264b, 0x60375e, 0xffedf4, 0xdab1ce, 0xffb18a, 0x381b12,
                0x80ccff, 0xe9a0ff, 0xffc36e, 0xff8590,
            ],
            Self::OrbitalHUD => [
                0x101e22, 0x162a30, 0x1e373e, 0x34545a, 0xe3faf4, 0xa9c9c4, 0x82e6b5, 0x123125,
                0x84c4ff, 0xb5a8ff, 0xffc36e, 0xff8590,
            ],
            Self::Dota => [
                0x211615, 0x2c1c1a, 0x392624, 0x593936, 0xf9eee9, 0xd0b6ac, 0xff8c78, 0x39150f,
                0x85baff, 0xe0a0c4, 0xffc36e, 0xff8590,
            ],
            Self::Warcraft => [
                0x14192c, 0x1b233c, 0x262e4b, 0x414d70, 0xf8f0dd, 0xc7c0ad, 0xf4c96e, 0x302009,
                0x8db7ff, 0xc7a3ff, 0xffc36e, 0xff8590,
            ],
            Self::NeedForSpeed => [
                0x111c24, 0x192731, 0x243440, 0x3a505e, 0xe7f6ff, 0xaac2d0, 0x69e4ff, 0x092d36,
                0x86b6ff, 0xd1ec75, 0xffc36e, 0xff8590,
            ],
            Self::CounterStrike => [
                0x1b1d20, 0x24272b, 0x30343a, 0x474e55, 0xf2f0e9, 0xc0beb5, 0xf5bd72, 0x35210b,
                0x91b8e4, 0xd2a9ef, 0xffc36e, 0xff8590,
            ],
            Self::PathOfExile => [
                0x211516, 0x2b1d20, 0x39282b, 0x573c40, 0xf9ede6, 0xd2b6ab, 0xff9487, 0x371710,
                0x89b7ff, 0xdba5db, 0xffc36e, 0xff8590,
            ],
            Self::Skyrim => [
                0x161c22, 0x202931, 0x29343e, 0x414f5d, 0xeef5fb, 0xb2c2cf, 0xa7d8f4, 0x102b39,
                0x89b7ff, 0xbca9ed, 0xffc36e, 0xff8590,
            ],
            Self::Studio => [
                0x0f121e, 0x131727, 0x191e30, 0x2d364d, 0xedf1ff, 0x9eabc4, 0x4ce2c7, 0x0d2b2a,
                0x69a3ff, 0xad95ff, 0xffb95c, 0xff7079,
            ],
            Self::Xp => [
                0xe8f1ff, 0xc8dcfa, 0xf5f8ff, 0x9bb7df, 0x182b48, 0x425c7e, 0x2461b4, 0xffffff,
                0x1858b0, 0x7045aa, 0x946000, 0xb52c35,
            ],
            Self::Win98 => [
                0xd4d0c8, 0xbebbb3, 0xe5e2dc, 0x88857f, 0x171717, 0x4c4945, 0x000080, 0xffffff,
                0x174ea6, 0x65458d, 0x785000, 0xa8222c,
            ],
            Self::Mac => [
                0xf3f4f6, 0xe3e6eb, 0xffffff, 0xc8cdd5, 0x20242c, 0x515b6a, 0x1767b8, 0xffffff,
                0x1767b8, 0x7048ad, 0x885600, 0xb32939,
            ],
            Self::Linux => [
                0x211c24, 0x29232d, 0x332b37, 0x514452, 0xf8eef5, 0xc0adbd, 0xff9b58, 0x352012,
                0x81b3ff, 0xd398f4, 0xffc66b, 0xff7582,
            ],
            Self::Minecraft => [
                0x171e19, 0x202a22, 0x28362a, 0x405441, 0xf0f6e8, 0xb0c3a7, 0x9cdb67, 0x203017,
                0x78b9df, 0xc3a3e8, 0xf3c36a, 0xff7880,
            ],
            Self::Gta => [
                0x171226, 0x20172e, 0x2c2140, 0x49365f, 0xf8edff, 0xc5afd4, 0xff85c4, 0x36172c,
                0x84b9ff, 0xc89aff, 0xffc46c, 0xff7389,
            ],
            Self::Win7 => [
                0xe7f0fa, 0xcddff3, 0xf5f9ff, 0x9db6d2, 0x192f48, 0x405a74, 0x175fa9, 0xffffff,
                0x185aa3, 0x6844a0, 0x795000, 0xa82232,
            ],
            Self::Win11Light => [
                0xf3f3f5, 0xe5e8ed, 0xffffff, 0xc6cbd3, 0x202633, 0x4c5869, 0x155bb5, 0xffffff,
                0x155bb5, 0x6845ad, 0x805000, 0xad2637,
            ],
            Self::Win11Dark => [
                0x191b21, 0x20232b, 0x282c35, 0x414754, 0xf1f3fa, 0xb0bbce, 0x82b8ff, 0x13263e,
                0x82b8ff, 0xbda6ff, 0xffc36e, 0xff8590,
            ],
            Self::Nord => [
                0x242b3a, 0x2b3343, 0x343e50, 0x4b5870, 0xeceff4, 0xb6c4d9, 0x88c0d0, 0x20343b,
                0x81a1c1, 0xb48ead, 0xebcb8b, 0xf28d9b,
            ],
            Self::Dracula => [
                0x211f30, 0x29263b, 0x343147, 0x4b4663, 0xf8f8f2, 0xc3bcd9, 0xbd93f9, 0x28173f,
                0x8be9fd, 0xff79c6, 0xf1fa8c, 0xff7985,
            ],
            Self::Tokyo => [
                0x1a1b30, 0x22243c, 0x2c304b, 0x444966, 0xe6eaff, 0xb1bce0, 0xa9a5ff, 0x22204a,
                0x82b6ff, 0xc69bff, 0xffc879, 0xff8497,
            ],
            Self::Solarized => [
                0xf4ecd5, 0xe9dfc5, 0xfff6df, 0xb6aa8a, 0x253b43, 0x485c60, 0x006a70, 0xffffff,
                0x175caa, 0x6847a5, 0x805000, 0xa32932,
            ],
            Self::Ocean => [
                0x0c2032, 0x102b3e, 0x15374b, 0x28536a, 0xe5f6ff, 0xa5c7d7, 0x59dece, 0x07332f,
                0x73baff, 0xb69bff, 0xffc476, 0xff8190,
            ],
            Self::Cyberpunk => [
                0x171820, 0x22232c, 0x2b2d38, 0x464856, 0xf5f4e7, 0xc5c3b0, 0xf5e642, 0x292400,
                0x77c8ff, 0xf29af8, 0xffb95c, 0xff778d,
            ],
            Self::Matrix => [
                0x0b160f, 0x102016, 0x172b1d, 0x2c4934, 0xdfffe4, 0xa0c9a8, 0x63ed88, 0x102b18,
                0x82c9f5, 0xc6a4ed, 0xf0c678, 0xff8990,
            ],
            Self::Rose => [
                0xf9edf2, 0xefdce6, 0xfff6fa, 0xcfaebe, 0x3e2735, 0x67485c, 0x9c3769, 0xffffff,
                0x315fa6, 0x744397, 0x805000, 0xa92539,
            ],
            Self::Oled => [
                0x000000, 0x080808, 0x111111, 0x303030, 0xf5f5f5, 0xb5b5b5, 0xd8e4ed, 0x17222b,
                0x91beff, 0xc3adff, 0xffc774, 0xff858d,
            ],
            Self::Vodka => [
                0x10100f, 0x151310, 0x1f1b17, 0x39322a, 0xf6f1e9, 0xb9aa9b, 0xff861c, 0x1a1008,
                0xe7ad71, 0xffb35a, 0xffc247, 0xff776a,
            ],
            Self::Light => [
                0xf3f6fa, 0xe7edf4, 0xffffff, 0xc8d3df, 0x172434, 0x46576c, 0x006f68, 0xffffff,
                0x205aa7, 0x6744a0, 0x805000, 0xab2639,
            ],
            Self::Dark => [
                0x101820, 0x16212b, 0x1e2b36, 0x344656, 0xedf5fa, 0xadbdcc, 0x4adbc5, 0x092b28,
                0x82b8ff, 0xc0a3ff, 0xffc36e, 0xff7985,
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
    fn new_themes_have_distinct_palettes() {
        let new: Vec<_> = Theme::ALL.into_iter().filter(|t| t.newly_added()).collect();
        assert_eq!(new.len(), 44);
        for (i, t) in new.iter().enumerate() {
            assert!(!new[..i].iter().any(|other| {
                other.palette().bg == t.palette().bg && other.palette().accent == t.palette().accent
            }));
        }
    }
}
