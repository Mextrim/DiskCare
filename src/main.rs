#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app_tools;
mod appearance;
mod chrome;
mod cleaner;
mod config_file;
mod crash_report;
mod curseforge_ui;
mod disks;
mod driver_backup;
mod driver_tools_ui;
mod drivers;
mod drivers_ui;
mod fa_icons;
mod game_ui;
mod launcher_ui;
mod old_windows;
mod old_windows_ui;
mod os_controls;
mod scrollbar;
mod settings;
mod settings_ui;
mod space;
mod space_ui;
mod startup;
mod steam_client_ui;
mod steam_ui;
mod telegram_ui;
mod theme;
mod themes_ui;
mod ui_events;
mod updater;
mod vendor_packages;
mod vendors;
mod vendors_ui;
mod vk_ui;
mod vodka_ui;

use eframe::egui::{
    self, Align, Align2, Color32, CornerRadius, FontId, Layout, Pos2, Rect, RichText, Sense,
    Stroke, StrokeKind,
};
use std::{
    sync::{
        atomic::{AtomicBool, Ordering},
        mpsc::{self, Receiver, Sender},
        Arc,
    },
    thread,
    time::Duration,
};
use theme::{
    c_accent, c_bg, c_blue, c_border, c_card, c_dark, c_muted, c_nav, c_red, c_text, c_violet,
    c_warn,
};

// Windows CI can expose TEMP through an 8.3 alias. Fixtures use the same
// normalized DOS path that the handle-based deletion checks expect.
#[cfg(test)]
fn canonical_test_path(path: &std::path::Path) -> std::path::PathBuf {
    use std::os::windows::ffi::{OsStrExt, OsStringExt};
    let path = std::fs::canonicalize(path).unwrap();
    let wide: Vec<u16> = path.as_os_str().encode_wide().collect();
    assert!(wide.starts_with(&[92, 92, 63, 92]));
    std::ffi::OsString::from_wide(&wide[4..]).into()
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Tab {
    Overview,
    Cleanup,
    Disks,
    Drivers,
    Activity,
    Space,
    Settings,
    Applications,
}
const NAV_ITEMS: [(Tab, &str); 8] = [
    (Tab::Overview, "Обзор"),
    (Tab::Cleanup, "Очистка"),
    (Tab::Disks, "Дефрагментация"),
    (Tab::Drivers, "Драйверы"),
    (Tab::Activity, "Журнал"),
    (Tab::Space, "Анализ места"),
    (Tab::Settings, "Настройки"),
    (Tab::Applications, "Приложения"),
];
impl From<settings::StartPage> for Tab {
    fn from(page: settings::StartPage) -> Self {
        match page {
            settings::StartPage::Overview => Self::Overview,
            settings::StartPage::Cleanup => Self::Cleanup,
            settings::StartPage::Disks => Self::Disks,
            settings::StartPage::Drivers => Self::Drivers,
            settings::StartPage::Space => Self::Space,
            settings::StartPage::Settings => Self::Settings,
        }
    }
}
#[derive(Clone, Copy, PartialEq, Eq)]
enum Work {
    Idle,
    Scanning,
    Deleting,
    Analyzing,
    Optimizing,
    DriverScan,
    DriverDownload,
    DriverInstall,
    DriverBackup,
    OldPreview,
    OldDelete,
    VendorScan,
    VendorDownload,
    VendorLaunch,
    SpaceScan,
}
enum Event {
    Drives(Vec<disks::Drive>),
    Scanned(cleaner::Scan),
    Deleted(usize, u64, usize),
    DeleteProgress(usize),
    DiskProgress(char, disks::Stats),
    DiskIssue(char, String),
    DiskDone(Result<disks::Stats, String>),
    Driver(drivers::Message),
    BackupProgress(usize),
    BackupDone(Result<driver_backup::Report, String>),
    OldPreview(Result<(old_windows::Identity, old_windows::Summary), String>),
    OldRemoved(Result<old_windows::Summary, String>),
    Vendors(Result<vendors::Scan, String>),
    VendorProgress(u64, Option<u64>),
    VendorDownloaded(Result<(usize, std::path::PathBuf), String>),
    VendorBatchItem(usize, Result<std::path::PathBuf, String>),
    VendorBatchDone(bool, usize),
    VendorLaunched(Result<(), String>),
    SpaceProgress(u64, u64),
    SpaceDone(Result<space::Report, String>),
}
#[derive(Clone)]
struct Log {
    message: String,
    tone: LogTone,
    time: String,
}
#[derive(Clone, Copy)]
enum LogTone {
    Normal,
    Accent,
    Warning,
    Error,
}
impl LogTone {
    fn from_color(color: Color32) -> Self {
        if color == c_red() {
            Self::Error
        } else if color == c_warn() {
            Self::Warning
        } else if color == c_accent() {
            Self::Accent
        } else {
            Self::Normal
        }
    }
    fn color(self) -> Color32 {
        match self {
            Self::Normal => c_text(),
            Self::Accent => c_accent(),
            Self::Warning => c_warn(),
            Self::Error => c_red(),
        }
    }
}

struct App {
    brand: egui::TextureHandle,
    launcher_hero: Option<egui::TextureHandle>,
    launcher_hero_loaded: bool,
    steam_hero: Option<egui::TextureHandle>,
    steam_hero_loaded: bool,
    curseforge_hero: Option<egui::TextureHandle>,
    curseforge_hero_loaded: bool,
    curseforge_query: String,
    vk_query: String,
    telegram_query: String,
    telegram_menu: bool,
    tab: Tab,
    prefs: settings::Preferences,
    settings_section: settings_ui::Section,
    theme_filter: themes_ui::Filter,
    theme_query: String,
    theme_save_error: Option<String>,
    updater: updater::Updater,
    app_tools: app_tools::Tools,
    confirm_reset_settings: bool,
    work: Work,
    drives: Vec<disks::Drive>,
    drive_loading: bool,
    selected_drive: Option<char>,
    other_target: Option<char>,
    options: cleaner::Options,
    items: Vec<cleaner::Item>,
    selected: Vec<bool>,
    scan_note: String,
    progress: String,
    stats: Option<(char, disks::Stats)>,
    logs: Vec<Log>,
    tx: ui_events::Sender<Event>,
    rx: Receiver<Event>,
    cancel: Arc<AtomicBool>,
    confirm_delete: bool,
    confirm_optimize: bool,
    optimize_all: bool,
    pending_optimization: Option<Option<char>>,
    admin: bool,
    driver_cmd: Option<Sender<drivers::Command>>,
    driver_items: Vec<drivers::Driver>,
    driver_selected: Vec<bool>,
    driver_status: String,
    confirm_drivers: bool,
    download_only: bool,
    accept_driver_terms: bool,
    backup_note: String,
    backup_path: Option<std::path::PathBuf>,
    confirm_backup: bool,
    confirm_bulk: bool,
    bulk_terms: bool,
    bulk_vendor_queue: Vec<(usize, vendor_packages::Package)>,
    old_preview: Option<(old_windows::Identity, old_windows::Summary)>,
    old_note: String,
    confirm_old: bool,
    accept_old: bool,
    vendor_scan: Option<vendors::Scan>,
    vendor_note: String,
    vendor_then_update: bool,
    vendor_files: std::collections::HashMap<usize, std::path::PathBuf>,
    confirm_vendor_install: Option<usize>,
    vendor_install_after_download: bool,
    space_drive: Option<char>,
    space_report: Option<space::Report>,
    space_files_view: bool,
    space_note: String,
}

fn size(n: u64) -> String {
    if n >= 1 << 30 {
        format!("{:.2} ГБ", n as f64 / (1u64 << 30) as f64)
    } else if n >= 1 << 20 {
        format!("{:.1} МБ", n as f64 / (1u64 << 20) as f64)
    } else if n >= 1 << 10 {
        format!("{:.1} КБ", n as f64 / 1024.0)
    } else {
        format!("{n} Б")
    }
}
fn style(ctx: &egui::Context, prefs: &settings::Preferences) {
    let mut s = (*ctx.style()).clone();
    s.visuals = if theme::current().light() {
        egui::Visuals::light()
    } else {
        egui::Visuals::dark()
    };
    s.visuals.panel_fill = c_bg();
    s.visuals.window_fill = c_card();
    s.visuals.window_stroke = Stroke::new(1.0_f32, c_border());
    s.visuals.override_text_color = Some(c_text());
    s.visuals.hyperlink_color = c_accent();
    s.visuals.warn_fg_color = c_warn();
    s.visuals.error_fg_color = c_red();
    s.visuals.faint_bg_color = theme::mix(c_card(), c_bg(), 0.35);
    s.visuals.extreme_bg_color = if theme::current().telegram() {
        c_card()
    } else {
        c_bg()
    };
    s.visuals.code_bg_color = c_card();
    s.visuals.widgets.noninteractive.bg_fill = c_card();
    s.visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, c_border());
    s.visuals.widgets.inactive.bg_fill = c_card();
    s.visuals.widgets.inactive.corner_radius = CornerRadius::same(theme::current().radius() / 2);
    s.visuals.widgets.hovered.bg_fill = theme::mix(c_card(), c_accent(), 0.14);
    s.visuals.widgets.active.bg_fill = theme::mix(c_card(), c_accent(), 0.24);
    s.visuals.widgets.open.bg_fill = c_card();
    for widget in [
        &mut s.visuals.widgets.noninteractive,
        &mut s.visuals.widgets.inactive,
        &mut s.visuals.widgets.hovered,
        &mut s.visuals.widgets.active,
        &mut s.visuals.widgets.open,
    ] {
        widget.fg_stroke = Stroke::new(1.0_f32, c_text());
        widget.weak_bg_fill = c_card();
        widget.bg_stroke = Stroke::new(1.0_f32, c_border());
        widget.corner_radius = CornerRadius::same((theme::current().radius() / 2).max(1));
    }
    s.visuals.selection.bg_fill = theme::mix(c_card(), c_accent(), 0.32);
    s.visuals.selection.stroke = Stroke::new(1.0_f32, c_accent());
    s.spacing.item_spacing = if prefs.compact {
        egui::vec2(8.0, 6.0)
    } else {
        egui::vec2(10.0, 10.0)
    };
    s.spacing.button_padding = if prefs.compact {
        egui::vec2(12.0, 7.0)
    } else {
        egui::vec2(16.0, 10.0)
    };
    s.spacing.interact_size.y = if prefs.compact { 30.0 } else { 36.0 };
    s.animation_time = if prefs.reduced_motion { 0.0 } else { 0.15 };
    s.scroll_animation = if prefs.reduced_motion {
        egui::style::ScrollAnimation::none()
    } else {
        Default::default()
    };
    s.text_styles
        .insert(egui::TextStyle::Body, FontId::proportional(17.0));
    s.text_styles
        .insert(egui::TextStyle::Button, FontId::proportional(16.0));
    s.text_styles
        .insert(egui::TextStyle::Small, FontId::proportional(14.0));
    ctx.set_style_of(egui::Theme::Dark, s.clone());
    ctx.set_style_of(egui::Theme::Light, s);
    ctx.set_theme(if theme::current().light() {
        egui::Theme::Light
    } else {
        egui::Theme::Dark
    });
}
fn install_fonts(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    if let Some(root) = std::env::var_os("SystemRoot") {
        let p = std::path::PathBuf::from(&root)
            .join("Fonts")
            .join("segoeui.ttf");
        if let Ok(data) = std::fs::read(p) {
            fonts
                .font_data
                .insert("segoe".into(), Arc::new(egui::FontData::from_owned(data)));
            fonts
                .families
                .entry(egui::FontFamily::Proportional)
                .or_default()
                .insert(0, "segoe".into());
        }
        let italic = std::path::PathBuf::from(&root)
            .join("Fonts")
            .join("segoeuiz.ttf");
        if let Ok(data) = std::fs::read(italic) {
            fonts.font_data.insert(
                "segoe-bold-italic".into(),
                Arc::new(egui::FontData::from_owned(data)),
            );
        }
        let bold = std::path::PathBuf::from(root)
            .join("Fonts")
            .join("segoeuib.ttf");
        if let Ok(data) = std::fs::read(bold) {
            fonts.font_data.insert(
                "segoe-bold".into(),
                Arc::new(egui::FontData::from_owned(data)),
            );
        }
    }
    let mut bold_family = vec![];
    if fonts.font_data.contains_key("segoe-bold") {
        bold_family.push("segoe-bold".into());
    }
    bold_family.extend(
        fonts.families[&egui::FontFamily::Proportional]
            .iter()
            .cloned(),
    );
    let mut italic_family = vec![];
    if fonts.font_data.contains_key("segoe-bold-italic") {
        italic_family.push("segoe-bold-italic".into());
    }
    italic_family.extend(bold_family.iter().cloned());
    fonts.families.insert(
        egui::FontFamily::Name("studio-italic".into()),
        italic_family,
    );
    fonts
        .families
        .insert(egui::FontFamily::Name("studio-bold".into()), bold_family);
    fa_icons::register(&mut fonts);
    ctx.set_fonts(fonts);
}

