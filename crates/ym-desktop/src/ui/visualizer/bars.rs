use super::*;

impl App {
    /// Spectrum bars from the FFT, with falling peak caps.
    pub(crate) fn draw_bars(&self, ui: &mut egui::Ui, rect: Rect, mirror: bool) {
        let painter = ui.painter();
        let layout = BarLayout::new(rect, mirror);
        painter.line_segment(
            [
                egui::pos2(rect.left(), rect.bottom()),
                egui::pos2(rect.right(), rect.bottom()),
            ],
            Stroke::new(1.0_f32, Color32::from_rgb(0x1D, 0x33, 0x1D)),
        );

        for band in 0..analyzer::BANDS {
            layout.draw_band(
                painter,
                band,
                self.analyzer.levels[band],
                self.analyzer.peaks[band],
            );
        }

        if mirror {
            painter.line_segment(
                [
                    egui::pos2(rect.left(), layout.middle),
                    egui::pos2(rect.right(), layout.middle),
                ],
                Stroke::new(1.0_f32, Color32::from_rgb(0x2A, 0x4A, 0x2A)),
            );
        }
    }
}

struct BarLayout {
    rect: Rect,
    middle: f32,
    bar_width: f32,
    gap: f32,
    mirror: bool,
}

impl BarLayout {
    fn new(rect: Rect, mirror: bool) -> Self {
        let gap = 2.0;
        let bar_width = ((rect.width() - gap * (analyzer::BANDS as f32 - 1.0))
            / analyzer::BANDS as f32)
            .max(1.0);
        Self {
            rect,
            middle: rect.center().y,
            bar_width,
            gap,
            mirror,
        }
    }

    fn draw_band(&self, painter: &egui::Painter, band: usize, level: f32, peak: f32) {
        let x = self.rect.left() + band as f32 * (self.bar_width + self.gap);
        let (top, bottom) = if self.mirror {
            let height = (self.rect.height() * 0.5 * level).max(1.0);
            (self.middle - height, self.middle + height)
        } else {
            let height = (self.rect.height() * level).max(1.0);
            (self.rect.bottom() - height, self.rect.bottom())
        };
        let color = if level > 0.78 {
            AMBER
        } else if level > 0.5 {
            Color32::from_rgb(0x7B, 0xCF, 0x5A)
        } else {
            GREEN
        };
        painter.rect_filled(
            Rect::from_min_max(egui::pos2(x, top), egui::pos2(x + self.bar_width, bottom)),
            0.0,
            color,
        );

        // Peak cap.
        if peak > 0.01 {
            let y = if self.mirror {
                self.middle - self.rect.height() * 0.5 * peak - 2.0
            } else {
                self.rect.bottom() - self.rect.height() * peak - 2.0
            };
            painter.rect_filled(
                Rect::from_min_max(egui::pos2(x, y), egui::pos2(x + self.bar_width, y + 1.5)),
                0.0,
                if self.mirror {
                    GREEN
                } else {
                    Color32::from_rgb(0xA8, 0xD8, 0x98)
                },
            );
        }
    }
}
