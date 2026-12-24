use super::*;

impl App {
    pub(super) fn driver_page(&mut self, ui: &mut egui::Ui) {
        self.header(
            ui,
            "Драйверы",
            "Поиск совместимых обновлений для устройств компьютера.",
        );
        let idle = self.work == Work::Idle;
        panel(ui, |ui| {
            ui.label(heading("Поиск и установка", 23.0));
            muted(ui, "Найдите совместимые драйверы через Windows Update. Скачивание и установка выбранных пакетов выполняются в DiskCare.");
            ui.horizontal_wrapped(|ui| {
                if primary(ui, "Найти все драйверы", idle) {
                    self.start_vendor_search(true);
                }
                if secondary(ui, "Только Windows Update", idle) {
                    self.scan_drivers();
                }
                if !self.admin && secondary(ui, "Запустить от администратора", idle)
                {
                    self.elevate_drivers();
                }
            });
            let (updates, vendors) = self.bulk_counts();
            if primary(
                ui,
                "Скачать все найденные обновления",
                idle && updates + vendors > 0,
            ) {
                self.bulk_terms = false;
                self.confirm_bulk = true;
            }
            muted(
                ui,
                &format!(
                    "К загрузке · {} из Windows Update, {} из NVIDIA",
                    updates, vendors
                ),
            );
            if matches!(
                self.work,
                Work::DriverScan | Work::DriverDownload | Work::DriverInstall
            ) {
                ui.add(egui::Spinner::new().size(22.0).color(c_accent()));
            }
            if !self.driver_status.is_empty() {
                muted(ui, &self.driver_status);
            }
        });
        ui.add_space(12.0);
        let mut item_action = None;
        panel(ui, |ui| {
            ui.label(heading("Доступные драйверы", 23.0));
            if self.driver_items.is_empty() {
                muted(
                    ui,
                    if self
                        .driver_status
                        .starts_with("Найдено обновлений драйверов · 0")
                    {
                        "Windows Update не предложил новых драйверов для этого компьютера."
                    } else {
                        "Запустите поиск. Здесь появятся пакеты, предложенные Windows Update."
                    },
                );
                return;
            }
            ui.horizontal_wrapped(|ui| {
                if secondary(ui, "Выбрать доступные", idle) {
                    for (selected, item) in self.driver_selected.iter_mut().zip(&self.driver_items)
                    {
                        *selected = item.blocked.is_none();
                    }
                }
                if secondary(ui, "Снять выбор", idle) {
                    self.driver_selected.fill(false);
                }
                let any = self.driver_selected.iter().any(|x| *x);
                let needs_download = self
                    .driver_selected
                    .iter()
                    .zip(&self.driver_items)
                    .any(|(s, d)| *s && !d.downloaded && d.blocked.is_none());
                if secondary(ui, "Скачать выбранные", idle && needs_download) {
                    self.download_only = true;
                    self.accept_driver_terms = false;
                    self.confirm_drivers = true;
                }
                if primary(ui, "Установить выбранные", idle && any) {
                    if self.admin {
                        self.download_only = false;
                        self.accept_driver_terms = false;
                        self.confirm_drivers = true;
                    } else {
                        self.elevate_drivers();
                    }
                }
            });
            if !self.admin {
                ui.label(
                    RichText::new("Для установки нужны права администратора.")
                        .size(15.0)
                        .color(c_warn()),
                );
            }
            for (i, item) in self.driver_items.iter().enumerate() {
                ui.push_id(i, |ui| {
                    ui.add_space(10.0);
                    ui.separator();
                    ui.add_space(8.0);
                    ui.add_enabled_ui(idle && item.blocked.is_none(), |ui| {
                        ui.checkbox(
                            &mut self.driver_selected[i],
                            RichText::new(&item.title).size(17.0).color(c_text()),
                        );
                    });
                    if !item.provider.is_empty() || !item.model.is_empty() {
                        muted(ui, &format!("{}  ·  {}", item.provider, item.model));
                    }
                    if let Some(reason) = &item.blocked {
                        ui.label(RichText::new(reason).size(15.0).color(c_warn()));
                    }
                    if item.downloaded {
                        ui.label(
                            RichText::new("Скачан · готов к установке")
                                .size(15.0)
                                .color(c_accent()),
                        );
                    }
                    ui.horizontal_wrapped(|ui| {
                        if !item.downloaded
                            && secondary(ui, "Скачать", idle && item.blocked.is_none())
                        {
                            item_action = Some((i, true));
                        }
                        let label = if item.downloaded {
                            "Установить"
                        } else {
                            "Скачать и установить"
                        };
                        if primary(ui, label, idle && item.blocked.is_none()) {
                            item_action = Some((i, false));
                        }
                    });
                });
            }
        });
        if let Some((index, download_only)) = item_action {
            if !download_only && !self.admin {
                self.elevate_drivers();
            } else {
                self.driver_selected.fill(false);
                self.driver_selected[index] = true;
                self.download_only = download_only;
                self.accept_driver_terms = false;
                self.confirm_drivers = true;
            }
        }
        self.backup_panel(ui);
        self.vendor_panel(ui);
        ui.add_space(12.0);
        panel(ui, |ui| {
            ui.label(heading("Перед установкой", 20.0));
            muted(ui, "Выберите нужные пакеты. Некоторые драйверы требуют перезагрузки. Программа не перезагружает компьютер автоматически.");
        });
    }

