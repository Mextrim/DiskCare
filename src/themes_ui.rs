use super::*;
use theme::Theme;

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub(super) enum Filter {
    #[default]
    All,
    Light,
    Dark,
    Retro,
    Games,
    Favorites,
}
impl Filter {
    const ALL: [Self; 6] = [
        Self::All,
        Self::Light,
        Self::Dark,
        Self::Retro,
        Self::Games,
        Self::Favorites,
    ];
    fn name(self) -> &'static str {
        match self {
            Self::All => "Все",
            Self::Light => "Светлые",
            Self::Dark => "Тёмные",
            Self::Retro => "Ретро",
            Self::Games => "Игровые",
            Self::Favorites => "Избранное",
        }
    }
    fn matches(self, t: Theme, favorites: &[String]) -> bool {
        match self {
            Self::All => true,
            Self::Light => t.light(),
            Self::Dark => !t.light(),
            Self::Retro => t.retro(),
            Self::Games => t.game(),
            Self::Favorites => favorites.iter().any(|id| id == t.id()),
        }
    }
}

fn preview(p: &egui::Painter, r: Rect, theme: Theme) {
    let c = theme.palette();
    let radius = theme.radius() / 2;
    p.rect_filled(r, radius, c.bg);
    p.rect_filled(
        Rect::from_min_size(r.min, egui::vec2(r.width(), 16.0)),
        radius,
        c.nav,
    );
    let side = Rect::from_min_max(
        r.min + egui::vec2(0.0, 16.0),
        Pos2::new(r.left() + r.width() * 0.24, r.bottom()),
    );
    p.rect_filled(side, 0, c.nav);
    for i in 0..3 {
        p.rect_filled(
            Rect::from_min_size(
                side.min + egui::vec2(5.0, 5.0 + i as f32 * 9.0),
                egui::vec2(side.width() * 0.65, 3.0),
            ),
            1,
            if i == 0 { c.accent } else { c.border },
        );
    }
    let body = Rect::from_min_max(
        Pos2::new(side.right() + 6.0, r.top() + 23.0),
        r.max - egui::vec2(6.0, 6.0),
    );
    p.rect_filled(body, radius, theme::mix(c.card, c.accent, 0.13));
    let (glyph, family) = fa_icons::theme_glyph(theme);
    fa_icons::paint_glyph(
        p,
        Rect::from_center_size(
            Pos2::new(body.right() - 13.0, body.center().y),
            egui::vec2(16.0, 16.0),
        ),
        glyph,
        family,
        c.accent,
    );
    p.line_segment(
        [
            body.left_top() + egui::vec2(6.0, 7.0),
            body.right_top() + egui::vec2(-28.0, 7.0),
        ],
        Stroke::new(2.0_f32, c.text),
    );
    p.line_segment(
        [
            body.left_top() + egui::vec2(6.0, 14.0),
            body.right_top() + egui::vec2(-40.0, 14.0),
        ],
        Stroke::new(2.0_f32, c.accent),
    );
}

fn matches_query(theme: Theme, query: &str) -> bool {
    let query = query.trim().to_lowercase();
    query.is_empty()
        || [theme.name(), theme.id(), theme.description()]
            .iter()
            .any(|s| s.to_lowercase().contains(&query))
}

impl App {
    pub(super) fn apply_theme(&mut self, choice: Theme, ctx: &egui::Context) {
        if choice == theme::current() {
            return;
        }
        theme::set(choice);
        style(ctx, &self.prefs);
        match theme::save(choice) {
            Ok(()) => {
                self.theme_save_error = None;
                self.log(format!("Тема оформления · {}", choice.name()), c_accent());
            }
            Err(e) => {
                self.theme_save_error = Some(e.clone());
                self.log(format!("Не удалось сохранить тему · {e}"), c_red());
            }
        }
        ctx.request_repaint();
    }

