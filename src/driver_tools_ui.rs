use super::*;

impl App {
    pub(super) fn bulk_counts(&self) -> (usize, usize) {
        let windows = self
            .driver_items
            .iter()
            .filter(|d| d.blocked.is_none() && !d.downloaded)
            .count();
        let vendor = self.vendor_scan.as_ref().map_or(0, |s| {
            s.offers
                .iter()
                .enumerate()
                .filter(|(i, o)| {
                    o.package.as_ref().is_some_and(|p| !p.reinstall)
                        && !self.vendor_files.contains_key(i)
                })
                .count()
        });
        (windows, vendor)
    }

    pub(super) fn start_vendor_batch(&mut self) {
        let queue = std::mem::take(&mut self.bulk_vendor_queue);
        if queue.is_empty() {
            return;
        }
        self.work = Work::VendorDownload;
        self.cancel = Arc::new(AtomicBool::new(false));
        let cancel = self.cancel.clone();
        let tx = self.tx.clone();
        self.vendor_note = "Загружаем найденные пакеты NVIDIA…".into();
        thread::spawn(move || {
            let mut failed = 0;
            for (index, package) in queue {
                if cancel.load(Ordering::Relaxed) {
                    break;
                }
                let mut last = std::time::Instant::now();
                let result = vendor_packages::download(&package, &cancel, |bytes, total| {
                    if last.elapsed() >= Duration::from_millis(300) {
                        let _ = tx.send(Event::VendorProgress(bytes, total));
                        last = std::time::Instant::now();
                    }
                });
                if result.is_err() {
                    failed += 1;
                }
                let _ = tx.send(Event::VendorBatchItem(index, result));
            }
            let _ = tx.send(Event::VendorBatchDone(
                cancel.load(Ordering::Relaxed),
                failed,
            ));
        });
    }

    pub(super) fn bulk_driver_dialog(&mut self, ctx: &egui::Context) {
        if !self.confirm_bulk {
            return;
        }
        let (windows, vendor) = self.bulk_counts();
        let needs_terms = self
            .driver_items
            .iter()
            .any(|d| d.blocked.is_none() && !d.downloaded && d.license.is_some());
        egui::Modal::new(egui::Id::new("bulk-driver-download")).show(ctx, |ui| {
            ui.set_min_width(400.0);
            ui.set_max_width(580.0);
            ui.label(heading("Массовая загрузка", 23.0));
            muted(ui, &format!("Windows Update · {windows}  ·  NVIDIA · {vendor}"));
            muted(ui, "Будут скачаны все найденные доступные обновления. Установка автоматически не запускается.");
            if needs_terms {
                egui::ScrollArea::vertical().max_height(240.0).show(ui, |ui| {
                    for d in self.driver_items.iter().filter(|d| d.blocked.is_none() && !d.downloaded) {
                        if let Some(license) = &d.license {
                            ui.collapsing(format!("{} · лицензия", d.title), |ui| {
                                ui.label(RichText::new(license).color(c_text()));
                            });
                        }
                    }
                });
                ui.checkbox(&mut self.bulk_terms, RichText::new("Принимаю условия лицензий выбранных пакетов").color(c_text()));
            }
            ui.horizontal_wrapped(|ui| {
                if primary(ui, "Скачать все", self.work == Work::Idle && windows + vendor > 0 && (!needs_terms || self.bulk_terms)) {
                    self.confirm_bulk = false;
                    self.bulk_vendor_queue = self.vendor_scan.as_ref().map_or_else(Vec::new, |s| {
                        s.offers.iter().enumerate().filter_map(|(i, o)| {
                            let p = o.package.as_ref()?;
                            (!p.reinstall && !self.vendor_files.contains_key(&i)).then(|| (i, p.clone()))
                        }).collect()
                    });
                    if windows > 0 {
                        self.driver_selected = self.driver_items.iter()
                            .map(|d| d.blocked.is_none() && !d.downloaded).collect();
                        self.download_only = true;
                        self.accept_driver_terms = self.bulk_terms;
                        self.run_drivers();
                    }
                    if self.work == Work::Idle { self.start_vendor_batch(); }
                    self.bulk_terms = false;
                }
                if secondary(ui, "Отмена", true) { self.confirm_bulk = false; }
            });
        });
    }

    pub(super) fn backup_panel(&mut self, ui: &mut egui::Ui) {
        ui.add_space(12.0);
        panel(ui, |ui| {
            ui.label(heading("Резервная копия драйверов", 23.0));
            muted(ui, "Сохраните установленные сторонние пакеты подключённых устройств из хранилища Windows. Системные драйверы и пакеты без доступного INF пропускаются.");
            ui.horizontal_wrapped(|ui| {
                if secondary(ui, "Сохранить драйверы устройств", self.work == Work::Idle)
                {
                    self.confirm_backup = true;
                }
                if self.work == Work::DriverBackup && secondary(ui, "Остановить экспорт", true)
                {
                    self.cancel.store(true, Ordering::Relaxed);
                }
                if let Some(path) = &self.backup_path {
                    if secondary(ui, "Открыть копию", self.work == Work::Idle) {
                        if let Err(e) = space::open_folder(path) {
                            self.log(e, c_red());
                        }
                    }
                }
            });
            if !self.backup_note.is_empty() {
                muted(ui, &self.backup_note);
            }
        });
    }

    pub(super) fn backup_dialog(&mut self, ctx: &egui::Context) {
        if !self.confirm_backup {
            return;
        }
        egui::Modal::new(egui::Id::new("driver-backup-confirm")).show(ctx, |ui| {
            ui.set_min_width(400.0);
            ui.set_max_width(540.0);
            ui.label(heading("Сохранение драйверов", 23.0));
            muted(ui, "Пакеты будут скопированы в %LOCALAPPDATA%\\DiskCare\\DriverBackup. Копия может занимать несколько гигабайт.");
            ui.horizontal_wrapped(|ui| {
                if primary(ui, "Начать экспорт", self.work == Work::Idle) {
                    self.confirm_backup = false;
                    self.work = Work::DriverBackup;
                    self.backup_note = "Определяем пакеты устройств…".into();
                    self.cancel = Arc::new(AtomicBool::new(false));
                    let cancel = self.cancel.clone();
                    let tx = self.tx.clone();
                    thread::spawn(move || {
                        let mut last = std::time::Instant::now();
                        let result = driver_backup::export(&cancel, |n| {
                            if last.elapsed() >= Duration::from_millis(300) {
                                let _ = tx.send(Event::BackupProgress(n));
                                last = std::time::Instant::now();
                            }
                        });
                        let _ = tx.send(Event::BackupDone(result));
                    });
                }
                if secondary(ui, "Отмена", true) { self.confirm_backup = false; }
            });
        });
    }
}
