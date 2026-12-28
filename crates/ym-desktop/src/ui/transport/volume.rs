use super::*;

impl App {
    pub(crate) fn draw_volume(&mut self, ui: &mut egui::Ui) {
        let width = ui.available_width();
        let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 24.0), Sense::hover());
        let button = Rect::from_min_size(
            egui::pos2(rect.left() + 2.0, rect.center().y - 9.0),
            Vec2::new(24.0, 18.0),
        );
        let muted = self.volume <= 0.0;
        let tip = if muted { "Unmute (M)" } else { "Mute (M)" };
        if icon_button(
            ui,
            button,
            if muted { Icon::Muted } else { Icon::Speaker },
            false,
            tip,
        ) {
            self.toggle_mute();
        }
        if let Some(volume) = draw_volume_slider(ui, rect, self.volume) {
            self.set_volume(volume);
        }
        draw_volume_readout(ui, rect, self.volume, self.list.len());
    }
}

/// Draggable volume slider. Returns the new value while being dragged.
fn draw_volume_slider(ui: &mut egui::Ui, rect: Rect, volume: f32) -> Option<f32> {
    let painter = ui.painter();
    let track = Rect::from_min_max(
        egui::pos2(rect.left() + 34.0, rect.center().y - 4.0),
        egui::pos2(rect.right() - 114.0, rect.center().y + 4.0),
    );
    if track.width() < 20.0 {
        return None;
    }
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
    let response = response.on_hover_text("Volume (Up / Down arrows)");
    if response.dragged() || response.clicked() {
        return ui
            .input(|input| input.pointer.interact_pos())
            .map(|pointer| ((pointer.x - track.left()) / track.width()).clamp(0.0, 1.0));
    }
    None
}

fn draw_volume_readout(ui: &mut egui::Ui, rect: Rect, volume: f32, track_count: usize) {
    ui.painter().text(
        egui::pos2(rect.right() - 108.0, rect.center().y),
        Align2::LEFT_CENTER,
        format!("{:>3}%", (volume * 100.0) as u32),
        FontId::monospace(10.0),
        if volume > 0.0 { GREEN } else { TEXT_DIM },
    );

    // List counter on the right.
    let response = ui.interact(
        Rect::from_min_max(
            egui::pos2(rect.right() - 68.0, rect.top()),
            rect.right_bottom(),
        ),
        ui.id().with("track_count"),
        Sense::hover(),
    );
    response.on_hover_text("Tracks in the current list");
    ui.painter().text(
        egui::pos2(rect.right() - 4.0, rect.center().y),
        Align2::RIGHT_CENTER,
        format!("{:>5} TRACKS", track_count),
        FontId::monospace(10.0),
        TEXT_DIM,
    );
}
