use super::*;

impl App {
    /// Oscilloscope line from the newest samples.
    pub(crate) fn draw_wave(&self, ui: &mut egui::Ui, rect: Rect) {
        let painter = ui.painter();
        painter.line_segment(
            [
                egui::pos2(rect.left(), rect.center().y),
                egui::pos2(rect.right(), rect.center().y),
            ],
            Stroke::new(1.0_f32, Color32::from_rgb(0x1D, 0x33, 0x1D)),
        );

        let points = &self.analyzer.wave;
        if points.len() < 2 {
            return;
        }
        let step = rect.width() / (points.len() - 1) as f32;
        let line: Vec<egui::Pos2> = points
            .iter()
            .enumerate()
            .map(|(index, value)| {
                egui::pos2(
                    rect.left() + index as f32 * step,
                    rect.center().y - value * rect.height() * 0.45,
                )
            })
            .collect();

        // Wide dim line behind a thin bright line: old CRT feel.
        painter.add(egui::Shape::line(
            line.clone(),
            Stroke::new(
                3.5_f32,
                Color32::from_rgba_unmultiplied(0x3E, 0x8B, 0x38, 90),
            ),
        ));
        painter.add(egui::Shape::line(line, Stroke::new(1.2_f32, GREEN)));
    }
}
