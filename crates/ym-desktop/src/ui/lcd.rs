use super::*;

impl App {
    pub(crate) fn draw_lcd(&mut self, ui: &mut egui::Ui) {
        let width = ui.available_width();
        let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 120.0), Sense::hover());
        bevel(ui.painter(), rect, PANEL, true);
        let lcd = rect.shrink(5.0);
        let painter = ui.painter();
        painter.rect_filled(lcd, 2.0, LCD_BG);
        painter.rect_stroke(
            lcd,
            2.0,
            Stroke::new(1.0_f32, Color32::from_rgb(0x22, 0x33, 0x22)),
            egui::StrokeKind::Inside,
        );

        let time = self.started.elapsed().as_secs_f64();

        // Title marquee.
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
        let layout = painter.layout_no_wrap(title.clone(), font.clone(), GREEN);
        let overflow = (layout.size().x - clip.width()).max(0.0);
        let offset = if overflow > 1.0 {
            ((time * 34.0) as f32) % (overflow + 30.0)
        } else {
            0.0
        };
        let painter = painter.with_clip_rect(clip);
        painter.text(
            egui::pos2(clip.left() - offset, clip.top()),
            Align2::LEFT_TOP,
            &title,
            font,
            GREEN,
        );

        let painter = ui.painter();
        let artist = self
            .current
            .as_ref()
            .map(|track| track.artists_line().to_uppercase())
            .unwrap_or_else(|| String::from("YANDEX MUSIC"));
        painter.text(
            egui::pos2(lcd.left() + 8.0, lcd.top() + 40.0),
            Align2::LEFT_CENTER,
            shorten(&artist, 34),
            FontId::proportional(11.0),
            GREEN_DIM,
        );
        painter.text(
            egui::pos2(lcd.right() - 8.0, lcd.top() + 40.0),
            Align2::RIGHT_CENTER,
            &self.quality_label,
            FontId::monospace(10.0),
            GREEN_DIM,
        );

        // Time row.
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
