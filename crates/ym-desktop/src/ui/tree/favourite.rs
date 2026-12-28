use super::*;

impl App {
    pub(super) fn draw_favourite_section(&mut self, ui: &mut egui::Ui, select: &mut Option<Node>) {
        let (clicked, twist) = tree_row(
            ui,
            0,
            "FAVOURITE",
            false,
            Some(self.open_favourite),
            "Open or close the FAVOURITE folder",
        );
        if twist || clicked {
            self.open_favourite = !self.open_favourite;
        }
        if !self.open_favourite {
            return;
        }

        let liked_label = if self.liked.is_empty() {
            String::from("LIKED TRACKS")
        } else {
            format!("LIKED TRACKS ({})", self.liked.len())
        };
        let (clicked, _) = tree_row(
            ui,
            1,
            &liked_label,
            self.node == Node::Liked,
            None,
            "Show your liked tracks",
        );
        if clicked {
            *select = Some(Node::Liked);
        }

        let lists_label = if self.playlists.is_empty() {
            String::from("PLAYLISTS")
        } else {
            format!("PLAYLISTS ({})", self.playlists.len())
        };
        let (clicked, twist) = tree_row(
            ui,
            1,
            &lists_label,
            false,
            Some(self.open_playlists),
            "Open or close your playlists",
        );
        if twist || clicked {
            self.open_playlists = !self.open_playlists;
        }
        if self.open_playlists {
            self.draw_playlist_rows(ui, select);
        }
    }

    fn draw_playlist_rows(&mut self, ui: &mut egui::Ui, select: &mut Option<Node>) {
        for playlist in &self.playlists {
            let kind = playlist
                .kind
                .as_ref()
                .map(|kind| kind.to_string())
                .unwrap_or_default();
            let selected = matches!(
                &self.node,
                Node::Playlist { kind: node_kind, .. } if *node_kind == kind
            );
            let label = format!(
                "{} ({})",
                shorten(&playlist.title, 16),
                playlist.track_count.unwrap_or(0)
            );
            let (clicked, _) = tree_row(ui, 2, &label, selected, None, "Open playlist");
            if clicked {
                *select = Some(Node::Playlist {
                    kind,
                    title: playlist.title.clone(),
                });
            }
        }
    }
}
