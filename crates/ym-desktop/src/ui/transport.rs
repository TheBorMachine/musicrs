use super::*;

impl App {
    pub(crate) fn draw_transport(&mut self, ui: &mut egui::Ui) -> Option<Action> {
        let width = ui.available_width();
        let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 42.0), Sense::hover());
        bevel(ui.painter(), rect, PANEL, true);

        let mut action = None;
        let inner = rect.shrink(6.0);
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

        // Shuffle and repeat toggles.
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

        action
    }

    pub(crate) fn draw_seek(&mut self, ui: &mut egui::Ui) {
        let width = ui.available_width();
        let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 18.0), Sense::hover());
        let track = Rect::from_min_max(
            egui::pos2(rect.left() + 4.0, rect.center().y - 5.0),
            egui::pos2(rect.right() - 4.0, rect.center().y + 5.0),
        );
        bevel(ui.painter(), track, PANEL_DARK, false);

        let total = self
            .current
            .as_ref()
            .and_then(|track| track.duration())
            .map(|duration| duration.as_secs_f32())
            .filter(|seconds| *seconds > 0.5)
            .unwrap_or(0.0);
        let elapsed = match (&self.audio, self.current.is_some(), self.buffering) {
            (Some(audio), true, false) => audio.position().as_secs_f32(),
            _ => 0.0,
        };
        let fraction = self.seek_drag.unwrap_or(if total > 0.0 {
            (elapsed / total).clamp(0.0, 1.0)
        } else {
            0.0
        });

        let filled = Rect::from_min_max(
            track.min,
            egui::pos2(track.left() + track.width() * fraction, track.bottom()),
        );
        ui.painter().rect_filled(filled, 0.0, GREEN_DIM);

        let thumb_x = track.left() + track.width() * fraction;
        let thumb =
            Rect::from_center_size(egui::pos2(thumb_x, track.center().y), Vec2::new(9.0, 13.0));
        bevel(
            ui.painter(),
            thumb,
            Color32::from_rgb(0xB8, 0xBC, 0xC4),
            true,
        );

        let response = ui.interact(
            track.expand2(Vec2::new(0.0, 4.0)),
            ui.id().with("seek"),
            Sense::click_and_drag(),
        );
        if (response.dragged() || response.clicked()) && total > 0.0 {
            if let Some(pointer) = ui.input(|input| input.pointer.interact_pos()) {
                let value = ((pointer.x - track.left()) / track.width()).clamp(0.0, 1.0);
                self.seek_drag = Some(value);
            }
        }
        if response.drag_stopped() {
            if let (Some(value), Some(audio)) = (self.seek_drag, &self.audio) {
                audio.seek(Duration::from_secs_f32(value * total));
            }
            self.seek_drag = None;
        }
    }

    pub(crate) fn draw_volume(&mut self, ui: &mut egui::Ui) {
        let width = ui.available_width();
        let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 22.0), Sense::hover());
        let painter = ui.painter();
        painter.text(
            egui::pos2(rect.left() + 4.0, rect.center().y),
            Align2::LEFT_CENTER,
            "VOL",
            FontId::monospace(10.0),
            TEXT_DIM,
        );

        let track = Rect::from_min_max(
            egui::pos2(rect.left() + 34.0, rect.center().y - 4.0),
            egui::pos2(rect.left() + 190.0, rect.center().y + 4.0),
        );
        bevel(painter, track, PANEL_DARK, false);
        let filled = Rect::from_min_max(
            track.min,
            egui::pos2(track.left() + track.width() * self.volume, track.bottom()),
        );
        painter.rect_filled(filled, 0.0, GREEN_DIM);
        let thumb = Rect::from_center_size(
            egui::pos2(track.left() + track.width() * self.volume, track.center().y),
            Vec2::new(7.0, 12.0),
        );
        bevel(painter, thumb, Color32::from_rgb(0xB8, 0xBC, 0xC4), true);

        let response = ui.interact(
            track.expand2(Vec2::new(0.0, 5.0)),
            ui.id().with("volume"),
            Sense::click_and_drag(),
        );
        if response.dragged() || response.clicked() {
            if let Some(pointer) = ui.input(|input| input.pointer.interact_pos()) {
                self.volume = ((pointer.x - track.left()) / track.width()).clamp(0.0, 1.0);
                if let Some(audio) = &self.audio {
                    audio.set_volume(self.volume);
                }
            }
        }

        ui.painter().text(
            egui::pos2(rect.left() + 200.0, rect.center().y),
            Align2::LEFT_CENTER,
            format!("{:>3}%", (self.volume * 100.0) as u32),
            FontId::monospace(10.0),
            TEXT_DIM,
        );

        // List counter on the right.
        ui.painter().text(
            egui::pos2(rect.right() - 4.0, rect.center().y),
            Align2::RIGHT_CENTER,
            format!("{:>5} TRACKS", self.list.len()),
            FontId::monospace(10.0),
            TEXT_DIM,
        );
    }

}
