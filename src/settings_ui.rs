use super::*;
use settings::{Preferences, StartPage};

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub(super) enum Section {
    #[default]
    Appearance,
    General,
    About,
}

impl App {
    fn save_preferences(&mut self, ctx: &egui::Context, previous: &Preferences) {
        if self.prefs == *previous {
            return;
        }
        if self.prefs.compact != previous.compact
            || self.prefs.reduced_motion != previous.reduced_motion
        {
            style(ctx, &self.prefs);
        }
        if self.prefs.zoom != previous.zoom {
            ctx.set_zoom_factor(self.prefs.zoom as f32 / 100.0);
        }
        if let Err(e) = settings::save(&self.prefs) {
            self.log(format!("Не удалось сохранить настройки · {e}"), c_red());
        }
        ctx.request_repaint();
    }

    pub(super) fn settings_page(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        self.header(
            ui,
            "Настройки",
            "Персонализируйте DiskCare и настройте поведение приложения.",
        );
        ui.horizontal_wrapped(|ui| {
            for (section, name) in [
                (Section::Appearance, "Оформление"),
                (Section::General, "Общие"),
                (Section::About, "О программе"),
            ] {
                let selected = self.settings_section == section;
                let clicked = if selected {
                    primary(ui, name, true)
                } else {
                    secondary(ui, name, true)
                };
                if clicked {
                    self.settings_section = section;
                }
            }
        });
        ui.add_space(12.0);
        let previous = self.prefs.clone();
        match self.settings_section {
            Section::Appearance => {
                panel(ui, |ui| {
                    ui.label(heading("Интерфейс", 23.0));
                    muted(ui, "Размер и плотность элементов приложения.");
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("Масштаб").color(c_text()));
                        egui::ComboBox::from_id_salt("settings-zoom")
                            .selected_text(format!("{}%", self.prefs.zoom))
                            .show_ui(ui, |ui| {
                                for zoom in Preferences::ZOOMS {
                                    ui.selectable_value(
                                        &mut self.prefs.zoom,
                                        zoom,
                                        format!("{zoom}%"),
                                    );
                                }
                            });
                    });
                    toggle_row(
                        ui,
                        &mut self.prefs.compact,
                        "Компактный интерфейс",
                        "Уменьшает отступы и высоту пунктов меню",
                    );
                    toggle_row(
                        ui,
                        &mut self.prefs.reduced_motion,
                        "Уменьшить анимацию",
                        "Отключает плавные переходы и прокрутку",
                    );
                    toggle_row(
                        ui,
                        &mut self.prefs.game_effects,
                        "Игровые эффекты",
                        "Тематические панели и шкалы в игровых темах. Уменьшение анимации останавливает движение.",
                    );
                });
                ui.add_space(14.0);
                self.theme_picker(ui, ctx);
            }
            Section::General => {
                panel(ui, |ui| {
                    ui.label(heading("Обновления", 23.0));
                    toggle_row(
                        ui,
                        &mut self.prefs.auto_updates,
                        "Автоматические обновления",
                        "Проверяет GitHub при запуске и каждые 15 минут, скачивает обновления и перезапускает DiskCare после завершения текущих операций.",
                    );
                });
                ui.add_space(12.0);
                panel(ui, |ui| {
                    ui.label(heading("Запуск", 23.0));
                    muted(
                        ui,
                        "Выберите раздел, который открывается при обычном запуске.",
                    );
                    egui::ComboBox::from_id_salt("settings-start-page")
                        .selected_text(self.prefs.startup.name())
                        .show_ui(ui, |ui| {
                            for page in StartPage::ALL {
                                ui.selectable_value(&mut self.prefs.startup, page, page.name());
                            }
                        });
                });
                ui.add_space(12.0);
                panel(ui, |ui| {
                    ui.label(heading("Журнал и операции", 23.0));
                    toggle_row(
                        ui,
                        &mut self.prefs.log_timestamps,
                        "Время в журнале",
                        "Показывать часы, минуты и секунды рядом с событиями",
                    );
                    toggle_row(
                        ui,
                        &mut self.prefs.open_log_after_work,
                        "Открывать журнал после операции",
                        "Перейти в журнал после завершения фоновой операции",
                    );
                });
                ui.add_space(12.0);
                panel(ui, |ui| {
                    ui.label(heading("Сброс", 23.0));
                    muted(ui, "Вернуть стандартные параметры и тему DiskCare.");
                    if secondary(ui, "Сбросить настройки", true) {
                        self.confirm_reset_settings = true;
                    }
                });
            }
            Section::About => {
                self.updater
                    .ui(ui, ctx, self.work == Work::Idle && !self.app_tools.busy());
                ui.add_space(12.0);
                panel(ui, |ui| {
                    ui.label(heading("DiskCare", 26.0));
                    muted(
                        ui,
                        concat!("Версия ", env!("CARGO_PKG_VERSION"), " · Windows x64"),
                    );
                    muted(ui, "Локальное приложение для обслуживания накопителей.");
                    ui.hyperlink_to(
                        "История версий DiskCare",
                        "https://github.com/Mextrim/DiskCare/blob/main/docs/VERSION_HISTORY.md",
                    );
                    ui.separator();
                    ui.label(RichText::new("Горячие клавиши").strong().color(c_text()));
                    muted(ui, "Ctrl + , — открыть настройки");
                    ui.separator();
                    ui.hyperlink_to(
                        "Font Awesome Free · лицензии и авторство",
                        "https://fontawesome.com/license/free",
                    );
                    if secondary(ui, "Скопировать сведения", true) {
                        ctx.copy_text(format!(
                            "DiskCare {}\nOS: {}\nTheme: {}\nZoom: {}%",
                            env!("CARGO_PKG_VERSION"),
                            std::env::consts::OS,
                            theme::current().name(),
                            self.prefs.zoom
                        ));
                        self.log("Сведения о программе скопированы.", c_accent());
                    }
                });
            }
        }
        self.save_preferences(ctx, &previous);
    }

    pub(super) fn settings_dialog(&mut self, ctx: &egui::Context) {
        if !self.confirm_reset_settings {
            return;
        }
        egui::Modal::new(egui::Id::new("reset-settings")).show(ctx, |ui| {
            ui.set_min_width(340.0);
            ui.label(heading("Сбросить настройки?", 22.0));
            muted(
                ui,
                "Тема, избранное и параметры интерфейса вернутся к значениям по умолчанию.",
            );
            ui.horizontal(|ui| {
                if primary(ui, "Сбросить", true) {
                    let previous = self.prefs.clone();
                    self.prefs = Preferences::default();
                    theme::set(theme::Theme::Studio);
                    style(ctx, &self.prefs);
                    ctx.set_zoom_factor(1.0);
                    self.theme_save_error = theme::save(theme::Theme::Studio).err();
                    if let Some(e) = self.theme_save_error.clone() {
                        self.log(format!("Не удалось сохранить тему · {e}"), c_red());
                    }
                    self.save_preferences(ctx, &previous);
                    if self.prefs == previous {
                        if let Err(e) = settings::save(&self.prefs) {
                            self.log(format!("Не удалось сохранить настройки · {e}"), c_red());
                        }
                    }
                    self.confirm_reset_settings = false;
                }
                if secondary(ui, "Отмена", true) {
                    self.confirm_reset_settings = false;
                }
            });
        });
    }
}