fn icon(p: &egui::Painter, rect: Rect, kind: usize, color: Color32) {
    fa_icons::paint(p, rect, kind, color);
}
// Place a control over artwork without moving the surrounding layout cursor.
fn placed_button(
    ui: &mut egui::Ui,
    rect: Rect,
    id: &str,
    button: impl egui::Widget,
) -> egui::Response {
    let mut child = ui.new_child(
        egui::UiBuilder::new()
            .id_salt(("placed-button", id))
            .max_rect(rect)
            .layout(Layout::centered_and_justified(egui::Direction::TopDown)),
    );
    child.add(button)
}
fn icon_button(ui: &mut egui::Ui, kind: usize, label: &str) -> bool {
    let enabled = ui.is_enabled();
    let (r, response) = ui.allocate_exact_size(
        egui::vec2(34.0, 34.0),
        if enabled {
            Sense::click()
        } else {
            Sense::hover()
        },
    );
    if enabled && (response.hovered() || response.has_focus()) {
        ui.painter()
            .rect_filled(r, 7, theme::mix(c_nav(), c_accent(), 0.14));
    }
    if enabled && response.has_focus() {
        ui.painter()
            .rect_stroke(r, 7, Stroke::new(1.5_f32, c_accent()), StrokeKind::Inside);
    }
    fa_icons::paint(
        ui.painter(),
        r.shrink(8.0),
        kind,
        if enabled { c_text() } else { c_muted() },
    );
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, enabled, label));
    if enabled && response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    let clicked = response.clicked();
    response.on_hover_text(label);
    clicked
}
fn logo(p: &egui::Painter, r: Rect, texture: egui::TextureId) {
    p.image(
        texture,
        r,
        Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
        Color32::WHITE,
    );
}
fn nav_color(i: usize) -> Color32 {
    let colors: [Color32; NAV_ITEMS.len()] = [
        c_blue(),
        c_accent(),
        theme::mix(c_blue(), c_text(), 0.18),
        c_violet(),
        c_warn(),
        c_accent(),
        c_violet(),
        c_blue(),
    ];
    colors.get(i).copied().unwrap_or_else(c_accent)
}
fn paint_section_icon(p: &egui::Painter, r: Rect, kind: usize, color: Color32) {
    icon(
        p,
        Rect::from_center_size(r.center(), egui::vec2(r.width() * 0.76, r.height() * 0.76)),
        kind,
        color,
    );
}
fn panel(ui: &mut egui::Ui, f: impl FnOnce(&mut egui::Ui)) {
    let angular = theme::current().angular();
    let steam = theme::current() == theme::Theme::SteamClient;
    egui::Frame::new()
        .fill(if angular { c_bg() } else { c_card() })
        .stroke(if angular || steam {
            Stroke::NONE
        } else {
            Stroke::new(1.0_f32, c_border())
        })
        .corner_radius(theme::current().radius())
        .inner_margin(if ui.style().spacing.item_spacing.y < 9.0 {
            14
        } else {
            20
        })
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            if angular {
                ui.separator();
            }
            f(ui);
        });
}
fn heading(text: &str, size: f32) -> RichText {
    RichText::new(text)
        .font(FontId::new(
            size,
            egui::FontFamily::Name("studio-bold".into()),
        ))
        .color(c_text())
}
fn toggle_row(ui: &mut egui::Ui, value: &mut bool, title: &str, description: &str) {
    let enabled = ui.is_enabled();
    let (r, response) = ui.allocate_exact_size(
        egui::vec2(ui.available_width(), 62.0),
        if enabled {
            Sense::click()
        } else {
            Sense::hover()
        },
    );
    if response.clicked() {
        *value = !*value;
    }
    response.widget_info(|| {
        egui::WidgetInfo::selected(egui::WidgetType::Checkbox, enabled, *value, title)
    });
    let p = ui.painter().with_clip_rect(r);
    let fill = if response.hovered() {
        theme::mix(c_card(), c_accent(), 0.10)
    } else {
        theme::mix(c_card(), c_bg(), 0.25)
    };
    let radius = (theme::current().radius() * 2 / 3).max(1);
    if theme::current().angular() {
        p.rect_filled(r, 0, c_bg());
        p.line_segment(
            [r.left_bottom(), r.right_bottom()],
            Stroke::new(1.0_f32, c_border()),
        );
    } else {
        p.rect_filled(r, radius, fill);
        p.rect_stroke(
            r,
            CornerRadius::same(radius),
            Stroke::new(1.0_f32, c_border()),
            StrokeKind::Inside,
        );
    }
    let text_width = (r.width() - 70.0).max(0.0);
    paint_fitted(
        &p,
        r.left_top() + egui::vec2(14.0, 9.0),
        title,
        17.0,
        if enabled { c_text() } else { c_muted() },
        text_width,
    );
    paint_fitted(
        &p,
        r.left_top() + egui::vec2(14.0, 35.0),
        description,
        14.0,
        c_muted(),
        text_width,
    );
    let track = Rect::from_center_size(
        Pos2::new(r.right() - 34.0, r.center().y),
        egui::vec2(40.0, 23.0),
    );
    p.rect_filled(track, 12, if *value { c_accent() } else { c_border() });
    p.circle_filled(
        Pos2::new(
            if *value {
                track.right() - 11.5
            } else {
                track.left() + 11.5
            },
            track.center().y,
        ),
        8.0,
        if *value { c_dark() } else { c_muted() },
    );
    response.on_hover_text(description);
}
fn paint_fitted(p: &egui::Painter, pos: Pos2, text: &str, size: f32, color: Color32, width: f32) {
    let font = FontId::proportional(size);
    let mut galley = p.layout_no_wrap(text.to_owned(), font.clone(), color);
    if galley.size().x > width {
        let chars: Vec<char> = text.chars().collect();
        let (mut lo, mut hi) = (0, chars.len());
        while lo < hi {
            let mid = (lo + hi).div_ceil(2);
            let candidate = chars[..mid].iter().collect::<String>() + "…";
            if p.layout_no_wrap(candidate, font.clone(), color).size().x <= width {
                lo = mid;
            } else {
                hi = mid - 1;
            }
        }
        galley = p.layout_no_wrap(chars[..lo].iter().collect::<String>() + "…", font, color);
    }
    p.galley(pos, galley, color);
}
fn button_icon(text: &str) -> Option<usize> {
    let rules = [
        ("Отменить", 17),
        ("Отмена", 17),
        ("Остановить", 21),
        ("Снять выбор", 17),
        ("Выбрать", 9),
        ("Проверить", 5),
        ("Найти", 5),
        ("Анализ", 5),
        ("Удалить", 6),
        ("Очистить журнал", 6),
        ("Очистить", 1),
        ("Установить", 13),
        ("Скачать", 7),
        ("Только скачать", 7),
        ("Оптимизировать", 12),
        ("Переустановить", 8),
        ("Обновить", 8),
        ("Открыть папку", 19),
        ("Открыть копию", 19),
        ("Открыть", 18),
        ("Запустить", 20),
        ("Начать", 20),
        ("Сохранить", 26),
        ("Экспорт", 7),
        ("Включить защиту", 27),
        ("Светлая", 15),
        ("Тёмная", 16),
    ];
    rules
        .into_iter()
        .find(|(prefix, _)| text.starts_with(prefix))
        .map(|(_, icon)| icon)
}
fn action_button(ui: &mut egui::Ui, text: &str, enabled: bool, primary: bool) -> bool {
    let enabled = enabled && ui.is_enabled();
    let kind = button_icon(text);
    let color = if !enabled {
        c_muted()
    } else if primary {
        c_dark()
    } else {
        c_text()
    };
    let font = if primary && theme::current().angular() {
        FontId::new(15.0, egui::FontFamily::Name("studio-italic".into()))
    } else if primary {
        FontId::new(15.0, egui::FontFamily::Name("studio-bold".into()))
    } else {
        FontId::proportional(15.0)
    };
    let galley = ui.painter().layout_no_wrap(text.to_owned(), font, color);
    let icon_space = if kind.is_some() { 25.0 } else { 0.0 };
    let width = (galley.size().x + 30.0 + icon_space).max(if primary { 110.0 } else { 90.0 });
    let (r, response) = ui.allocate_exact_size(
        egui::vec2(width, 40.0),
        if enabled {
            Sense::click()
        } else {
            Sense::hover()
        },
    );
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, enabled, text));
    let fill = if !enabled {
        c_card()
    } else if primary {
        if response.is_pointer_button_down_on() {
            theme::mix(c_accent(), c_text(), 0.20)
        } else if response.hovered() {
            theme::mix(c_accent(), c_text(), 0.12)
        } else {
            c_accent()
        }
    } else if response.is_pointer_button_down_on() {
        theme::mix(c_card(), c_accent(), 0.22)
    } else if response.hovered() {
        theme::mix(c_card(), c_accent(), 0.12)
    } else {
        c_card()
    };
    let p = ui.painter();
    let radius = (theme::current().radius() * 2 / 3).max(1);
    let stroke = Stroke::new(
        1.0_f32,
        if enabled && primary {
            theme::mix(c_accent(), c_text(), 0.25)
        } else if response.hovered() && enabled {
            c_blue()
        } else {
            c_border()
        },
    );
    if theme::current().angular() {
        vodka_ui::angled(p, r, fill, stroke);
    } else {
        p.rect_filled(r, radius, fill);
        p.rect_stroke(r, radius, stroke, StrokeKind::Inside);
    }
    if enabled && response.has_focus() {
        p.rect_stroke(
            r.shrink(2.0),
            radius,
            Stroke::new(2.0_f32, c_blue()),
            StrokeKind::Inside,
        );
    }
    if enabled && response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    let color = theme::ensure_contrast(color, fill, c_text(), if enabled { 4.5 } else { 3.0 });
    let content_width = galley.size().x + icon_space;
    let x = r.center().x - content_width / 2.0;
    if let Some(kind) = kind {
        icon(
            p,
            Rect::from_center_size(Pos2::new(x + 9.0, r.center().y), egui::vec2(18.0, 18.0)),
            kind,
            if enabled && !primary {
                c_accent()
            } else {
                color
            },
        );
    }
    p.galley_with_override_text_color(
        Pos2::new(x + icon_space, r.center().y - galley.size().y / 2.0),
        galley,
        color,
    );
    response.clicked()
}
fn primary(ui: &mut egui::Ui, text: &str, enabled: bool) -> bool {
    action_button(ui, text, enabled, true)
}
fn secondary(ui: &mut egui::Ui, text: &str, enabled: bool) -> bool {
    action_button(ui, text, enabled, false)
}
fn bar(ui: &mut egui::Ui, fraction: f32, color: Color32) {
    let (r, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 8.0), Sense::hover());
    ui.painter().rect_filled(r, 4, c_border());
    let fill = Rect::from_min_size(
        r.min,
        egui::vec2(r.width() * fraction.clamp(0.0, 1.0), r.height()),
    );
    ui.painter().rect_filled(fill, 4, color);
}
fn muted(ui: &mut egui::Ui, text: &str) {
    ui.label(RichText::new(text).size(16.0).color(c_muted()));
}

