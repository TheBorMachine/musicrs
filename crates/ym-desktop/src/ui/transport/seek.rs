use super::*;

impl App {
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
        // A plain click never produces `drag_stopped`, so commit on click too.
        if (response.drag_stopped() || response.clicked()) && total > 0.0 {
            if let (Some(value), Some(audio)) = (self.seek_drag, &self.audio) {
                audio.seek(Duration::from_secs_f32(value * total));
            }
            self.seek_drag = None;
        }
    }
}