    pub(super) fn theme_picker(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        ui.label(heading("Темы оформления", 23.0));
        muted(ui, "Выберите стиль или добавьте его в избранное.");
        if let Some(error) = &self.theme_save_error {
            ui.label(RichText::new(format!("Тема не сохранена · {error}")).color(c_red()));
            if secondary(ui, "Повторить сохранение", true) {
                match theme::save(theme::current()) {
                    Ok(()) => self.theme_save_error = None,
                    Err(e) => self.theme_save_error = Some(e),
                }
            }
        }
        ui.horizontal(|ui| {
            ui.add(
                egui::TextEdit::singleline(&mut self.theme_query)
                    .hint_text("Поиск темы…")
                    .desired_width(280.0),
            );
            if !self.theme_query.is_empty() && secondary(ui, "Очистить", true) {
                self.theme_query.clear();
            }
        });
        ui.horizontal_wrapped(|ui| {
            for filter in Filter::ALL {
                if ui
                    .selectable_label(self.theme_filter == filter, filter.name())
                    .clicked()
                {
                    self.theme_filter = filter;
                }
            }
        });
        let current = theme::current();
        let visible: Vec<_> = Theme::ALL
            .into_iter()
            .filter(|t| {
                self.theme_filter.matches(*t, &self.prefs.favorite_themes)
                    && matches_query(*t, &self.theme_query)
            })
            .collect();
        muted(
            ui,
            &format!(
                "Показано {} из {} · Выбрана: {}",
                visible.len(),
                Theme::ALL.len(),
                current.name()
            ),
        );
        if visible.is_empty() {
            panel(ui, |ui| {
                ui.label(heading("Темы не найдены", 20.0));
                muted(ui, "Измените запрос или выберите другой фильтр.");
                if secondary(ui, "Показать все темы", true) {
                    self.theme_query.clear();
                    self.theme_filter = Filter::All;
                }
            });
        }
        let available = ui.available_width();
        let columns = if available >= 780.0 {
            3
        } else if available >= 500.0 {
            2
        } else {
            1
        };
        let width =
            (available - (columns - 1) as f32 * ui.spacing().item_spacing.x) / columns as f32;
        for row in visible.chunks(columns) {
            ui.horizontal(|ui| {
                for &choice in row {
                    let (r, response) =
                        ui.allocate_exact_size(egui::vec2(width, 151.0), Sense::click());
                    let p = ui.painter().with_clip_rect(r);
                    let selected = current == choice;
                    let favorite = self
                        .prefs
                        .favorite_themes
                        .iter()
                        .any(|id| id == choice.id());
                    let radius = (theme::current().radius() / 2).max(1);
                    p.rect_filled(
                        r,
                        radius,
                        if response.hovered() {
                            theme::mix(c_card(), c_accent(), 0.07)
                        } else {
                            c_card()
                        },
                    );
                    p.rect_stroke(
                        r,
                        radius,
                        Stroke::new(
                            if selected { 2.0_f32 } else { 1.0_f32 },
                            if selected { c_accent() } else { c_border() },
                        ),
                        StrokeKind::Inside,
                    );
                    preview(
                        &p,
                        Rect::from_min_max(
                            r.min + egui::vec2(11.0, 10.0),
                            Pos2::new(r.right() - 11.0, r.top() + 78.0),
                        ),
                        choice,
                    );
                    paint_fitted(
                        &p,
                        r.min + egui::vec2(12.0, 87.0),
                        choice.name(),
                        18.0,
                        c_text(),
                        width - 24.0,
                    );
                    paint_fitted(
                        &p,
                        r.min + egui::vec2(12.0, 110.0),
                        choice.description(),
                        13.0,
                        c_muted(),
                        width - 24.0,
                    );
                    let palette = choice.palette();
                    for (i, color) in [palette.bg, palette.card, palette.accent, palette.violet]
                        .into_iter()
                        .enumerate()
                    {
                        let swatch = Rect::from_min_size(
                            r.min + egui::vec2(12.0 + i as f32 * 17.0, 133.0),
                            egui::vec2(12.0, 10.0),
                        );
                        p.rect_filled(swatch, 3, color);
                        p.rect_stroke(
                            swatch,
                            3,
                            Stroke::new(1.0_f32, c_border()),
                            StrokeKind::Inside,
                        );
                    }
                    if selected {
                        p.text(
                            Pos2::new(r.right() - 39.0, r.top() + 138.0),
                            Align2::RIGHT_CENTER,
                            "Активна",
                            FontId::proportional(11.0),
                            c_accent(),
                        );
                    }
                    response.widget_info(|| {
                        egui::WidgetInfo::labeled(
                            egui::WidgetType::SelectableLabel,
                            true,
                            choice.name(),
                        )
                    });
                    let star_rect = Rect::from_center_size(
                        Pos2::new(r.right() - 19.0, r.top() + 137.0),
                        egui::vec2(26.0, 24.0),
                    );
                    let star = ui.interact(
                        star_rect,
                        ui.id().with(("theme-favorite", choice.id())),
                        Sense::click(),
                    );
                    fa_icons::star(
                        &p,
                        star_rect.shrink(3.0),
                        favorite,
                        if favorite {
                            c_warn()
                        } else if star.hovered() {
                            c_accent()
                        } else {
                            c_muted()
                        },
                    );
                    star.widget_info(|| {
                        egui::WidgetInfo::labeled(
                            egui::WidgetType::Button,
                            true,
                            if favorite {
                                "Убрать из избранного"
                            } else {
                                "В избранное"
                            },
                        )
                    });
                    if star.clicked() {
                        if favorite {
                            self.prefs.favorite_themes.retain(|id| id != choice.id());
                        } else {
                            self.prefs.favorite_themes.push(choice.id().to_owned());
                        }
                    } else if response.clicked() && choice != current {
                        self.apply_theme(choice, ctx);
                    }
                    star.on_hover_text(if favorite {
                        "Убрать из избранного"
                    } else {
                        "В избранное"
                    });
                }
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn filters_and_search() {
        assert!(matches_query(Theme::Win10, "windows 10"));
        assert!(!matches_query(Theme::Gta, "windows"));
        assert!(Filter::Light.matches(Theme::Win7, &[]));
        assert!(!Filter::Dark.matches(Theme::Win7, &[]));
        assert!(Filter::Favorites.matches(Theme::Gta, &["gta6".into()]));
    }
}
