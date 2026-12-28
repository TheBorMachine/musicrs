use super::*;

impl App {
    pub(crate) fn draw_seek(&mut self, ui: &mut egui::Ui) {
        let width = ui.available_width();
        let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 22.0), Sense::hover());
        let track = Rect::from_min_max(
            egui::pos2(rect.left() + 46.0, rect.center().y - 4.0),
            egui::pos2(rect.right() - 46.0, rect.center().y + 4.0),
        );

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

        let response = ui.interact(
            track.expand2(Vec2::new(0.0, 5.0)),
            ui.id().with("seek"),
            Sense::click_and_drag(),
        );
        bevel(
            ui.painter(),
            track,
            if response.hovered() {
                Color32::from_rgb(0x1E, 0x22, 0x1A)
            } else {
                PANEL_DARK
            },
            false,
        );

        let filled = Rect::from_min_max(
            track.min,
            egui::pos2(track.left() + track.width() * fraction, track.bottom()),
        );
        ui.painter().rect_filled(
            filled,
            0.0,
            if response.hovered() { GREEN } else { GREEN_DIM },
        );

        let thumb_x = track.left() + track.width() * fraction;
        let thumb =
            Rect::from_center_size(egui::pos2(thumb_x, track.center().y), Vec2::new(9.0, 13.0));
        bevel(
            ui.painter(),
            thumb,
            if response.hovered() {
                Color32::from_rgb(0xD8, 0xDC, 0xE4)
            } else {
                Color32::from_rgb(0xB8, 0xBC, 0xC4)
            },
            true,
        );
        let response = response.on_hover_text(if total > 0.0 {
            "Click or drag to seek"
        } else {
            "No track loaded"
        });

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

        let shown = self.seek_drag.unwrap_or(fraction);
        let painter = ui.painter();
        let time_text = |seconds: f32| {
            if total > 0.0 {
                format_time(Duration::from_secs_f32(seconds))
            } else {
                String::from("--:--")
            }
        };
        painter.text(
            egui::pos2(rect.left() + 4.0, rect.center().y),
            Align2::LEFT_CENTER,
            time_text(shown * total),
            FontId::monospace(10.0),
            GREEN,
        );
        painter.text(
            egui::pos2(rect.right() - 4.0, rect.center().y),
            Align2::RIGHT_CENTER,
            time_text(total),
            FontId::monospace(10.0),
            TEXT_DIM,
        );
    }
}
