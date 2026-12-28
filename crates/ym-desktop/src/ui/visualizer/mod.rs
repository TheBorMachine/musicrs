use super::*;

mod ambience;
mod bars;
mod wave;

impl App {
    pub(crate) fn draw_visualizer(&mut self, ui: &mut egui::Ui) {
        let width = ui.available_width();
        let height = ui.available_height().max(70.0);
        let (rect, _) = ui.allocate_exact_size(Vec2::new(width, height), Sense::hover());
        bevel(ui.painter(), rect, PANEL, true);
        let panel = rect.shrink(5.0);
        ui.painter().rect_filled(panel, 2.0, LCD_BG);
        ui.painter().rect_stroke(
            panel,
            2.0,
            Stroke::new(1.0_f32, Color32::from_rgb(0x22, 0x33, 0x22)),
            egui::StrokeKind::Inside,
        );

        self.draw_mode_chips(ui, panel);

        let canvas = Rect::from_min_max(
            egui::pos2(panel.left() + 6.0, panel.top() + 24.0),
            egui::pos2(panel.right() - 6.0, panel.bottom() - 5.0),
        );
        let time = self.started.elapsed().as_secs_f64();
        match self.vis_mode {
            VisMode::Bars => self.draw_bars(ui, canvas, false),
            VisMode::Mirror => self.draw_bars(ui, canvas, true),
            VisMode::Wave => self.draw_wave(ui, canvas),
            VisMode::Ambience => self.draw_ambience(ui, canvas, time),
        }
    }

    /// Mode chips along the top right, and the panel title on the left.
    fn draw_mode_chips(&mut self, ui: &mut egui::Ui, panel: Rect) {
        let mut chip_x = panel.right() - 5.0 - 40.0;
        for mode in VisMode::ALL.iter().rev() {
            let chip =
                Rect::from_min_size(egui::pos2(chip_x, panel.top() + 5.0), Vec2::new(40.0, 15.0));
            if small_chip(
                ui,
                chip,
                mode.label(),
                self.vis_mode == *mode,
                "Switch visualizer (V)",
            ) {
                self.vis_mode = *mode;
            }
            chip_x -= 43.0;
        }
        ui.painter().text(
            egui::pos2(panel.left() + 8.0, panel.top() + 12.0),
            Align2::LEFT_CENTER,
            "VISUALIZER",
            FontId::monospace(9.0),
            GREEN_DIM,
        );
    }
}
