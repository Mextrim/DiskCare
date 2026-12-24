use super::*;
use std::path::PathBuf;

impl App {
    fn start_space(&mut self, root: PathBuf) {
        if self.work != Work::Idle {
            return;
        }
        self.work = Work::SpaceScan;
        self.space_report = None;
        self.space_note = "Сканируем папки и размеры файлов…".into();
        self.cancel = Arc::new(AtomicBool::new(false));
        let cancel = self.cancel.clone();
        let tx = self.tx.clone();
        thread::spawn(move || {
            let result = space::analyze(root, &cancel, |files, bytes| {
                let _ = tx.send(Event::SpaceProgress(files, bytes));
            });
            let _ = tx.send(Event::SpaceDone(result));
        });
    }

    pub(super) fn space_page(&mut self, ui: &mut egui::Ui) {
        self.header(
            ui,
            "Анализ места",
            "Посмотрите, какие папки и файлы занимают больше всего места.",
        );
        let idle = self.work == Work::Idle;
        let mut start = None;
        let mut open = None;
        panel(ui, |ui| {
            ui.label(heading("Выберите диск", 23.0));
            if self.space_drive.is_none() {
                self.space_drive = self.drives.first().map(|d| d.letter);
            }
            ui.horizontal_wrapped(|ui| {
                for d in &self.drives {
                    if ui
                        .add_enabled(
                            idle,
                            egui::Button::new(format!("{}:", d.letter))
                                .fill(if self.space_drive == Some(d.letter) {
                                    theme::mix(c_card(), c_accent(), 0.25)
                                } else {
                                    c_bg()
                                })
                                .corner_radius(10),
                        )
                        .clicked()
                    {
                        self.space_drive = Some(d.letter);
                        self.space_report = None;
                        self.space_note.clear();
                    }
                }
            });
            ui.horizontal_wrapped(|ui| {
                if primary(ui, "Проверить место", idle && self.space_drive.is_some())
                {
                    start = self
                        .drives
                        .iter()
                        .find(|d| Some(d.letter) == self.space_drive)
                        .map(|d| d.root());
                }
                if self.work == Work::SpaceScan && secondary(ui, "Остановить", true) {
                    self.cancel.store(true, Ordering::Relaxed);
                }
                if self.work == Work::SpaceScan {
                    ui.add(egui::Spinner::new().size(20.0).color(c_accent()));
                }
            });
            if !self.space_note.is_empty() {
                muted(ui, &self.space_note);
            }
            muted(
                ui,
                "Учитываются логические размеры файлов. Ссылки и недоступные папки пропускаются.",
            );
        });
        if let Some(report) = &self.space_report {
            ui.add_space(12.0);
            panel(ui, |ui| {
                ui.label(heading("Результаты", 23.0));
                ui.label(RichText::new(report.root.display().to_string()).color(c_muted()));
                ui.horizontal_wrapped(|ui| {
                    if ui
                        .selectable_label(!self.space_files_view, "Папки")
                        .clicked()
                    {
                        self.space_files_view = false;
                    }
                    if ui
                        .selectable_label(self.space_files_view, "Крупные файлы")
                        .clicked()
                    {
                        self.space_files_view = true;
                    }
                    if secondary(ui, "Копировать отчёт", true) {
                        let mut text = format!(
                            "DiskCare · {}\nФайлов: {} · {}\n",
                            report.root.display(),
                            report.files,
                            size(report.bytes)
                        );
                        for g in &report.groups {
                            text.push_str(&format!("{}  {}\n", size(g.bytes), g.path.display()));
                        }
                        text.push_str("\nКрупные файлы\n");
                        for f in &report.largest {
                            text.push_str(&format!("{}  {}\n", size(f.bytes), f.path.display()));
                        }
                        ui.ctx().copy_text(text);
                    }
                    if idle
                        && report.root.parent().is_some()
                        && secondary(ui, "На уровень выше", true)
                    {
                        if let Some(parent) = report.root.parent() {
                            start = Some(parent.to_path_buf());
                        }
                    }
                });
                egui::ScrollArea::vertical()
                    .max_height(430.0)
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        if self.space_files_view {
                            for (i, file) in report.largest.iter().enumerate() {
                                ui.push_id(i, |ui| {
                                    ui.separator();
                                    ui.label(
                                        RichText::new(size(file.bytes)).color(c_accent()).strong(),
                                    );
                                    ui.add(
                                        egui::Label::new(
                                            RichText::new(file.path.display().to_string())
                                                .color(c_text()),
                                        )
                                        .truncate(),
                                    )
                                    .on_hover_text(file.path.display().to_string());
                                    if secondary(ui, "Открыть папку", idle) {
                                        open = file.path.parent().map(|p| p.to_path_buf());
                                    }
                                });
                            }
                        } else {
                            for (i, group) in
                                report.groups.iter().filter(|g| g.bytes > 0).enumerate()
                            {
                                ui.push_id(i, |ui| {
                                    ui.separator();
                                    let title = if group.root_files {
                                        "Файлы в корне".into()
                                    } else {
                                        group
                                            .path
                                            .file_name()
                                            .unwrap_or_default()
                                            .to_string_lossy()
                                            .into_owned()
                                    };
                                    ui.horizontal(|ui| {
                                        ui.label(RichText::new(title).color(c_text()).strong())
                                            .on_hover_text(group.path.display().to_string());
                                        ui.with_layout(
                                            Layout::right_to_left(Align::Center),
                                            |ui| {
                                                ui.label(
                                                    RichText::new(size(group.bytes))
                                                        .color(c_accent()),
                                                );
                                            },
                                        );
                                    });
                                    bar(
                                        ui,
                                        if report.bytes > 0 {
                                            group.bytes as f32 / report.bytes as f32
                                        } else {
                                            0.0
                                        },
                                        [c_accent(), c_blue(), c_violet(), c_warn()][i % 4],
                                    );
                                    if !group.root_files {
                                        ui.horizontal_wrapped(|ui| {
                                            if secondary(ui, "Внутрь", idle) {
                                                start = Some(group.path.clone());
                                            }
                                            if secondary(ui, "Открыть папку", idle) {
                                                open = Some(group.path.clone());
                                            }
                                        });
                                    }
                                });
                            }
                        }
                    });
            });
        }
        if let Some(path) = open {
            if let Err(e) = space::open_folder(&path) {
                self.log(e, c_red());
            }
        }
        if let Some(path) = start {
            self.start_space(path);
        }
    }
}
