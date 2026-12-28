use super::*;

impl App {
    pub(crate) fn draw_volume(&mut self, ui: &mut egui::Ui) {
        let width = ui.available_width();
        let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 22.0), Sense::hover());
        draw_volume_label(ui, rect);
        if let Some(volume) = draw_volume_slider(ui, rect, self.volume) {
            self.volume = volume;
            if let Some(audio) = &self.audio {
                audio.set_volume(volume);
            }
        }
        draw_volume_readout(ui, rect, self.volume, self.list.len());
    }
}

fn draw_volume_label(ui: &mut egui::Ui, rect: Rect) {
    ui.painter().text(
        egui::pos2(rect.left() + 4.0, rect.center().y),
        Align2::LEFT_CENTER,
        "VOL",
        FontId::monospace(10.0),
        TEXT_DIM,
    );
}

/// Draggable volume slider. Returns the new value while being dragged.
fn draw_volume_slider(ui: &mut egui::Ui, rect: Rect, volume: f32) -> Option<f32> {
    let painter = ui.painter();
    let track = Rect::from_min_max(
        egui::pos2(rect.left() + 34.0, rect.center().y - 4.0),
        egui::pos2(rect.left() + 190.0, rect.center().y + 4.0),
    );
    bevel(painter, track, PANEL_DARK, false);
    let filled = Rect::from_min_max(
        track.min,
        egui::pos2(track.left() + track.width() * volume, track.bottom()),
    );
    painter.rect_filled(filled, 0.0, GREEN_DIM);
    let thumb = Rect::from_center_size(
        egui::pos2(track.left() + track.width() * volume, track.center().y),
        Vec2::new(7.0, 12.0),
    );
    bevel(painter, thumb, Color32::from_rgb(0xB8, 0xBC, 0xC4), true);

    let response = ui.interact(
        track.expand2(Vec2::new(0.0, 5.0)),
        ui.id().with("volume"),
        Sense::click_and_drag(),
    );
    if response.dragged() || response.clicked() {
        return ui
            .input(|input| input.pointer.interact_pos())
            .map(|pointer| ((pointer.x - track.left()) / track.width()).clamp(0.0, 1.0));
    }
    None
}

fn draw_volume_readout(ui: &mut egui::Ui, rect: Rect, volume: f32, track_count: usize) {
    ui.painter().text(
        egui::pos2(rect.left() + 200.0, rect.center().y),
        Align2::LEFT_CENTER,
        format!("{:>3}%", (volume * 100.0) as u32),
        FontId::monospace(10.0),
        TEXT_DIM,
    );

    // List counter on the right.
    ui.painter().text(
        egui::pos2(rect.right() - 4.0, rect.center().y),
        Align2::RIGHT_CENTER,
        format!("{:>5} TRACKS", track_count),
        FontId::monospace(10.0),
        TEXT_DIM,
    );
}
