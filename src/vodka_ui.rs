use super::*;

pub(super) fn angled(p: &egui::Painter, r: Rect, fill: Color32, stroke: Stroke) {
    let cut = (r.height() * 0.22).min(r.width() * 0.16);
    p.add(egui::Shape::convex_polygon(
        vec![
            Pos2::new(r.left() + cut, r.top()),
            r.right_top(),
            Pos2::new(r.right() - cut, r.bottom()),
            r.left_bottom(),
        ],
        fill,
        stroke,
    ));
}

pub(super) fn brand(p: &egui::Painter, r: Rect) {
    angled(p, r, c_accent(), Stroke::NONE);
    p.text(
        r.center(),
        Align2::CENTER_CENTER,
        "D",
        FontId::new(
            r.height() * 0.72,
            egui::FontFamily::Name("studio-italic".into()),
        ),
        c_dark(),
    );
}

impl App {
    pub(super) fn top_navigation(&mut self, ctx: &egui::Context) {
        egui::TopBottomPanel::top("vodka-navigation")
            .show_separator_line(false)
            .frame(
                egui::Frame::new()
                    .fill(c_nav())
                    .inner_margin(egui::Margin::symmetric(26, 8)),
            )
            .show(ctx, |ui| {
                ui.horizontal_wrapped(|ui| {
                    for (tab, label) in NAV_ITEMS {
                        let text = label.to_uppercase();
                        let selected = self.tab == tab;
                        let font =
                            FontId::new(15.0, egui::FontFamily::Name("studio-italic".into()));
                        let color = if selected { c_dark() } else { c_muted() };
                        let galley = ui.painter().layout_no_wrap(text, font, color);
                        let (r, response) = ui.allocate_exact_size(
                            egui::vec2(galley.size().x + 32.0, 36.0),
                            Sense::click(),
                        );
                        let p = ui.painter();
                        if selected || response.hovered() {
                            angled(
                                p,
                                r,
                                if selected { c_accent() } else { c_card() },
                                Stroke::NONE,
                            );
                        }
                        p.galley(r.center() - galley.size() * 0.5, galley, color);
                        response.widget_info(|| {
                            egui::WidgetInfo::labeled(egui::WidgetType::Button, true, label)
                        });
                        if response.clicked() {
                            self.tab = tab;
                        }
                    }
                });
            });
    }
}