impl App {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let prefs = settings::load();
        theme::set(theme::load());
        style(&cc.egui_ctx, &prefs);
        install_fonts(&cc.egui_ctx);
        cc.egui_ctx.set_zoom_factor(prefs.zoom as f32 / 100.0);
        let image = egui::ColorImage::from_rgba_unmultiplied(
            [128, 128],
            include_bytes!(concat!(env!("OUT_DIR"), "/studio-icon.rgba")),
        );
        let brand = cc
            .egui_ctx
            .load_texture("diskcare-brand", image, egui::TextureOptions::LINEAR);
        let (tx, rx) = ui_events::channel(&cc.egui_ctx);
        let t = tx.clone();
        thread::spawn(move || {
            let _ = t.send(Event::Drives(disks::list()));
        });
        let admin = disks::elevated();
        let mode = std::env::args().nth(1).unwrap_or_default();
        let mut app = Self {
            brand,
            launcher_hero: None,
            launcher_hero_loaded: false,
            steam_hero: None,
            steam_hero_loaded: false,
            curseforge_hero: None,
            curseforge_hero_loaded: false,
            curseforge_query: String::new(),
            vk_query: String::new(),
            telegram_query: String::new(),
            telegram_menu: false,
            tab: if mode == "--admin-old-windows" {
                Tab::Cleanup
            } else if mode == "--admin-drivers" {
                Tab::Drivers
            } else if mode == "--admin"
                || mode == "--optimize-all"
                || mode.starts_with("--optimize-drive-")
            {
                Tab::Disks
            } else {
                Tab::from(prefs.startup)
            },
            prefs,
            settings_section: settings_ui::Section::default(),
            theme_filter: themes_ui::Filter::default(),
            theme_query: String::new(),
            theme_save_error: None,
            updater: updater::Updater::new(&cc.egui_ctx),
            app_tools: app_tools::Tools::new(&cc.egui_ctx),
            confirm_reset_settings: false,
            work: Work::Idle,
            drives: vec![],
            drive_loading: true,
            selected_drive: None,
            other_target: None,
            options: Default::default(),
            items: vec![],
            selected: vec![],
            scan_note: String::new(),
            progress: String::new(),
            stats: None,
            logs: vec![],
            tx,
            rx,
            cancel: Arc::new(AtomicBool::new(false)),
            confirm_delete: false,
            confirm_optimize: false,
            optimize_all: false,
            pending_optimization: if admin && mode == "--optimize-all" {
                Some(None)
            } else if admin {
                mode.strip_prefix("--optimize-drive-")
                    .and_then(|s| if s.len() == 1 { s.chars().next() } else { None })
                    .filter(|c| c.is_ascii_uppercase())
                    .map(Some)
            } else {
                None
            },
            admin,
            driver_cmd: None,
            driver_items: vec![],
            driver_selected: vec![],
            driver_status: String::new(),
            confirm_drivers: false,
            download_only: false,
            accept_driver_terms: false,
            backup_note: String::new(),
            backup_path: None,
            confirm_backup: false,
            confirm_bulk: false,
            bulk_terms: false,
            bulk_vendor_queue: vec![],
            old_preview: None,
            old_note: String::new(),
            confirm_old: false,
            accept_old: false,
            vendor_scan: None,
            vendor_note: String::new(),
            vendor_then_update: false,
            vendor_files: std::collections::HashMap::new(),
            confirm_vendor_install: None,
            vendor_install_after_download: false,
            space_drive: None,
            space_report: None,
            space_files_view: false,
            space_note: String::new(),
        };
        app.log("DiskCare запущен.", c_accent());
        if mode == "--admin-drivers" && admin {
            app.scan_drivers();
        }
        app
    }
    fn log(&mut self, message: impl Into<String>, color: Color32) {
        let mut time: windows_sys::Win32::Foundation::SYSTEMTIME = unsafe { std::mem::zeroed() };
        unsafe { windows_sys::Win32::System::SystemInformation::GetLocalTime(&mut time) };
        self.logs.push(Log {
            message: message.into(),
            tone: LogTone::from_color(color),
            time: format!("{:02}:{:02}:{:02}", time.wHour, time.wMinute, time.wSecond),
        });
        if self.logs.len() > 200 {
            self.logs.remove(0);
        }
    }
    fn events(&mut self, ctx: &egui::Context) {
        // Keep a burst of progress messages from monopolizing a frame.
        for index in 0..256 {
            let Ok(event) = self.rx.try_recv() else {
                break;
            };
            if index == 255 {
                ctx.request_repaint();
            }
            match event {
                Event::SpaceProgress(files, bytes) => {
                    self.space_note = format!("Проверено {files} файлов · {}", size(bytes));
                }
                Event::SpaceDone(result) => {
                    self.work = Work::Idle;
                    let failed = result.is_err();
                    match result {
                        Ok(report) => {
                            self.space_note = format!(
                                "{}Файлов {}, объём {}, пропущено {}.",
                                if report.stopped {
                                    "Поиск остановлен. "
                                } else {
                                    ""
                                },
                                report.files,
                                size(report.bytes),
                                report.skipped
                            );
                            self.space_report = Some(report);
                        }
                        Err(e) => {
                            self.space_note = e;
                            self.space_report = None;
                        }
                    }
                    self.log(
                        self.space_note.clone(),
                        if failed { c_red() } else { c_accent() },
                    );
                }
                Event::Vendors(result) => {
                    self.work = Work::Idle;
                    let failed = result.is_err();
                    self.vendor_files.clear();
                    match result {
                        Ok(scan) => {
                            self.vendor_note =
                                format!("Проверено устройств · {}", scan.offers.len());
                            self.vendor_scan = Some(scan);
                        }
                        Err(e) => {
                            self.vendor_note = e;
                            self.vendor_scan = None;
                        }
                    }
                    self.log(
                        self.vendor_note.clone(),
                        if failed { c_red() } else { c_accent() },
                    );
                    if std::mem::take(&mut self.vendor_then_update) {
                        self.scan_drivers();
                    }
                }
                Event::VendorProgress(bytes, total) => {
                    self.vendor_note = match total {
                        Some(n) if n > 0 => {
                            format!(
                                "Загрузка NVIDIA · {:.0}%",
                                (bytes as f64 * 100.0 / n as f64).min(100.0)
                            )
                        }
                        _ => format!("Загрузка NVIDIA · {:.1} МБ", bytes as f64 / 1_048_576.0),
                    };
                }
                Event::VendorDownloaded(result) => {
                    self.work = Work::Idle;
                    let install = std::mem::take(&mut self.vendor_install_after_download);
                    match result {
                        Ok((index, path)) => {
                            self.vendor_note =
                                format!("Пакет проверен и сохранён · {}", path.display());
                            self.vendor_files.insert(index, path.clone());
                            self.log(self.vendor_note.clone(), c_accent());
                            if install {
                                self.launch_vendor(path);
                            }
                        }
                        Err(e) => {
                            self.vendor_note = e.clone();
                            self.log(e, c_red());
                        }
                    }
                }
                Event::VendorBatchItem(index, result) => match result {
                    Ok(path) => {
                        self.vendor_files.insert(index, path.clone());
                        self.log(
                            format!("Скачан пакет NVIDIA · {}", path.display()),
                            c_accent(),
                        );
                    }
                    Err(e) => self.log(format!("Загрузка NVIDIA · {e}"), c_red()),
                },
                Event::VendorBatchDone(stopped, failed) => {
                    self.work = Work::Idle;
                    self.vendor_note = if stopped {
                        "Загрузка NVIDIA остановлена."
                    } else if failed > 0 {
                        "Часть пакетов NVIDIA не загружена. Подробности в журнале."
                    } else {
                        "Массовая загрузка NVIDIA завершена. Результаты в журнале."
                    }
                    .into();
                }
                Event::VendorLaunched(result) => {
                    self.work = Work::Idle;
                    match result {
                        Ok(()) => {
                            self.vendor_note =
                                "Установщик NVIDIA запущен. Завершите установку в его окне.".into();
                            self.log(self.vendor_note.clone(), c_accent());
                        }
                        Err(e) => {
                            self.vendor_note = e.clone();
                            self.log(e, c_red());
                        }
                    }
                }
                Event::OldPreview(result) => {
                    self.work = Work::Idle;
                    let failed = result.is_err();
                    match result {
                        Ok((id, summary)) => {
                            self.old_preview = Some((id, summary));
                            self.old_note = format!(
                                "Найдено {} файлов, около {}. Ссылок {}, пропущено {}.",
                                summary.files,
                                size(summary.bytes),
                                summary.links,
                                summary.skipped
                            );
                        }
                        Err(e) => {
                            self.old_preview = None;
                            self.old_note = e;
                        }
                    }
                    self.log(
                        self.old_note.clone(),
                        if failed { c_red() } else { c_accent() },
                    );
                }
                Event::OldRemoved(result) => {
                    self.work = Work::Idle;
                    self.old_preview = None;
                    self.old_note = match result {
                        Ok(s) if s.skipped == 0 => "Windows.old удалена.".into(),
                        Ok(s) => format!(
                            "Очистка завершена частично. Пропущено или не удалено: {}.",
                            s.skipped
                        ),
                        Err(e) => e,
                    };
                    self.log(self.old_note.clone(), c_warn());
                    self.refresh_drives();
                }
                Event::Drives(d) => {
                    if !d
                        .iter()
                        .any(|drive| Some(drive.letter) == self.selected_drive)
                    {
                        self.selected_drive = d.first().map(|d| d.letter);
                    }
                    if !d.iter().any(|drive| Some(drive.letter) == self.space_drive) {
                        self.space_drive = d.first().map(|d| d.letter);
                        self.space_report = None;
                        self.space_note.clear();
                    }
                    if self.other_target.is_some()
                        && !d
                            .iter()
                            .any(|drive| Some(drive.letter) == self.other_target)
                    {
                        self.other_target = None;
                        self.options.other = false;
                        self.items.clear();
                        self.selected.clear();
                        self.scan_note = "Выбранный диск отключён. Повторите проверку.".into();
                    }
                    if let Some(target) = self.pending_optimization.take() {
                        let eligible = d.iter().any(|drive| {
                            drive.can_optimize()
                                && target.is_none_or(|letter| drive.letter == letter)
                        });
                        if eligible {
                            self.optimize_all = target.is_none();
                            if let Some(letter) = target {
                                self.selected_drive = Some(letter);
                            }
                            self.confirm_optimize = true;
                        } else {
                            self.log("Выбранный диск недоступен для оптимизации.", c_warn());
                        }
                    }
                    self.drives = d;
                    self.drive_loading = false;
                }
                Event::Scanned(s) => {
                    self.work = Work::Idle;
                    self.scan_note = format!(
                        "Найдено {} файлов, {}. Пропущено {}.{}{}{}",
                        s.items.len(),
                        size(s.items.iter().map(|f| f.size).sum()),
                        s.skipped,
                        if s.limited {
                            " Достигнут лимит 10 000."
                        } else {
                            ""
                        },
                        if s.stopped {
                            " Поиск остановлен."
                        } else {
                            ""
                        },
                        if s.adobe_busy {
                            " Закройте программы Adobe и повторите проверку их кэша."
                        } else {
                            ""
                        }
                    );
                    self.selected = s
                        .items
                        .iter()
                        .map(|f| matches!(f.kind, cleaner::Kind::Temp | cleaner::Kind::Nvidia))
                        .collect();
                    self.items = s.items;
                    self.log(self.scan_note.clone(), c_accent());
                }
                Event::Deleted(n, b, s) => {
                    self.work = Work::Idle;
                    self.items.clear();
                    self.selected.clear();
                    self.scan_note = format!("Удалено {n} файлов, {}. Пропущено {s}.", size(b));
                    self.log(
                        self.scan_note.clone(),
                        if s > 0 { c_warn() } else { c_accent() },
                    );
                    self.refresh_drives();
                }
                Event::DeleteProgress(n) => self.progress = format!("Обработано {n} файлов"),
                Event::DiskProgress(letter, s) => {
                    self.progress = format!(
                        "{letter}:  •  проверено {}  •  фрагментировано {}  •  перемещено {}",
                        s.inspected, s.fragmented, s.moved
                    );
                    self.stats = Some((letter, s));
                }
                Event::DiskIssue(letter, e) => self.log(format!("{letter}: {e}"), c_warn()),
                Event::Driver(message) => {
                    match message {
                        drivers::Message::Found(items) => {
                            self.work = Work::Idle;
                            self.driver_status =
                                format!("Найдено обновлений драйверов · {}", items.len());
                            self.driver_selected = vec![false; items.len()];
                            self.driver_items = items;
                            self.log(self.driver_status.clone(), c_accent());
                        }
                        drivers::Message::Stage(text) => self.driver_status = text,
                        drivers::Message::Cached(index) => {
                            if let Some(item) = self.driver_items.get_mut(index) {
                                item.downloaded = true;
                                item.license = None;
                            }
                        }
                        drivers::Message::DownloadDone(failed) => {
                            self.work = Work::Idle;
                            self.driver_status = if failed > 0 {
                                format!("Не удалось загрузить пакетов: {failed}. Подробности в журнале.")
                            } else {
                                "Загрузка завершена. Результаты отдельных пакетов доступны в журнале.".into()
                            };
                            self.log(
                                self.driver_status.clone(),
                                if failed > 0 { c_warn() } else { c_accent() },
                            );
                            self.start_vendor_batch();
                        }
                        drivers::Message::Item(text, ok) => {
                            self.log(text.clone(), if ok { c_accent() } else { c_red() });
                            self.driver_status = text;
                        }
                        drivers::Message::Done { reboot, failed } => {
                            self.work = Work::Idle;
                            self.driver_cmd = None;
                            self.driver_items.clear();
                            self.driver_selected.clear();
                            self.driver_status = if failed {
                                "Установка прервана из-за ошибки. Подробности в журнале. Повторите поиск.".into()
                            } else if reboot {
                                "Требуется перезагрузка. После неё повторите поиск.".into()
                            } else {
                                "Операция завершена. Проверьте журнал и повторите поиск.".into()
                            };
                            self.log(
                                self.driver_status.clone(),
                                if failed {
                                    c_red()
                                } else if reboot {
                                    c_warn()
                                } else {
                                    c_accent()
                                },
                            );
                        }
                        drivers::Message::Error(e) => {
                            self.work = Work::Idle;
                            self.driver_cmd = None;
                            self.driver_status = e.clone();
                            self.log(e, c_red());
                        }
                    }
                }
                Event::BackupProgress(count) => {
                    self.backup_note = format!("Экспортируем пакеты · {count}");
                }
                Event::BackupDone(result) => {
                    self.work = Work::Idle;
                    match result {
                        Ok(report) => {
                            self.backup_note = format!(
                                "{}Пакетов сохранено · {}. Пропущено устройств · {}.",
                                if report.stopped {
                                    "Остановлено. "
                                } else {
                                    ""
                                },
                                report.packages,
                                report.skipped
                            );
                            self.backup_path = Some(report.path);
                            self.log(
                                self.backup_note.clone(),
                                if report.stopped { c_warn() } else { c_accent() },
                            );
                        }
                        Err(e) => {
                            self.backup_note = e.clone();
                            self.log(e, c_red());
                        }
                    }
                }
                Event::DiskDone(result) => {
                    self.work = Work::Idle;
                    match result {
                        Ok(s) => {
                            let text = format!("{}Проверено {}, фрагментировано {}, перемещено {}, частично {}, пропущено {}, ошибок дисков {}.",
                                if s.stopped { "Остановлено. " } else { "Завершено. " },s.inspected,s.fragmented,s.moved,s.partial,s.skipped,s.failed_drives);
                            self.progress = text.clone();
                            self.log(
                                text,
                                if s.partial > 0 || s.failed_drives > 0 {
                                    c_warn()
                                } else {
                                    c_accent()
                                },
                            );
                        }
                        Err(e) => {
                            self.progress = e.clone();
                            self.log(e, c_red());
                        }
                    }
                    self.refresh_drives();
                }
            }
        }
    }
    fn refresh_drives(&mut self) {
        if self.drive_loading {
            return;
        }
        self.drive_loading = true;
        let tx = self.tx.clone();
        thread::spawn(move || {
            let _ = tx.send(Event::Drives(disks::list()));
        });
    }
    fn start_scan(&mut self) {
        if self.work != Work::Idle {
            return;
        }
        if !(self.options.temp
            || self.options.nvidia
            || self.options.emulator
            || self.options.adobe
            || self.options.other)
        {
            self.scan_note = "Выберите хотя бы одну категорию.".into();
            return;
        }
        self.work = Work::Scanning;
        self.cancel.store(false, Ordering::Relaxed);
        self.items.clear();
        self.selected.clear();
        self.scan_note = "Поиск файлов…".into();
        let drives = self
            .drives
            .iter()
            .filter(|d| self.other_target.is_none() || Some(d.letter) == self.other_target)
            .cloned()
            .collect::<Vec<_>>();
        let (tx, cancel, options) = (self.tx.clone(), self.cancel.clone(), self.options);
        thread::spawn(move || {
            let _ = tx.send(Event::Scanned(cleaner::scan(options, &drives, &cancel)));
        });
    }
    fn start_delete(&mut self) {
        if self.work != Work::Idle {
            return;
        }
        let items: Vec<_> = self
            .items
            .iter()
            .zip(&self.selected)
            .filter(|(_, s)| **s)
            .map(|(f, _)| f.clone())
            .collect();
        if items.is_empty() {
            return;
        }
        self.work = Work::Deleting;
        self.progress = "Удаление…".into();
        let tx = self.tx.clone();
        thread::spawn(move || {
            let (n, b, s) = cleaner::delete(items, |n| {
                let _ = tx.send(Event::DeleteProgress(n));
            });
            let _ = tx.send(Event::Deleted(n, b, s));
        });
    }
    fn start_disk(&mut self, optimize: bool, all: bool) {
        if self.work != Work::Idle {
            return;
        }
        let drives: Vec<_> = if all {
            self.drives
                .iter()
                .filter(|d| d.can_optimize())
                .cloned()
                .collect()
        } else {
            self.drives
                .iter()
                .filter(|d| {
                    Some(d.letter) == self.selected_drive && (!optimize || d.can_optimize())
                })
                .cloned()
                .collect()
        };
        if drives.is_empty() {
            return;
        }
        if optimize && !self.admin {
            match disks::restart_for_optimization(all, self.selected_drive) {
                Ok(()) => self.log(
                    "Открыто окно с правами администратора. Подтвердите выбранную операцию в нём.",
                    c_accent(),
                ),
                Err(e) => self.log(e, c_red()),
            }
            return;
        }
        self.work = if optimize {
            Work::Optimizing
        } else {
            Work::Analyzing
        };
        self.cancel.store(false, Ordering::Relaxed);
        self.stats = None;
        self.progress = if optimize {
            "Подготовка карты свободных кластеров…".into()
        } else {
            "Анализ файлов…".into()
        };
        let (tx, cancel) = (self.tx.clone(), self.cancel.clone());
        thread::spawn(move || {
            let mut total = disks::Stats::default();
            let mut completed = 0;
            for drive in drives {
                if cancel.load(Ordering::Relaxed) {
                    total.stopped = true;
                    break;
                }
                let previous = total.clone();
                match disks::process(&drive, optimize, &cancel, |s| {
                    let mut combined = previous.clone();
                    combined.merge(s);
                    let _ = tx.send(Event::DiskProgress(drive.letter, combined));
                }) {
                    Ok(s) => {
                        total.merge(&s);
                        completed += 1;
                    }
                    Err(e) => {
                        total.failed_drives += 1;
                        let _ = tx.send(Event::DiskIssue(drive.letter, e));
                    }
                }
            }
            let result = if completed == 0 && !total.stopped {
                Err("Операция не выполнена. Подробности в журнале.".into())
            } else {
                Ok(total)
            };
            let _ = tx.send(Event::DiskDone(result));
        });
    }
    fn stop(&mut self) {
        self.cancel.store(true, Ordering::Relaxed);
        self.progress = "Остановка после текущей операции…".into();
        self.scan_note = "Остановка поиска…".into();
    }
    fn scan_drivers(&mut self) {
        if self.work != Work::Idle {
            return;
        }
        if let Some(cmd) = self.driver_cmd.take() {
            let _ = cmd.send(drivers::Command::Stop);
        }
        let (cmd, rx) = mpsc::channel();
        self.driver_cmd = Some(cmd);
        self.driver_items.clear();
        self.driver_selected.clear();
        self.driver_status = "Поиск совместимых драйверов через Windows Update…".into();
        self.work = Work::DriverScan;
        let tx = self.tx.clone();
        thread::spawn(move || {
            drivers::worker(rx, |message| {
                let _ = tx.send(Event::Driver(message));
            });
        });
    }
    fn run_drivers(&mut self) {
        if self.work != Work::Idle || (!self.download_only && !self.admin) {
            return;
        }
        let indices: Vec<_> = self
            .driver_selected
            .iter()
            .enumerate()
            .filter(|(i, selected)| **selected && self.driver_items[*i].blocked.is_none())
            .map(|(i, _)| i)
            .collect();
        if indices.is_empty()
            || (indices
                .iter()
                .any(|&i| self.driver_items[i].license.is_some())
                && !self.accept_driver_terms)
        {
            return;
        }
        let sent = self
            .driver_cmd
            .as_ref()
            .map(|cmd| {
                let command = if self.download_only {
                    drivers::Command::Download {
                        indices,
                        accept_licenses: self.accept_driver_terms,
                    }
                } else {
                    drivers::Command::Install {
                        indices,
                        accept_licenses: self.accept_driver_terms,
                    }
                };
                cmd.send(command).is_ok()
            })
            .unwrap_or(false);
        if sent {
            self.work = if self.download_only {
                Work::DriverDownload
            } else {
                Work::DriverInstall
            };
            self.driver_status = if self.download_only {
                "Подготовка загрузки…"
            } else {
                "Подготовка установки…"
            }
            .into();
        } else {
            self.driver_status = "Сеанс поиска завершён. Повторите поиск.".into();
            self.log(self.driver_status.clone(), c_red());
        }
        self.accept_driver_terms = false;
    }
    fn elevate_drivers(&mut self) {
        match disks::restart_for_drivers() {
            Ok(()) => self.log(
                "Открыт раздел драйверов с правами администратора. Поиск начнётся автоматически.",
                c_accent(),
            ),
            Err(e) => {
                self.driver_status = e.clone();
                self.log(e, c_red());
            }
        }
    }
    fn sidebar(&mut self, ctx: &egui::Context) {
        let narrow = ctx.screen_rect().width() < 900.0;
        egui::SidePanel::left("sidebar")
            .exact_width(if narrow { 64.0 } else { 224.0 })
            .resizable(false)
            .frame(
                egui::Frame::new()
                    .fill(c_nav())
                    .inner_margin(if narrow { 8 } else { 18 }),
            )
            .show(ctx, |ui| {
                let nav_height =
                    (ui.available_height() - if narrow { 0.0 } else { 110.0 }).max(40.0);
                egui::ScrollArea::vertical()
                    .id_salt("sidebar-navigation")
                    .max_height(nav_height)
                    .auto_shrink([false, true])
                    .show(ui, |ui| {
                        ui.add_space(20.0);
                        if !narrow {
                            ui.label(
                                RichText::new("РАБОЧЕЕ ПРОСТРАНСТВО")
                                    .size(10.0)
                                    .strong()
                                    .color(c_muted()),
                            );
                            ui.add_space(7.0);
                        }
                        for (i, (tab, label)) in NAV_ITEMS.into_iter().enumerate() {
                            let (r, response) = ui.allocate_exact_size(
                                egui::vec2(
                                    ui.available_width(),
                                    if self.prefs.compact { 36.0 } else { 43.0 },
                                ),
                                Sense::click(),
                            );
                            let selected = self.tab == tab;
                            if selected || response.hovered() {
                                ui.painter().rect_filled(
                                    r,
                                    9,
                                    if selected {
                                        theme::mix(c_nav(), c_accent(), 0.18)
                                    } else {
                                        c_card()
                                    },
                                );
                            }
                            if selected {
                                ui.painter().rect_filled(
                                    Rect::from_min_size(r.min, egui::vec2(3.0, r.height())),
                                    2,
                                    c_accent(),
                                );
                            }
                            let ir = Rect::from_center_size(
                                Pos2::new(
                                    if narrow {
                                        r.center().x
                                    } else {
                                        r.left() + 22.0
                                    },
                                    r.center().y,
                                ),
                                egui::vec2(20.0, 20.0),
                            );
                            paint_section_icon(
                                ui.painter(),
                                ir.expand(4.0),
                                match i {
                                    5 => 10,
                                    6 => 14,
                                    7 => 13,
                                    _ => i,
                                },
                                theme::ensure_contrast(
                                    if selected { c_accent() } else { nav_color(i) },
                                    if selected {
                                        theme::mix(c_nav(), c_accent(), 0.18)
                                    } else if response.hovered() {
                                        c_card()
                                    } else {
                                        c_nav()
                                    },
                                    c_text(),
                                    3.0,
                                ),
                            );
                            if !narrow {
                                ui.painter().text(
                                    Pos2::new(r.left() + 46.0, r.center().y),
                                    Align2::LEFT_CENTER,
                                    label,
                                    FontId::proportional(if label.chars().count() > 12 {
                                        14.5
                                    } else {
                                        16.0
                                    }),
                                    if selected { c_text() } else { c_muted() },
                                );
                            }
                            response.widget_info(|| {
                                egui::WidgetInfo::labeled(egui::WidgetType::Button, true, label)
                            });
                            if response.clicked() {
                                self.tab = tab;
                            }
                            if narrow {
                                response.on_hover_text(label);
                            }
                        }
                    });
                if !narrow {
                    ui.with_layout(Layout::bottom_up(Align::LEFT), |ui| {
                        muted(ui, concat!("Версия ", env!("CARGO_PKG_VERSION")));
                        muted(
                            ui,
                            if self.admin {
                                "Администратор"
                            } else {
                                "Обычные права"
                            },
                        );
                        ui.label(
                            RichText::new("Локальный режим")
                                .size(13.0)
                                .color(c_accent()),
                        );
                        ui.separator();
                    });
                }
            });
    }
    fn header(&self, ui: &mut egui::Ui, title: &str, subtitle: &str) {
        if theme::current() == theme::Theme::SteamClient {
            ui.label(heading(title, 26.0));
            muted(ui, subtitle);
            ui.add_space(12.0);
            return;
        }
        ui.horizontal(|ui| {
            ui.label(
                RichText::new("DISKCARE")
                    .size(11.0)
                    .strong()
                    .color(c_accent()),
            );
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let color = if self.work == Work::Idle {
                    c_accent()
                } else {
                    c_warn()
                };
                egui::Frame::new()
                    .fill(theme::mix(c_card(), c_accent(), 0.08))
                    .corner_radius(14)
                    .inner_margin(egui::Margin::symmetric(10, 5))
                    .show(ui, |ui| {
                        ui.label(
                            RichText::new(if self.work == Work::Idle {
                                "●  Готово"
                            } else {
                                "●  Выполняется"
                            })
                            .size(13.0)
                            .color(color),
                        );
                    });
            });
        });
        ui.add_space(14.0);
        ui.horizontal(|ui| {
            let i = match self.tab {
                Tab::Overview => 0,
                Tab::Cleanup => 1,
                Tab::Disks => 2,
                Tab::Drivers => 3,
                Tab::Activity => 4,
                Tab::Space => 5,
                Tab::Settings => 6,
                Tab::Applications => 7,
            };
            let (r, _) = ui.allocate_exact_size(egui::vec2(38.0, 38.0), Sense::hover());
            paint_section_icon(
                ui.painter(),
                r,
                match i {
                    5 => 10,
                    6 => 14,
                    7 => 13,
                    _ => i,
                },
                theme::ensure_contrast(nav_color(i), c_bg(), c_text(), 3.0),
            );
            ui.label(heading(title, 32.0));
        });
        muted(ui, subtitle);
        ui.add_space(20.0);
    }
    fn overview(&mut self, ui: &mut egui::Ui) {
        if theme::current() == theme::Theme::SteamClient {
            steam_client_ui::overview(self, ui);
            return;
        }
        if theme::current().telegram() {
            telegram_ui::overview(self, ui);
            return;
        }
        if theme::current() == theme::Theme::VkNight {
            vk_ui::overview(self, ui);
            return;
        }
        if theme::current() == theme::Theme::CurseForge {
            curseforge_ui::overview(self, ui);
            return;
        }
        if theme::current() == theme::Theme::SteamFrost {
            steam_ui::overview(self, ui);
            return;
        }
        if theme::current() == theme::Theme::Americas {
            launcher_ui::overview(self, ui);
            return;
        }
        self.header(
            ui,
            "Центр управления",
            "Очистка файлов и работа с накопителями в одном окне.",
        );
        if let Some(d) = self.drives.iter().find(|d| d.letter == 'C') {
            appearance::system_card(ui, d, self.prefs.game_effects, self.prefs.reduced_motion);
        } else {
            panel(ui, |ui| {
                muted(
                    ui,
                    if self.drive_loading {
                        "Получаем сведения о дисках…"
                    } else {
                        "Диск C: недоступен."
                    },
                );
            });
        }
        ui.add_space(18.0);
        ui.label(heading("Быстрые действия", 23.0));
        ui.add_space(4.0);
        let width = ((ui.available_width() - 20.0) / 3.0).max(100.0);
        let idle = self.work == Work::Idle;
        ui.horizontal(|ui| {
            if appearance::quick_tile(
                ui,
                width,
                "Очистка",
                "Поиск лишних файлов",
                1,
                c_accent(),
                idle,
            ) {
                self.tab = Tab::Cleanup;
                self.start_scan();
            }
            if appearance::quick_tile(
                ui,
                width,
                "Дефрагментация",
                "Анализ и оптимизация",
                2,
                c_blue(),
                true,
            ) {
                self.tab = Tab::Disks;
            }
            if appearance::quick_tile(
                ui,
                width,
                "Драйверы",
                "Поиск обновлений",
                3,
                c_violet(),
                true,
            ) {
                self.tab = Tab::Drivers;
            }
        });
        ui.add_space(14.0);
        ui.horizontal(|ui| {
            ui.label(heading("Накопители", 23.0));
            if secondary(ui, "Анализ места", true) {
                self.tab = Tab::Space;
            }
        });
        ui.add_space(5.0);
        let drives = self.drives.clone();
        for d in drives {
            panel(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(format!("{}:", d.letter))
                            .size(20.0)
                            .strong()
                            .color(c_accent()),
                    );
                    ui.label(
                        RichText::new(if d.label.is_empty() {
                            "Локальный диск"
                        } else {
                            &d.label
                        })
                        .size(16.0)
                        .color(c_text()),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui
                            .add(
                                egui::Button::new(
                                    RichText::new("Подробнее").size(15.0).color(c_text()),
                                )
                                .fill(c_nav())
                                .stroke(Stroke::new(1.0_f32, c_border()))
                                .corner_radius(8),
                            )
                            .clicked()
                        {
                            self.selected_drive = Some(d.letter);
                            self.tab = Tab::Disks;
                        }
                    });
                });
                bar(
                    ui,
                    if d.total > 0 {
                        1.0 - d.free as f32 / d.total as f32
                    } else {
                        0.0
                    },
                    c_blue(),
                );
                muted(
                    ui,
                    &format!(
                        "Свободно {} из {}  ·  {}  ·  {}",
                        size(d.free),
                        size(d.total),
                        d.fs,
                        d.media.label()
                    ),
                );
            });
        }
    }
    fn cleanup(&mut self, ui: &mut egui::Ui) {
        self.header(
            ui,
            "Очистка",
            "Найдите ненужные файлы и проверьте список перед удалением.",
        );
        let idle = self.work == Work::Idle;
        panel(ui, |ui| {
            ui.label(heading("Категории", 23.0));
            muted(ui, "Выберите, где искать файлы.");
            let previous_options = self.options;
            let previous_target = self.other_target;
            ui.add_enabled_ui(idle, |ui| {
                toggle_row(
                    ui,
                    &mut self.options.temp,
                    "Временные файлы",
                    "Файлы пользователя старше 7 дней",
                );
                toggle_row(
                    ui,
                    &mut self.options.nvidia,
                    "Шейдерный кэш NVIDIA",
                    "Файлы .nvph на диске C:",
                );
                toggle_row(
                    ui,
                    &mut self.options.emulator,
                    "Кэш эмуляторов коробочки эсс и икс",
                    "%APPDATA%\\app.skuza.vodka\\cache · проверьте содержимое",
                );
                toggle_row(
                    ui,
                    &mut self.options.adobe,
                    "Кэш Adobe",
                    "Premiere Pro, After Effects и Camera Raw · закройте программы Adobe",
                );
                toggle_row(
                    ui,
                    &mut self.options.other,
                    "Другие диски",
                    ".tmp, .temp, .log, .dmp старше 30 дней",
                );
                if self.options.other {
                    egui::ComboBox::from_id_salt("other-drive")
                        .selected_text(
                            self.other_target
                                .map(|c| format!("{c}:"))
                                .unwrap_or_else(|| "Все другие диски".into()),
                        )
                        .show_ui(ui, |ui| {
                            ui.selectable_value(&mut self.other_target, None, "Все другие диски");
                            for d in self.drives.iter().filter(|d| d.letter != 'C') {
                                ui.selectable_value(
                                    &mut self.other_target,
                                    Some(d.letter),
                                    format!("{}:", d.letter),
                                );
                            }
                        });
                }
            });
            if (self.options != previous_options || self.other_target != previous_target)
                && !self.items.is_empty()
            {
                self.items.clear();
                self.selected.clear();
                self.scan_note = "Параметры изменились. Повторите проверку.".into();
            }
            ui.horizontal(|ui| {
                if primary(ui, "Проверить", idle) {
                    self.start_scan();
                }
                if self.work == Work::Scanning && secondary(ui, "Остановить", true) {
                    self.stop();
                }
            });
        });
        ui.add_space(12.0);
        panel(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(heading("Результаты", 23.0));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let bytes: u64 = self
                        .items
                        .iter()
                        .zip(&self.selected)
                        .filter(|(_, s)| **s)
                        .map(|(f, _)| f.size)
                        .sum();
                    ui.label(RichText::new(format!("Выбрано {}", size(bytes))).color(c_accent()));
                });
            });
            if self.scan_note.is_empty() {
                muted(ui, "Запустите проверку, чтобы увидеть файлы.");
            } else {
                muted(ui, &self.scan_note);
            }
            if !self.items.is_empty() {
                ui.horizontal(|ui| {
                    if secondary(ui, "Выбрать всё", idle) {
                        self.selected.fill(true);
                    }
                    if secondary(ui, "Снять выбор", idle) {
                        self.selected.fill(false);
                    }
                    if primary(
                        ui,
                        "Удалить выбранное",
                        idle && self.selected.iter().any(|s| *s),
                    ) {
                        self.confirm_delete = true;
                    }
                });
                egui::ScrollArea::vertical()
                    .max_height(285.0)
                    .auto_shrink([false, false])
                    .show_rows(ui, 36.0, self.items.len(), |ui, range| {
                        for i in range {
                            let f = &self.items[i];
                            ui.push_id(i, |ui| {
                                ui.horizontal(|ui| {
                                    ui.add_enabled(
                                        idle,
                                        egui::Checkbox::without_text(&mut self.selected[i]),
                                    );
                                    ui.label(
                                        RichText::new(size(f.size)).size(13.0).color(c_accent()),
                                    );
                                    ui.add(
                                        egui::Label::new(
                                            RichText::new(f.path.display().to_string())
                                                .size(14.0)
                                                .color(c_text()),
                                        )
                                        .truncate(),
                                    )
                                    .on_hover_text(format!(
                                        "{}\n{}",
                                        f.kind.label(),
                                        f.path.display()
                                    ));
                                });
                            });
                        }
                    });
            }
        });
        ui.add_space(12.0);
        self.old_windows_card(ui);
    }
    fn disks(&mut self, ui: &mut egui::Ui) {
        self.header(
            ui,
            "Дефрагментация",
            "Анализ фрагментации и выборочная оптимизация HDD.",
        );
        panel(ui, |ui| {
            ui.label(heading("Выберите накопитель", 23.0));
            ui.horizontal_wrapped(|ui| {
                for d in &self.drives {
                    let active = self.selected_drive == Some(d.letter);
                    let b = egui::Button::new(
                        RichText::new(format!("{}:", d.letter))
                            .size(16.0)
                            .color(if active { c_dark() } else { c_text() }),
                    )
                    .fill(if active { c_accent() } else { c_bg() })
                    .corner_radius(9);
                    if ui.add_enabled(self.work == Work::Idle, b).clicked() {
                        self.selected_drive = Some(d.letter);
                        self.stats = None;
                        self.progress.clear();
                    }
                }
                if secondary(
                    ui,
                    "Обновить",
                    self.work == Work::Idle && !self.drive_loading,
                ) {
                    self.refresh_drives();
                }
            });
            if let Some(d) = self
                .drives
                .iter()
                .find(|d| Some(d.letter) == self.selected_drive)
                .cloned()
            {
                muted(
                    ui,
                    &format!(
                        "{}  ·  {}  ·  свободно {} из {}",
                        d.fs,
                        d.media.label(),
                        size(d.free),
                        size(d.total)
                    ),
                );
                bar(
                    ui,
                    if d.total > 0 {
                        1.0 - d.free as f32 / d.total as f32
                    } else {
                        0.0
                    },
                    c_blue(),
                );
                let idle = self.work == Work::Idle;
                ui.horizontal(|ui| {
                    if primary(ui, "Анализ", idle && d.fs.eq_ignore_ascii_case("NTFS")) {
                        self.start_disk(false, false);
                    }
                    if secondary(ui, "Оптимизировать", idle && d.can_optimize()) {
                        self.optimize_all = false;
                        self.confirm_optimize = true;
                    }
                    if matches!(self.work, Work::Analyzing | Work::Optimizing)
                        && secondary(ui, "Остановить", true)
                    {
                        self.stop();
                    }
                });
                if !d.can_optimize() {
                    muted(ui,"Перемещение кластеров доступно только для NTFS с подтверждённой задержкой поиска.");
                }
            }
            if secondary(
                ui,
                "Оптимизировать все подходящие HDD",
                self.work == Work::Idle && self.drives.iter().any(|d| d.can_optimize()),
            ) {
                self.optimize_all = true;
                self.confirm_optimize = true;
            }
        });
        ui.add_space(12.0);
        panel(ui, |ui| {
            ui.label(heading("Ход операции", 23.0));
            muted(
                ui,
                if self.progress.is_empty() {
                    "Выберите действие для выбранного диска."
                } else {
                    &self.progress
                },
            );
            if matches!(self.work, Work::Analyzing | Work::Optimizing) {
                ui.add(egui::Spinner::new().size(22.0).color(c_accent()));
            }
            if let Some((letter, s)) = &self.stats {
                ui.label(
                    RichText::new(format!(
                        "Диск {letter}:   Всего проверено {}   ·   Фрагментировано файлов: {}",
                        s.inspected, s.fragmented
                    ))
                    .color(c_text()),
                );
                muted(
                    ui,
                    &format!(
                        "Перемещено {}  ·  частично {}  ·  пропущено {}",
                        s.moved, s.partial, s.skipped
                    ),
                );
            }
        });
        ui.add_space(12.0);
        panel(ui, |ui| {
            ui.label(heading("Ограничения оптимизации", 20.0));
            muted(ui,"Обрабатываются обычные файлы 1–256 МБ. Системные, открытые для записи, сжатые, разреженные и защищённые файлы пропускаются. Для перемещения нужны права администратора.");
            muted(
                ui,
                "SSD и неизвестные носители не перемещаются. TRIM в этой версии не выполняется.",
            );
        });
    }
    fn activity(&mut self, ui: &mut egui::Ui) {
        self.header(ui, "Журнал", "Результаты операций текущего сеанса.");
        panel(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(heading("События", 23.0));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if secondary(ui, "Очистить журнал", true) {
                        self.logs.clear();
                    }
                });
            });
            for (i, l) in self.logs.iter().rev().enumerate() {
                ui.separator();
                ui.horizontal_wrapped(|ui| {
                    if self.prefs.log_timestamps {
                        ui.label(RichText::new(&l.time).monospace().color(c_muted()));
                    }
                    ui.label(
                        RichText::new(format!("{:03}", self.logs.len() - i))
                            .monospace()
                            .color(c_muted()),
                    );
                    ui.label(RichText::new(&l.message).color(l.tone.color()));
                });
            }
        });
    }
    fn dialogs(&mut self, ctx: &egui::Context) {
        if self.confirm_delete {
            let n = self.selected.iter().filter(|s| **s).count();
            let bytes: u64 = self
                .items
                .iter()
                .zip(&self.selected)
                .filter(|(_, s)| **s)
                .map(|(f, _)| f.size)
                .sum();
            egui::Modal::new(egui::Id::new("confirm-delete")).show(ctx, |ui| {
                ui.set_min_width(360.0);
                ui.label(
                    RichText::new("Подтверждение удаления")
                        .size(14.0)
                        .color(c_accent()),
                );
                ui.label(
                    RichText::new(format!("Удалить {n} файлов ({})?", size(bytes)))
                        .size(19.0)
                        .strong(),
                );
                ui.label(
                    RichText::new("Файлы будут удалены без корзины. Проверьте пути в списке.")
                        .color(c_warn()),
                );
                ui.horizontal(|ui| {
                    if primary(ui, "Удалить", true) {
                        self.confirm_delete = false;
                        self.start_delete();
                    }
                    if secondary(ui, "Отмена", true) {
                        self.confirm_delete = false;
                    }
                });
            });
        }
        if self.confirm_optimize {
            egui::Modal::new(egui::Id::new("confirm-optimize")).show(ctx, |ui| {
                ui.set_min_width(380.0);
                ui.label(
                    RichText::new("Перемещение кластеров NTFS")
                        .size(19.0)
                        .strong(),
                );
                ui.label(if self.optimize_all {
                    "Цель — все подходящие HDD.".to_owned()
                } else {
                    format!("Цель — диск {}:.", self.selected_drive.unwrap_or('?'))
                });
                ui.label("Рекомендуется резервная копия. Операция может занять много времени.");
                if !self.admin {
                    ui.label(
                        RichText::new("Откроется новое окно с запросом прав администратора.")
                            .color(c_warn()),
                    );
                }
                ui.horizontal(|ui| {
                    if primary(
                        ui,
                        if self.admin {
                            "Начать"
                        } else {
                            "Запустить от администратора"
                        },
                        true,
                    ) {
                        self.confirm_optimize = false;
                        self.start_disk(true, self.optimize_all);
                    }
                    if secondary(ui, "Отмена", true) {
                        self.confirm_optimize = false;
                    }
                });
            });
        }
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        self.app_tools.poll(ctx);
        let was_working = self.work != Work::Idle;
        self.events(ctx);
        if was_working && self.work == Work::Idle && self.prefs.open_log_after_work {
            self.tab = Tab::Activity;
        }
        if ctx.input_mut(|i| i.consume_key(egui::Modifiers::CTRL, egui::Key::Comma)) {
            self.tab = Tab::Settings;
        }
        if chrome::titlebar(
            ctx,
            self.brand.id(),
            self.work != Work::Idle || self.app_tools.busy(),
        ) {
            self.tab = Tab::Settings;
            self.settings_section = settings_ui::Section::About;
        }
        if theme::current() == theme::Theme::SteamClient {
            steam_client_ui::navigation(self, ctx);
        } else if theme::current().telegram() {
            telegram_ui::navigation(self, ctx);
        } else if theme::current() == theme::Theme::VkNight {
            vk_ui::navigation(self, ctx);
        } else if theme::current() == theme::Theme::CurseForge {
            curseforge_ui::navigation(self, ctx);
        } else if theme::current() == theme::Theme::SteamFrost {
            steam_ui::navigation(self, ctx);
        } else if theme::current().angular() && ctx.screen_rect().width() >= 960.0 {
            self.top_navigation(ctx);
        } else {
            self.sidebar(ctx);
        }
        let telegram = theme::current().telegram();
        egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .fill(c_bg())
                    .inner_margin(if telegram { 18 } else { 26 }),
            )
            .show(ctx, |ui| {
                if telegram {
                    telegram_ui::wallpaper(ui.painter(), ui.max_rect());
                }
                scrollbar::show(ui, self.tab, |ui| match self.tab {
                    Tab::Overview => self.overview(ui),
                    Tab::Cleanup => self.cleanup(ui),
                    Tab::Disks => self.disks(ui),
                    Tab::Drivers => self.driver_page(ui),
                    Tab::Activity => self.activity(ui),
                    Tab::Space => self.space_page(ui),
                    Tab::Settings => self.settings_page(ui, ctx),
                    Tab::Applications => self.app_tools.page(ui, ctx),
                });
            });
        self.dialogs(ctx);
        self.driver_dialog(ctx);
        self.bulk_driver_dialog(ctx);
        self.backup_dialog(ctx);
        self.vendor_install_dialog(ctx);
        self.old_windows_dialog(ctx);
        self.settings_dialog(ctx);
        if telegram && self.telegram_menu {
            telegram_ui::menu(self, ctx);
        }
        chrome::resize_edges(ctx);
        let can_restart = self.work == Work::Idle
            && !self.app_tools.busy()
            && !self.telegram_menu
            && !self.app_tools.has_confirmation()
            && !self.confirm_reset_settings
            && !self.confirm_delete
            && !self.confirm_optimize
            && !self.confirm_drivers
            && !self.confirm_backup
            && !self.confirm_bulk
            && !self.confirm_old
            && self.confirm_vendor_install.is_none();
        self.updater.poll(
            ctx,
            self.prefs.auto_updates && std::env::args().nth(1).is_none(),
            can_restart,
        );
        if self.work != Work::Idle || self.app_tools.busy() {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            if ctx.input(|i| i.viewport().close_requested()) {
                self.log("Дождитесь завершения операции или остановите её.", c_warn());
            }
        }
    }
}

