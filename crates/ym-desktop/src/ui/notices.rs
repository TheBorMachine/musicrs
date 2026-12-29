use super::*;

impl App {
    /// Stacked, auto-dismissing notifications in the top-right corner.
    /// Errors and warnings replace the old status-line error text.
    pub(crate) fn draw_notifications(&mut self, ctx: &egui::Context, area: Rect) {
        if self.notices.is_empty() {
            return;
        }
        let width = (area.width() * 0.55).clamp(240.0, 340.0);
        // Below the title bar so the account controls stay visible.
        let pos = egui::pos2(area.right() - 10.0 - width, area.top() + 36.0);
        let mut dismiss = Vec::new();
        let mut hold = Vec::new();

        egui::Area::new(egui::Id::new("notifications"))
            .fixed_pos(pos)
            .order(egui::Order::Foreground)
            .show(ctx, |ui| {
                ui.set_width(width);
                let notices = &self.notices;
                for (index, notice) in notices.iter().enumerate() {
                    if index > 0 {
                        ui.add_space(6.0);
                    }
                    let galley = ui.painter().layout(
                        notice.message.clone(),
                        FontId::proportional(11.0),
                        TEXT,
                        width - 20.0,
                    );
                    let height = (30.0 + galley.rows.len() as f32 * 14.0).clamp(48.0, 120.0);
                    let (rect, response) =
                        ui.allocate_exact_size(Vec2::new(width, height), Sense::hover());
                    let accent = match notice.kind {
                        NoticeKind::Error | NoticeKind::Warning => AMBER,
                        NoticeKind::Info => GREEN,
                    };
                    let painter = ui.painter();
                    bevel(painter, rect, PANEL, true);
                    painter.rect_filled(
                        Rect::from_min_size(rect.left_top(), Vec2::new(3.0, rect.height())),
                        0.0,
                        accent,
                    );
                    painter.rect_filled(
                        Rect::from_min_max(
                            egui::pos2(rect.left() + 3.0, rect.top() + 1.0),
                            egui::pos2(rect.right() - 1.0, rect.top() + 17.0),
                        ),
                        0.0,
                        HEADER_BG,
                    );
                    painter.text(
                        egui::pos2(rect.left() + 10.0, rect.top() + 9.0),
                        Align2::LEFT_CENTER,
                        notice.kind.label(),
                        FontId::monospace(9.0),
                        accent,
                    );
                    let close_rect = Rect::from_min_size(
                        egui::pos2(rect.right() - 20.0, rect.top() + 2.0),
                        Vec2::new(16.0, 14.0),
                    );
                    painter.galley(
                        egui::pos2(rect.left() + 10.0, rect.top() + 22.0),
                        galley,
                        TEXT,
                    );
                    let closed = ui
                        .push_id(notice.id, |ui| {
                            small_chip(ui, close_rect, "X", false, "Dismiss notification")
                        })
                        .inner;
                    if closed {
                        dismiss.push(notice.id);
                    }
                    if response.hovered() {
                        hold.push(notice.id);
                    }
                }
            });

        for id in hold {
            self.hold_notice(id);
        }
        for id in dismiss {
            self.dismiss_notice(id);
        }
    }
}
