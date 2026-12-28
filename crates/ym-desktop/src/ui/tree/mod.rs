use super::*;

mod albums;
mod artists;
mod favourite;
mod podcasts;
mod search;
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

                self.draw_search_section(ui, &mut select);

                if self.library_loading {
                    empty_hint(ui, "LOADING LIBRARY...");
                } else {
                    self.draw_wave_section(ui, &mut select);
                    self.draw_favourite_section(ui, &mut select);
                    self.draw_albums_section(ui, &mut select);
                    self.draw_artists_section(ui, &mut select);
                    self.draw_podcasts_section(ui, &mut select);
                }
            });

        if let Some(node) = select {
            self.select_node(node);
        }
    }

    fn tree_panel_height(&self) -> f32 {
        let mut rows = if self.library_loading {
            1
        } else {
            self.library_tree_rows()
        };
        if let Some(results) = &self.search_results {
            rows += search_tree_rows(results);
        }
        (34.0 + rows as f32 * 19.0).clamp(110.0, 340.0)
    }

    fn library_tree_rows(&self) -> usize {
        let mut rows = 2;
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
        rows
    }
}

fn search_tree_rows(results: &SearchResults) -> usize {
    if !results.open {
        return 1;
    }
    let mut rows = 7; // root, TRACKS, EPISODES and four entity group headers
    if results.open_artists {
        rows += results.artists.len();
    }
    if results.open_albums {
        rows += results.albums.len();
    }
    if results.open_playlists {
        rows += results.playlists.len();
    }
    if results.open_podcasts {
        rows += results.podcasts.len();
    }
    rows
}
