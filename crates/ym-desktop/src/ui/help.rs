use super::*;

impl App {
    /// Shortcut reference, opened with `?` or the KEYS chip in the status bar.
    pub(crate) fn draw_help_modal(&mut self, ctx: &egui::Context) {
        if !self.show_help {
            return;
        }
        let frame = egui::Frame::new()
            .fill(PANEL)
            .stroke(Stroke::new(1.0_f32, BEVEL_LIGHT))
            .inner_margin(14.0);
        let mut close_clicked = false;
        let response = egui::Modal::new(egui::Id::new("help_modal"))
            .frame(frame)
            .show(ctx, |ui| {
                ui.set_width(330.0);
                ui.label(
                    RichText::new("KEYBOARD SHORTCUTS")
                        .monospace()
                        .color(GREEN)
                        .size(12.0),
                );
                ui.add_space(8.0);
                for (key, action) in [
                    ("Space / F8", "Play / pause"),
                    ("F7 / F9", "Previous / next track"),
                    ("Enter", "Play the selected track"),
                    ("Up / Down", "Volume up / down"),
                    ("M", "Mute / unmute"),
                    ("V", "Cycle visualizer"),
                    ("/ or Ctrl+F", "Focus the find field"),
                    ("? / F1", "Open / close this help"),
                ] {
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(key)
                                .monospace()
                                .color(GREEN)
                                .size(10.0)
                                .strong(),
                        );
                        ui.label(RichText::new(action).color(TEXT).size(11.0));
                    });
                }
                ui.add_space(10.0);
                let (rect, _) = ui.allocate_exact_size(Vec2::new(80.0, 20.0), Sense::hover());
                close_clicked = small_chip(ui, rect, "CLOSE", false, "Close help (?)");
            });
        if close_clicked || response.should_close() {
            self.show_help = false;
        }
    }
}
