use super::*;

impl App {
    /// Scrolling track title (or buffering/ready message) on the top LCD line.
    pub(super) fn draw_lcd_marquee(&self, ui: &mut egui::Ui, lcd: Rect, time: f64) {
        let title = match (&self.current, self.buffering) {
            (_, true) => format!("BUFFERING{}", ".".repeat(1 + (time as usize % 3))),
            (Some(track), _) => match track.number_in_set.filter(|number| *number > 0) {
                Some(number) => format!("{number}. {}", track.title.to_uppercase()),
                None => track.title.to_uppercase(),
            },
            (None, _) => String::from("YM DESKTOP 1.0  READY"),
        };
        let font = FontId::monospace(19.0);
        let clip = Rect::from_min_max(
            egui::pos2(lcd.left() + 8.0, lcd.top() + 8.0),
            egui::pos2(lcd.right() - 8.0, lcd.top() + 34.0),
        );
        let painter = ui.painter();
        let layout = painter.layout_no_wrap(title.clone(), font.clone(), GREEN);
        let overflow = (layout.size().x - clip.width()).max(0.0);
        let offset = if overflow > 1.0 {
            // Pause at the start and end so the title stays readable.
            let speed = 34.0_f64;
            let travel = overflow as f64 / speed;
            let hold_start = 1.0_f64;
            let hold_end = 2.0_f64;
            let phase = time % (hold_start + travel + hold_end);
            if phase < hold_start {
                0.0
            } else if phase < hold_start + travel {
                ((phase - hold_start) * speed) as f32
            } else {
                overflow
            }
        } else {
            0.0
        };
        painter.with_clip_rect(clip).text(
            egui::pos2(clip.left() - offset, clip.top()),
            Align2::LEFT_TOP,
            &title,
            font,
            GREEN,
        );
    }
}