    pub(super) fn driver_dialog(&mut self, ctx: &egui::Context) {
        if !self.confirm_drivers {
            return;
        }
        let selected: Vec<_> = self
            .driver_items
            .iter()
            .zip(&self.driver_selected)
            .filter(|(d, s)| **s && d.blocked.is_none())
            .map(|(d, _)| d.clone())
            .collect();
        let needs_terms = selected.iter().any(|d| d.license.is_some());
        egui::Modal::new(egui::Id::new("confirm-driver-install")).show(ctx, |ui| {
            ui.set_min_width(400.0);
            ui.set_max_width(580.0);
            ui.label(heading(
                if self.download_only {
                    "Загрузка драйверов"
                } else {
                    "Установка драйверов"
                },
                23.0,
            ));
            ui.label(format!("Выбрано пакетов · {}", selected.len()));
            muted(
                ui,
                if self.download_only {
                    "Пакеты будут скачаны в кэш Windows Update. Установка не запускается."
                } else {
                    "Выбранные пакеты будут установлены. Недостающие файлы будут скачаны."
                },
            );
            egui::ScrollArea::vertical()
                .max_height(260.0)
                .show(ui, |ui| {
                    for (i, d) in selected.iter().enumerate() {
                        ui.push_id(i, |ui| {
                            if let Some(license) = &d.license {
                                ui.collapsing(
                                    format!("{} · условия лицензии", d.title),
                                    |ui| {
                                        ui.label(RichText::new(license).size(15.0).color(c_text()));
                                    },
                                );
                            } else {
                                ui.label(RichText::new(&d.title).color(c_text()));
                            }
                        });
                    }
                });
            if needs_terms {
                ui.checkbox(
                    &mut self.accept_driver_terms,
                    RichText::new("Я принимаю условия лицензий выбранных пакетов")
                        .size(16.0)
                        .color(c_text()),
                );
            }
            ui.horizontal(|ui| {
                if primary(
                    ui,
                    if self.download_only {
                        "Скачать"
                    } else {
                        "Установить"
                    },
                    !selected.is_empty() && (!needs_terms || self.accept_driver_terms),
                ) {
                    self.confirm_drivers = false;
                    self.run_drivers();
                }
                if secondary(ui, "Отмена", true) {
                    self.confirm_drivers = false;
                    self.accept_driver_terms = false;
                }
            });
        });
    }
}
