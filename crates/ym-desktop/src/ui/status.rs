use super::*;

impl App {
    pub(crate) fn draw_status(&mut self, ui: &mut egui::Ui) {
        let width = ui.available_width();
        let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 18.0), Sense::hover());
        bevel(ui.painter(), rect, PANEL, true);
        let painter = ui.painter();
        painter.text(
            egui::pos2(rect.left() + 6.0, rect.center().y),
            Align2::LEFT_CENTER,
            shorten(&self.status, 52),
            FontId::monospace(9.0),
            GREEN_DIM,
        );
        let elapsed = self.started.elapsed().as_secs();
        painter.text(
            egui::pos2(rect.right() - 6.0, rect.center().y),
            Align2::RIGHT_CENTER,
            format!("{:02}:{:02} UPTIME", elapsed / 60, elapsed % 60),
            FontId::monospace(9.0),
            TEXT_DIM,
        );
    }
}
