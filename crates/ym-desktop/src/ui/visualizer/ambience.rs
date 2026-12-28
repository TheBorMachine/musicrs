use super::*;

impl App {
    /// Slow glow that follows the low, middle and high bands.
    pub(crate) fn draw_ambience(&self, ui: &mut egui::Ui, rect: Rect, time: f64) {
        let [low, middle, high] = self.analyzer.bands;
        let energy = self.analyzer.energy;
        let painter = ui.painter().with_clip_rect(rect);

        draw_wash(&painter, rect, energy);
        draw_orbs(&painter, rect, [low, middle, high], time);
        draw_droplets(&painter, rect, time, energy, high);
    }
}

/// Background wash: a few wide strips, dark green to black.
fn draw_wash(painter: &egui::Painter, rect: Rect, energy: f32) {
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
}

/// Three orbs, one per band. They drift and pulse with their band.
fn draw_orbs(painter: &egui::Painter, rect: Rect, bands: [f32; 3], time: f64) {
    let orbs = [
        (
            bands[0],
            0.32,
            0.55,
            1.3,
            Color32::from_rgb(0x3D, 0xB0, 0x60),
        ),
        (
            bands[1],
            0.62,
            0.42,
            1.9,
            Color32::from_rgb(0x8B, 0xD0, 0x4A),
        ),
        (bands[2], 0.48, 0.72, 2.6, AMBER),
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
}

/// Droplets that rise faster with more energy.
fn draw_droplets(painter: &egui::Painter, rect: Rect, time: f64, energy: f32, high: f32) {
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
