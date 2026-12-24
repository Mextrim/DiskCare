use super::*;

impl App {
    fn start_old_preview(&mut self) {
        if self.work != Work::Idle || !self.admin {
            return;
        }
        self.old_preview = None;
        self.old_note = "Проверяем Windows.old…".into();
        self.work = Work::OldPreview;
        self.cancel = Arc::new(AtomicBool::new(false));
        let cancel = self.cancel.clone();
        let tx = self.tx.clone();
        thread::spawn(move || {
            let _ = tx.send(Event::OldPreview(old_windows::preview(&cancel)));
        });
    }
    fn start_old_remove(&mut self) {
        if self.work != Work::Idle || !self.admin || !self.accept_old {
            return;
        }
        let Some((id, _)) = self.old_preview.take() else {
            return;
        };
        self.work = Work::OldDelete;
        self.old_note = "Удаляем Windows.old. Дождитесь завершения.".into();
        let tx = self.tx.clone();
        thread::spawn(move || {
            let _ = tx.send(Event::OldRemoved(old_windows::remove(id)));
        });
    }
    pub(super) fn old_windows_card(&mut self, ui: &mut egui::Ui) {
        panel(ui, |ui| {
            ui.label(heading("Предыдущая версия Windows", 23.0));
            muted(ui, "Папка Windows.old на системном диске.");
            ui.label(
                RichText::new(
                    "Удаление лишит возможности отката и удалит личные файлы из этой папки.",
                )
                .size(15.0)
                .color(c_warn()),
            );
            let idle = self.work == Work::Idle;
            ui.horizontal_wrapped(|ui| {
                if self.admin {
                    if secondary(ui, "Проверить Windows.old", idle) {
                        self.start_old_preview();
                    }
                    if primary(
                        ui,
                        "Удалить Windows.old",
                        idle && self.old_preview.is_some(),
                    ) {
                        self.accept_old = false;
                        self.confirm_old = true;
                    }
                    if self.work == Work::OldPreview && secondary(ui, "Остановить", true)
                    {
                        self.cancel.store(true, Ordering::Relaxed);
                    }
                } else if secondary(ui, "Открыть от администратора", idle) {
                    match disks::restart_for_old_windows() {
                        Ok(()) => {
                            self.old_note = "Открыто окно DiskCare с правами администратора.".into()
                        }
                        Err(e) => {
                            self.old_note = e.clone();
                            self.log(e, c_red());
                        }
                    }
                }
            });
            if !self.old_note.is_empty() {
                muted(ui, &self.old_note);
            }
        });
    }
    pub(super) fn old_windows_dialog(&mut self, ctx: &egui::Context) {
        if !self.confirm_old {
            return;
        }
        egui::Modal::new(egui::Id::new("confirm-old-windows")).show(ctx, |ui| {
            ui.set_min_width(400.0);
            ui.label(RichText::new("Необратимое удаление").size(14.0).color(c_warn()));
            ui.label(heading("Удалить Windows.old?", 22.0));
            ui.label("Все доступные файлы в папке будут удалены без корзины. Откат к предыдущей версии Windows станет невозможен.");
            ui.label("Сначала сохраните нужные личные файлы из Windows.old.");
            if self.old_preview.is_some_and(|(_, s)| s.skipped > 0) {
                ui.label(RichText::new("Проверка была неполной. Удаление также может завершиться частично.").color(c_warn()));
            }
            ui.checkbox(&mut self.accept_old, "Я понимаю последствия удаления");
            ui.horizontal(|ui| {
                if primary(ui, "Удалить Windows.old", self.accept_old && self.work == Work::Idle) {
                    self.confirm_old = false;
                    self.start_old_remove();
                }
                if secondary(ui, "Отмена", true) { self.confirm_old = false; self.accept_old = false; }
            });
        });
    }
}
