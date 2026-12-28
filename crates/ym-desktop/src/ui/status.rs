use super::*;

impl App {
    pub(crate) fn draw_status(&mut self, ui: &mut egui::Ui) {
        let width = ui.available_width();
        let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 20.0), Sense::hover());
        bevel(ui.painter(), rect, PANEL, true);
        let painter = ui.painter();
        let clip = Rect::from_min_max(
            egui::pos2(rect.left() + 4.0, rect.top()),
            egui::pos2(rect.right() - 118.0, rect.bottom()),
        );
        let is_error = self.status.contains("ERROR") || self.status.contains("FAILED");
        painter.with_clip_rect(clip).text(
            egui::pos2(rect.left() + 6.0, rect.center().y),
            Align2::LEFT_CENTER,
            &self.status,
            FontId::monospace(9.0),
            if is_error { AMBER } else { GREEN_DIM },
        );
        let elapsed = self.started.elapsed().as_secs();
        painter.text(
            egui::pos2(rect.right() - 50.0, rect.center().y),
            Align2::RIGHT_CENTER,
            format!("{:02}:{:02}", elapsed / 60, elapsed % 60),
            FontId::monospace(9.0),
            TEXT_DIM,
        );
        let chip = Rect::from_min_size(
            egui::pos2(rect.right() - 44.0, rect.center().y - 7.0),
            Vec2::new(40.0, 14.0),
        );
        if small_chip(ui, chip, "KEYS", self.show_help, "Keyboard shortcuts (?)") {
            self.show_help = !self.show_help;
        }
    }
}
