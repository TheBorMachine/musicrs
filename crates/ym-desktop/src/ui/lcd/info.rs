use super::*;

impl App {
    /// Artist name and stream quality below the title marquee.
    pub(super) fn draw_lcd_info(&self, ui: &mut egui::Ui, lcd: Rect) {
        let painter = ui.painter();
        let (artist, right) = match &self.current {
            Some(track) => (
                track.artists_line().to_uppercase(),
                self.quality_label.clone(),
            ),
            None => (
                String::from("CLICK A TRACK TO START PLAYING"),
                String::from("READY"),
            ),
        };
        painter.text(
            egui::pos2(lcd.left() + 8.0, lcd.top() + 42.0),
            Align2::LEFT_CENTER,
            shorten(&artist, 34),
            FontId::proportional(11.0),
            GREEN_DIM,
        );
        painter.text(
            egui::pos2(lcd.right() - 8.0, lcd.top() + 42.0),
            Align2::RIGHT_CENTER,
            right,
            FontId::monospace(10.0),
            GREEN_DIM,
        );
    }
}
