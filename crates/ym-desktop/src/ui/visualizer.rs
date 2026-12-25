use super::*;

impl App {
    pub(crate) fn draw_visualizer(&mut self, ui: &mut egui::Ui) {
        let width = ui.available_width();
        let height = 100.0;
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

        // Mode chips, right to left.
        let mut chip_x = panel.right() - 5.0 - 40.0;
        for mode in VisMode::ALL.iter().rev() {
            let chip =
                Rect::from_min_size(egui::pos2(chip_x, panel.top() + 5.0), Vec2::new(40.0, 15.0));
            if small_chip(ui, chip, mode.label(), self.vis_mode == *mode) {
                self.vis_mode = *mode;
            }
            chip_x -= 43.0;
        }
        ui.painter().text(
            egui::pos2(panel.left() + 8.0, panel.top() + 12.0),
            Align2::LEFT_CENTER,
            self.vis_mode.label(),
            FontId::monospace(9.0),
            GREEN_DIM,
        );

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

    /// Spectrum bars from the FFT, with falling peak caps.
    pub(crate) fn draw_bars(&self, ui: &mut egui::Ui, rect: Rect, mirror: bool) {
        let painter = ui.painter();
        let gap = 2.0;
        let bar_width = ((rect.width() - gap * (analyzer::BANDS as f32 - 1.0))
            / analyzer::BANDS as f32)
            .max(1.0);
        let middle = rect.center().y;

        painter.line_segment(
            [
                egui::pos2(rect.left(), rect.bottom()),
                egui::pos2(rect.right(), rect.bottom()),
            ],
            Stroke::new(1.0_f32, Color32::from_rgb(0x1D, 0x33, 0x1D)),
        );

        for band in 0..analyzer::BANDS {
            let level = self.analyzer.levels[band];
            let peak = self.analyzer.peaks[band];
            let x = rect.left() + band as f32 * (bar_width + gap);

            let (top, bottom) = if mirror {
                let height = (rect.height() * 0.5 * level).max(1.0);
                (middle - height, middle + height)
            } else {
                let height = (rect.height() * level).max(1.0);
                (rect.bottom() - height, rect.bottom())
            };
            let color = if level > 0.78 {
                AMBER
            } else if level > 0.5 {
                Color32::from_rgb(0x7B, 0xCF, 0x5A)
            } else {
                GREEN
            };
            painter.rect_filled(
                Rect::from_min_max(egui::pos2(x, top), egui::pos2(x + bar_width, bottom)),
                0.0,
                color,
            );

            // Peak cap.
            if peak > 0.01 {
                let y = if mirror {
                    middle - rect.height() * 0.5 * peak - 2.0
                } else {
                    rect.bottom() - rect.height() * peak - 2.0
                };
                painter.rect_filled(
                    Rect::from_min_max(egui::pos2(x, y), egui::pos2(x + bar_width, y + 1.5)),
                    0.0,
                    if mirror {
                        GREEN
                    } else {
                        Color32::from_rgb(0xA8, 0xD8, 0x98)
                    },
                );
            }
        }

        if mirror {
            painter.line_segment(
                [
                    egui::pos2(rect.left(), middle),
                    egui::pos2(rect.right(), middle),
                ],
                Stroke::new(1.0_f32, Color32::from_rgb(0x2A, 0x4A, 0x2A)),
            );
        }
    }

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

    /// Slow glow that follows the low, middle and high bands.
    pub(crate) fn draw_ambience(&self, ui: &mut egui::Ui, rect: Rect, time: f64) {
        let painter = ui.painter();
        let [low, middle, high] = self.analyzer.bands;
        let energy = self.analyzer.energy;
        let painter = painter.with_clip_rect(rect);

        // Background wash: a few wide strips, dark green to black.
        for step in 0..10 {
            let share = step as f32 / 10.0;
            let color = Color32::from_rgb(
                (6.0 + energy * 26.0 * share) as u8,
                (10.0 + energy * 46.0 * share) as u8,
                (8.0 + energy * 24.0 * share) as u8,
            );
            painter.rect_filled(
                Rect::from_min_max(
                    egui::pos2(rect.left(), rect.top() + rect.height() * share),
                    egui::pos2(
                        rect.right(),
                        rect.top() + rect.height() * (share + 0.1) + 1.0,
                    ),
                ),
                0.0,
                color,
            );
        }

        // Three orbs, one per band. They drift and pulse with their band.
        let orbs = [
            (low, 0.32, 0.55, 1.3, Color32::from_rgb(0x3D, 0xB0, 0x60)),
            (middle, 0.62, 0.42, 1.9, Color32::from_rgb(0x8B, 0xD0, 0x4A)),
            (high, 0.48, 0.72, 2.6, AMBER),
        ];
        for (index, (band, x_share, y_share, speed, color)) in orbs.iter().enumerate() {
            let drift_x = (time * speed + index as f64 * 2.0).sin() as f32 * rect.width() * 0.08;
            let drift_y = (time * speed * 0.7 + index as f64).cos() as f32 * rect.height() * 0.12;
            let center = egui::pos2(
                rect.left() + rect.width() * x_share + drift_x,
                rect.top() + rect.height() * y_share + drift_y,
            );
            let radius = 10.0 + band * rect.height() * 0.55;

            for layer in 0..5 {
                let share = 1.0 - layer as f32 * 0.17;
                let alpha = (12.0 + band * 80.0).min(90.0) as u8;
                painter.circle_filled(
                    center,
                    radius * share,
                    Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), alpha / 4),
                );
            }
            painter.circle_filled(
                center,
                3.0 + band * 7.0,
                Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 120),
            );
            painter.circle_stroke(
                center,
                radius,
                Stroke::new(
                    1.0_f32,
                    Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 50),
                ),
            );
        }

        // Droplets that rise faster with more energy.
        for index in 0..26u32 {
            let phase = time as f32 * (0.25 + energy * 1.6) + index as f32 * 0.8;
            let x = rect.left() + (phase.sin() * 0.5 + 0.5) * rect.width();
            let y = rect.bottom() - (phase * 0.35 % 1.0) * rect.height();
            let size = 1.0 + (high * 2.0);
            painter.circle_filled(
                egui::pos2(x, y),
                size,
                Color32::from_rgba_unmultiplied(GREEN.r(), GREEN.g(), GREEN.b(), 30),
            );
        }
    }
}
