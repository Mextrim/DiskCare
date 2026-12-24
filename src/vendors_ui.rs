use super::*;

impl App {
    fn download_vendor(&mut self, index: usize, package: vendor_packages::Package) {
        if self.work != Work::Idle {
            return;
        }
        self.work = Work::VendorDownload;
        self.cancel = Arc::new(AtomicBool::new(false));
        let cancel = self.cancel.clone();
        self.vendor_note = "Подготовка загрузки NVIDIA…".into();
        let tx = self.tx.clone();
        thread::spawn(move || {
            let mut last = std::time::Instant::now();
            let result = vendor_packages::download(&package, &cancel, |bytes, total| {
                if last.elapsed() >= Duration::from_millis(300) {
                    let _ = tx.send(Event::VendorProgress(bytes, total));
                    last = std::time::Instant::now();
                }
            })
            .map(|path| (index, path));
            let _ = tx.send(Event::VendorDownloaded(result));
        });
    }

    pub(super) fn launch_vendor(&mut self, path: std::path::PathBuf) {
        if self.work != Work::Idle {
            return;
        }
        self.work = Work::VendorLaunch;
        self.vendor_note = "Проверка подписи установщика…".into();
        let tx = self.tx.clone();
        thread::spawn(move || {
            let _ = tx.send(Event::VendorLaunched(vendor_packages::launch(&path)));
        });
    }

    pub(super) fn start_vendor_search(&mut self, include_windows: bool) {
        if self.work != Work::Idle {
            return;
        }
        self.work = Work::VendorScan;
        self.vendor_then_update = include_windows;
        self.vendor_scan = None;
        self.vendor_note = "Определяем устройства и проверяем каталоги производителей…".into();
        let tx = self.tx.clone();
        thread::spawn(move || {
            let _ = tx.send(Event::Vendors(vendors::scan()));
        });
    }

    pub(super) fn vendor_panel(&mut self, ui: &mut egui::Ui) {
        let idle = self.work == Work::Idle;
        panel(ui, |ui| {
            ui.label(heading("Производители оборудования", 23.0));
            muted(ui, "NVIDIA и Realtek проверяются в каталогах производителей. Для остальных устройств доступны страницы подбора.");
            ui.horizontal_wrapped(|ui| {
                if primary(ui, "Найти все драйверы", idle) {
                    self.start_vendor_search(true);
                }
                if secondary(ui, "Только производители", idle) {
                    self.start_vendor_search(false);
                }
                if self.work == Work::VendorScan {
                    ui.add(egui::Spinner::new().size(20.0).color(c_accent()));
                }
                if self.work == Work::VendorDownload && secondary(ui, "Отменить загрузку", true)
                {
                    self.cancel.store(true, Ordering::Relaxed);
                }
            });
            if !self.vendor_note.is_empty() {
                muted(ui, &self.vendor_note);
            }
            if let Some(scan) = &self.vendor_scan {
                if !scan.board.is_empty() {
                    muted(ui, &format!("Материнская плата · {}", scan.board));
                    if scan.board.contains("MPG X570 GAMING PLUS")
                        && secondary(ui, "Драйверы платы MSI", idle)
                    {
                        if let Err(e) = vendors::open_page(vendors::MSI_BOARD) {
                            self.log(e, c_red());
                        }
                    }
                }
            }
        });
        if let Some(scan) = &self.vendor_scan {
            ui.add_space(12.0);
            let mut error = None;
            let mut download = None;
            let mut confirm = None;
            panel(ui, |ui| {
                ui.label(heading("Устройства и источники", 23.0));
                muted(ui, "Открытие страницы выполняется по вашему нажатию. Для каталога Microsoft в адрес передаётся аппаратный ID устройства.");
                for (i, offer) in scan.offers.iter().enumerate() {
                    ui.push_id(i, |ui| {
                        ui.add_space(10.0);
                        ui.separator();
                        ui.add_space(10.0);
                        ui.label(
                            RichText::new(&offer.device)
                                .size(18.0)
                                .color(c_text())
                                .strong(),
                        );
                        muted(
                            ui,
                            &format!(
                                "Установлено · {}",
                                if offer.installed.is_empty() {
                                    "нет данных"
                                } else {
                                    &offer.installed
                                }
                            ),
                        );
                        ui.add_space(4.0);
                        ui.label(RichText::new(&offer.status).size(15.0).color(c_accent()));
                        ui.add_space(6.0);
                        ui.horizontal_wrapped(|ui| {
                            if let Some(package) = &offer.package {
                                if primary(
                                    ui,
                                    if package.reinstall {
                                        "Переустановить NVIDIA"
                                    } else if self.vendor_files.contains_key(&i) {
                                        "Установить NVIDIA"
                                    } else {
                                        "Скачать и установить NVIDIA"
                                    },
                                    idle,
                                ) {
                                    confirm = Some(i);
                                }
                                if !self.vendor_files.contains_key(&i)
                                    && secondary(ui, "Только скачать", idle)
                                {
                                    download = Some((i, package.clone()));
                                }
                            }
                            if secondary(ui, &format!("Открыть · {}", offer.source), idle) {
                                if let Err(e) = vendors::open_page(&offer.url) {
                                    error = Some(e);
                                }
                            }
                        });
                    });
                }
            });
            if let Some(e) = error {
                self.log(e, c_red());
            }
            if let Some((index, package)) = download {
                self.download_vendor(index, package);
            }
            if let Some(index) = confirm {
                self.confirm_vendor_install = Some(index);
            }
        }
        ui.add_space(12.0);
    }

    pub(super) fn vendor_install_dialog(&mut self, ctx: &egui::Context) {
        let Some(index) = self.confirm_vendor_install else {
            return;
        };
        let Some(package) = self
            .vendor_scan
            .as_ref()
            .and_then(|s| s.offers.get(index))
            .and_then(|o| o.package.clone())
        else {
            self.confirm_vendor_install = None;
            return;
        };
        let saved = self.vendor_files.get(&index).cloned();
        egui::Modal::new(egui::Id::new("vendor-install-confirm")).show(ctx, |ui| {
            ui.set_min_width(400.0);
            ui.set_max_width(540.0);
            ui.label(heading("Установка NVIDIA", 23.0));
            muted(ui, &format!("Версия {}", package.version));
            if package.reinstall {
                ui.label(RichText::new("Эта версия уже установлена. Вы запускаете переустановку.").color(c_warn()));
            }
            muted(ui, "DiskCare проверит подпись и откроет официальный установщик NVIDIA. Завершите установку в его окне.");
            ui.horizontal_wrapped(|ui| {
                if primary(ui, if saved.is_some() { "Открыть установщик" } else { "Скачать и открыть установщик" }, self.work == Work::Idle) {
                    self.confirm_vendor_install = None;
                    if let Some(path) = saved.clone() {
                        self.launch_vendor(path);
                    } else {
                        self.vendor_install_after_download = true;
                        self.download_vendor(index, package.clone());
                    }
                }
                if secondary(ui, "Отмена", true) {
                    self.confirm_vendor_install = None;
                }
            });
        });
    }
}
