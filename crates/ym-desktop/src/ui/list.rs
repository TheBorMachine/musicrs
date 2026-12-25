use super::*;

impl App {
    pub(crate) fn draw_list(&mut self, ui: &mut egui::Ui) {
        let height = ui.available_height();
        let width = ui.available_width();
        let (rect, _) = ui.allocate_exact_size(Vec2::new(width, height.max(80.0)), Sense::hover());
        bevel(ui.painter(), rect, PANEL_DARK, false);

        let inner = rect.shrink(4.0);
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(inner).id_salt("list"));
        child.set_clip_rect(inner);

        if self.searching {
            empty_hint(&mut child, "SEARCHING...");
        } else {
            self.draw_tracks(&mut child);
        }
    }

    pub(crate) fn draw_tracks(&mut self, ui: &mut egui::Ui) {
        let mut action: Option<Action> = None;
        if !self.list_title.is_empty() {
            let header = shorten(&self.list_title, 34);
            let (rect, _) =
                ui.allocate_exact_size(Vec2::new(ui.available_width(), 16.0), Sense::hover());
            ui.painter()
                .rect_filled(rect, 0.0, Color32::from_rgb(0x1B, 0x24, 0x1B));
            ui.painter().text(
                egui::pos2(rect.left() + 4.0, rect.center().y),
                Align2::LEFT_CENTER,
                shorten(&header, 46),
                FontId::monospace(10.0),
                GREEN,
            );
        }

        let scroll_height = ui.available_height();
        egui::ScrollArea::vertical()
            .id_salt("tracks_scroll")
            .auto_shrink([false, false])
            .max_height(scroll_height)
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                for (index, track) in self.list.iter().enumerate() {
                    let selected = self.selection == Some(index);
                    let is_current = self
                        .current
                        .as_ref()
                        .map(|current| current.id == track.id)
                        .unwrap_or(false);
                    let (rect, response) = ui
                        .allocate_exact_size(Vec2::new(ui.available_width(), 19.0), Sense::click());
                    if selected {
                        ui.painter()
                            .rect_filled(rect, 0.0, Color32::from_rgb(0x2A, 0x3D, 0x2A));
                    } else if response.hovered() {
                        ui.painter()
                            .rect_filled(rect, 0.0, Color32::from_rgb(0x1E, 0x22, 0x1E));
                    }
                    let color = if is_current { AMBER } else { TEXT };
                    let painter = ui.painter();
                    painter.text(
                        egui::pos2(rect.left() + 4.0, rect.center().y),
                        Align2::LEFT_CENTER,
                        format!("{:>3}", index + 1),
                        FontId::monospace(10.0),
                        GREEN_DIM,
                    );
                    let line = format!("{} – {}", track.artists_line(), track.title);
                    let title_clip = Rect::from_min_max(
                        egui::pos2(rect.left() + 32.0, rect.top()),
                        egui::pos2(rect.right() - 46.0, rect.bottom()),
                    );
                    ui.painter().with_clip_rect(title_clip).text(
                        egui::pos2(rect.left() + 32.0, rect.center().y),
                        Align2::LEFT_CENTER,
                        line,
                        FontId::proportional(12.0),
                        color,
                    );
                    painter.text(
                        egui::pos2(rect.right() - 4.0, rect.center().y),
                        Align2::RIGHT_CENTER,
                        track.duration().map(format_time).unwrap_or_default(),
                        FontId::monospace(10.0),
                        TEXT_DIM,
                    );
                    if response.clicked() {
                        self.selection = Some(index);
                    }
                    if response.double_clicked() {
                        action = Some(Action::Play(index));
                    }
                }
                if self.list.is_empty() {
                    empty_hint(ui, "NOTHING LOADED YET");
                }
            });

        if let Some(Action::Play(index)) = action {
            self.play_index(index);
        }
    }
}
