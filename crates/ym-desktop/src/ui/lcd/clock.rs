use super::*;

impl App {
    /// Elapsed / remaining time and the playback state footer.
    pub(super) fn draw_lcd_clock(&self, ui: &mut egui::Ui, lcd: Rect) {
        let elapsed = if let (Some(audio), true) = (&self.audio, self.current.is_some()) {
            if self.buffering {
                Duration::ZERO
            } else {
                audio.position()
            }
        } else {
            Duration::ZERO
        };
        let total = self
            .current
            .as_ref()
            .and_then(|track| track.duration())
            .unwrap_or_default();

        let painter = ui.painter();
        painter.text(
            egui::pos2(lcd.left() + 8.0, lcd.top() + 62.0),
            Align2::LEFT_TOP,
            format_time(elapsed),
            FontId::monospace(30.0),
            GREEN,
        );
        painter.text(
            egui::pos2(lcd.right() - 8.0, lcd.top() + 62.0),
            Align2::RIGHT_TOP,
            format!("-{}", format_time(total.saturating_sub(elapsed))),
            FontId::monospace(16.0),
            GREEN_DIM,
        );
        painter.text(
            egui::pos2(lcd.left() + 10.0, lcd.top() + 104.0),
            Align2::LEFT_BOTTOM,
            "STEREO · REAL FFT · YANDEX STREAM",
            FontId::monospace(9.0),
            GREEN_DIM,
        );
        let state = if self.buffering {
            "LOADING"
        } else if self.playing {
            "PLAY"
        } else if self.current.is_some() {
            "PAUSE"
        } else {
            "STOP"
        };
        painter.text(
            egui::pos2(lcd.right() - 10.0, lcd.top() + 104.0),
            Align2::RIGHT_BOTTOM,
            state,
            FontId::monospace(9.0),
            if self.playing { GREEN } else { GREEN_DIM },
        );
    }
}
