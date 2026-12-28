use super::*;

impl App {
    /// Prev / Play-Pause / Stop / Next row.
    pub(super) fn draw_transport_buttons(&self, ui: &mut egui::Ui, inner: Rect) -> Option<Action> {
        let mut action = None;
        let mut x = inner.left();
        let height = inner.height();

        let mut key = |ui: &mut egui::Ui, icon: Icon, width: f32, active: bool, tip: &str| {
            let rect = Rect::from_min_size(egui::pos2(x, inner.top()), Vec2::new(width, height));
            x += width + 4.0;
            icon_button(ui, rect, icon, active, tip)
        };

        if key(ui, Icon::Prev, 38.0, false, "Previous track (F7)") {
            action = Some(Action::Prev);
        }
        let play_tip = if self.playing {
            "Pause (Space / F8)"
        } else {
            "Play or resume (Space / F8)"
        };
        if key(
            ui,
            if self.playing {
                Icon::Pause
            } else {
                Icon::Play
            },
            46.0,
            self.playing,
            play_tip,
        ) {
            action = Some(Action::Toggle);
        }
        if key(ui, Icon::Stop, 38.0, false, "Stop playback") {
            action = Some(Action::Stop);
        }
        if key(ui, Icon::Next, 38.0, false, "Next track (F9)") {
            action = Some(Action::Next);
        }
        action
    }

    /// Shuffle and repeat toggles on the right side of the transport bar.
    pub(super) fn draw_mode_toggles(&mut self, ui: &mut egui::Ui, inner: Rect) {
        let repeat_width = 46.0;
        let shuffle_width = 34.0;
        let repeat_rect = Rect::from_min_size(
            egui::pos2(inner.right() - repeat_width, inner.top()),
            Vec2::new(repeat_width, inner.height()),
        );
        let shuffle_rect = Rect::from_min_size(
            egui::pos2(repeat_rect.left() - 4.0 - shuffle_width, inner.top()),
            Vec2::new(shuffle_width, inner.height()),
        );

        let shuffle_tip = if self.shuffle {
            "Shuffle: ON (click to turn off)"
        } else {
            "Shuffle: OFF (click to turn on)"
        };
        if small_toggle(ui, shuffle_rect, "SHUF", self.shuffle, shuffle_tip) {
            self.shuffle = !self.shuffle;
        }

        let (repeat_label, repeat_tip) = match self.repeat {
            RepeatMode::Off => ("OFF", "Repeat: OFF (click for Repeat all)"),
            RepeatMode::Playlist => ("ALL", "Repeat: ALL (click for Repeat one)"),
            RepeatMode::Track => ("ONE", "Repeat: ONE (click to turn off)"),
        };
        if small_toggle(
            ui,
            repeat_rect,
            repeat_label,
            self.repeat != RepeatMode::Off,
            repeat_tip,
        ) {
            self.repeat = self.repeat.next();
        }
    }
}
