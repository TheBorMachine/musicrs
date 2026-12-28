use super::*;

impl App {
    pub(super) fn draw_artists_section(&mut self, ui: &mut egui::Ui, select: &mut Option<Node>) {
        let label = if self.artists.is_empty() {
            String::from("ARTISTS")
        } else {
            format!("ARTISTS ({})", self.artists.len())
        };
        let (clicked, twist) = tree_row(
            ui,
            0,
            &label,
            false,
            Some(self.open_artists),
            "Open or close liked artists",
        );
        if twist || clicked {
            self.open_artists = !self.open_artists;
        }
        if !self.open_artists {
            return;
        }

        for artist in &self.artists {
            let artist_id = artist
                .id
                .as_ref()
                .map(|id| id.to_string())
                .unwrap_or_default();
            let selected = matches!(
                &self.node,
                Node::Artist { id, .. } if *id == artist_id
            );
            let (clicked, _) = tree_row(
                ui,
                1,
                &shorten(&artist.name, 18),
                selected,
                None,
                "Show tracks by this artist",
            );
            if clicked {
                *select = Some(Node::Artist {
                    id: artist_id,
                    name: artist.name.clone(),
                });
            }
        }
        if self.artists.is_empty() {
            empty_hint(ui, "NO ARTISTS");
        }
    }
}
