use super::*;
use egui::scroll_area::ScrollBarVisibility;

const GUTTER: f32 = 18.0;
const MIN_HANDLE: f32 = 34.0;

fn handle_rect(track: Rect, viewport: f32, content: f32, offset: f32) -> Rect {
    let length = (track.height() * viewport / content.max(1.0))
        .max(MIN_HANDLE)
        .min(track.height());
    let travel = (track.height() - length).max(0.0);
    let max_offset = (content - viewport).max(0.0);
    let fraction = if max_offset > 0.0 {
        (offset / max_offset).clamp(0.0, 1.0)
    } else {
        0.0
    };
    Rect::from_min_size(
        Pos2::new(track.left(), track.top() + travel * fraction),
        egui::vec2(track.width(), length),
    )
}

pub(super) fn show(ui: &mut egui::Ui, tab: Tab, add: impl FnOnce(&mut egui::Ui)) {
    let size = ui.available_size();
    if size.x <= GUTTER || size.y <= 0.0 {
        return;
    }
    let (outer, _) = ui.allocate_exact_size(size, Sense::hover());
    let content_rect = Rect::from_min_max(outer.min, outer.max - egui::vec2(GUTTER, 0.0));
    let mut child = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(content_rect)
            .layout(Layout::top_down(Align::Min)),
    );
    child.set_clip_rect(content_rect.intersect(ui.clip_rect()));
    let output = egui::ScrollArea::vertical()
        .id_salt(("page-scroll", tab))
        .scroll_bar_visibility(ScrollBarVisibility::AlwaysHidden)
        .auto_shrink([false, false])
        .show(&mut child, add);
    let viewport = output.inner_rect.height();
    let content = output.content_size.y;
    if content <= viewport || viewport < 20.0 {
        return;
    }

    let track = Rect::from_min_max(
        Pos2::new(outer.right() - 10.0, outer.top() + 4.0),
        Pos2::new(outer.right() - 4.0, outer.bottom() - 4.0),
    );
    let id = output.id.with("diskcare-scroll-handle");
    let hit = Rect::from_min_max(
        Pos2::new(outer.right() - GUTTER, track.top()),
        Pos2::new(outer.right(), track.bottom()),
    );
    let response = ui.interact(hit, id, Sense::click_and_drag());
    let handle = handle_rect(track, viewport, content, output.state.offset.y);
    let grab_id = id.with("grab");
    if response.drag_started() {
        let y = ui
            .input(|i| i.pointer.press_origin())
            .map_or(handle.center().y, |p| p.y);
        let grab = if handle.top() <= y && y <= handle.bottom() {
            y - handle.top()
        } else {
            handle.height() / 2.0
        };
        ui.ctx().data_mut(|d| d.insert_temp(grab_id, grab));
    }
    let target = if response.dragged() {
        response.interact_pointer_pos().map(|p| {
            let grab = ui
                .ctx()
                .data(|d| d.get_temp::<f32>(grab_id))
                .unwrap_or(handle.height() / 2.0);
            p.y - grab
        })
    } else if response.clicked() {
        response.interact_pointer_pos().and_then(|p| {
            if p.y < handle.top() || p.y > handle.bottom() {
                Some(p.y - handle.height() / 2.0)
            } else {
                None
            }
        })
    } else {
        None
    };
    if let Some(top) = target {
        let travel = track.height() - handle.height();
        if travel > 0.0 {
            let fraction = ((top - track.top()) / travel).clamp(0.0, 1.0);
            let mut state = output.state;
            state.offset.y = fraction * (content - viewport);
            state.store(ui.ctx(), output.id);
            ui.ctx().request_repaint();
        }
    }
    if response.drag_stopped() {
        ui.ctx().data_mut(|d| d.remove::<f32>(grab_id));
    }
    let painter = ui.painter().with_clip_rect(outer.intersect(ui.clip_rect()));
    painter.rect_filled(track, 3, c_border());
    let hover = response.hovered() || response.dragged();
    let width = if hover { 9.0 } else { 6.0 };
    let thumb = Rect::from_center_size(handle.center(), egui::vec2(width, handle.height()));
    let color = if response.dragged() {
        c_accent()
    } else if hover {
        theme::mix(c_accent(), c_text(), 0.12)
    } else {
        theme::mix(c_border(), c_accent(), 0.55)
    };
    painter.rect_filled(thumb, 5, color);
    if hover {
        painter.rect_stroke(
            thumb,
            5,
            Stroke::new(1.0_f32, c_accent()),
            StrokeKind::Inside,
        );
        response.on_hover_cursor(egui::CursorIcon::PointingHand);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn handle_stays_inside_track() {
        let track = Rect::from_min_size(Pos2::ZERO, egui::vec2(6.0, 400.0));
        let start = handle_rect(track, 400.0, 1600.0, 0.0);
        let end = handle_rect(track, 400.0, 1600.0, 1200.0);
        assert_eq!(start.top(), track.top());
        assert_eq!(end.bottom(), track.bottom());
        assert_eq!(
            handle_rect(track, 400.0, 100000.0, 0.0).height(),
            MIN_HANDLE
        );
    }
}
