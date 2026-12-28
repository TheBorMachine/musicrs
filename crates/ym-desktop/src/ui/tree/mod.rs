use super::*;

mod albums;
mod artists;
mod favourite;
mod podcasts;
mod wave;

impl App {
    pub(crate) fn draw_tree(&mut self, ui: &mut egui::Ui) {
        let width = ui.available_width();
        // The panel grows with the open rows, up to a limit.
        let panel_height = self.tree_panel_height();
        let (rect, _) = ui.allocate_exact_size(Vec2::new(width, panel_height), Sense::hover());
        bevel(ui.painter(), rect, PANEL, true);
        let inner = rect.shrink(5.0);
        ui.painter().text(
            egui::pos2(inner.left() + 2.0, inner.top() + 8.0),
            Align2::LEFT_CENTER,
            "YANDEX MUSIC",
            FontId::monospace(9.0),
            TEXT_DIM,
        );

        let body = Rect::from_min_max(egui::pos2(inner.left(), inner.top() + 16.0), inner.max);
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(body).id_salt("tree"));
        child.set_clip_rect(body);

        let mut select: Option<Node> = None;
        egui::ScrollArea::vertical()
            .id_salt("tree_scroll")
            .auto_shrink([false, false])
            .show(&mut child, |ui| {
                ui.spacing_mut().item_spacing.y = 0.0;

                self.draw_wave_section(ui, &mut select);
                self.draw_favourite_section(ui, &mut select);
                self.draw_albums_section(ui, &mut select);
                self.draw_artists_section(ui, &mut select);
                self.draw_podcasts_section(ui, &mut select);

                if self.liked.is_empty()
                    && self.playlists.is_empty()
                    && self.albums.is_empty()
                    && self.artists.is_empty()
                    && self.podcasts.is_empty()
                {
                    empty_hint(ui, "LOADING LIBRARY...");
                }
            });

        if let Some(node) = select {
            self.select_node(node);
        }
    }

    fn tree_panel_height(&self) -> f32 {
        let mut rows = 2usize;
        if self.open_wave {
            rows += 1;
        }
        if self.open_favourite {
            rows += 2;
            if self.open_playlists {
                rows += self.playlists.len();
            }
        }
        if self.open_albums {
            rows += 1 + self.albums.len();
        } else {
            rows += 1;
        }
        if self.open_artists {
            rows += 1 + self.artists.len();
        } else {
            rows += 1;
        }
        if self.open_podcasts {
            rows += 1 + self.podcasts.len();
        } else {
            rows += 1;
        }
        (34.0 + rows as f32 * 19.0).clamp(110.0, 340.0)
    }
}
