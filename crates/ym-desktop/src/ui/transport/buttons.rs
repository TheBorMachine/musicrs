use super::*;

impl App {
    /// Prev / Play / Pause / Stop / Next / Eject row.
    pub(super) fn draw_transport_buttons(&self, ui: &mut egui::Ui, inner: Rect) -> Option<Action> {
        let mut action = None;
        let mut x = inner.left();
        let size = Vec2::new(38.0, inner.height());
        for icon in [
            Icon::Prev,
            Icon::Play,
            Icon::Pause,
            Icon::Stop,
            Icon::Next,
            Icon::Eject,
        ] {
            let button_rect = Rect::from_min_size(egui::pos2(x, inner.top()), size);
            let active = matches!(icon, Icon::Play) && self.playing;
            if icon_button(ui, button_rect, icon, active) {
                action = Some(match icon {
                    Icon::Prev => Action::Prev,
                    Icon::Play => Action::Toggle,
                    Icon::Pause => Action::Toggle,
                    Icon::Stop => Action::Stop,
                    Icon::Next => Action::Next,
                    Icon::Eject => Action::Play(0),
                });
            }
            x += size.x + 4.0;
        }
        action
    }

    /// Shuffle and repeat toggles on the right side of the transport bar.
    pub(super) fn draw_mode_toggles(&mut self, ui: &mut egui::Ui, inner: Rect) {
        let mut toggle_rect = Rect::from_min_size(
            egui::pos2(inner.right() - 60.0, inner.top()),
            Vec2::new(28.0, inner.height()),
        );
        if small_toggle(ui, toggle_rect, "SHUF", self.shuffle) {
            self.shuffle = !self.shuffle;
        }
        toggle_rect = toggle_rect.translate(Vec2::new(32.0, 0.0));
        let repeat_label = match self.repeat {
            RepeatMode::Off => "REP",
            RepeatMode::Playlist => "REPA",
            RepeatMode::Track => "REP1",
        };
        if small_toggle(
            ui,
            toggle_rect,
            repeat_label,
            self.repeat != RepeatMode::Off,
        ) {
            self.repeat = self.repeat.next();
        }
    }
}