fn main() -> eframe::Result<()> {
    crash_report::install();
    if startup::handle_mode() {
        return Ok(());
    }
    if app_tools::handle_admin_mode() {
        return Ok(());
    }
    if updater::handle_update_mode() {
        return Ok(());
    }
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("DiskCare")
            .with_decorations(false)
            .with_icon(egui::IconData {
                rgba: include_bytes!(concat!(env!("OUT_DIR"), "/studio-icon.rgba")).to_vec(),
                width: 128,
                height: 128,
            })
            .with_inner_size([1120.0, 780.0])
            .with_min_inner_size([860.0, 620.0]),
        ..Default::default()
    };
    let result = eframe::run_native(
        "DiskCare",
        options,
        Box::new(|cc| Ok(Box::new(App::new(cc)))),
    );
    if let Err(e) = &result {
        crash_report::report(&e.to_string(), true);
    }
    result
}

#[cfg(test)]
mod navigation_tests {
    use super::*;
    #[test]
    fn artwork_buttons_do_not_move_the_page_cursor() {
        let context = egui::Context::default();
        let _ = context.run(Default::default(), |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                let (banner, _) = ui.allocate_exact_size(egui::vec2(300.0, 200.0), Sense::hover());
                let button = Rect::from_min_size(
                    banner.min + egui::vec2(10.0, 100.0),
                    egui::vec2(100.0, 30.0),
                );
                let _ = placed_button(ui, button, "test", egui::Button::new("Открыть"));
                let (next, _) = ui.allocate_exact_size(egui::vec2(100.0, 20.0), Sense::hover());
                assert!(next.top() >= banner.bottom());
            });
        });
    }
    #[test]
    fn every_navigation_item_has_a_color() {
        for i in 0..NAV_ITEMS.len() {
            assert_ne!(nav_color(i).a(), 0);
        }
        assert_ne!(nav_color(usize::MAX).a(), 0);
    }
    #[test]
    fn action_icons_match_their_actions() {
        for (label, expected) in [
            ("Очистить", 1),
            ("Удалить", 6),
            ("Остановить", 21),
            ("Выбрать всё", 9),
            ("Снять выбор", 17),
            ("Скачать выбранные", 7),
        ] {
            assert_eq!(button_icon(label), Some(expected));
            assert!(fa_icons::glyph(expected).is_some());
        }
    }
}
