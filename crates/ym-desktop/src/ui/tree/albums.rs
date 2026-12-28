use super::*;

impl App {
    pub(super) fn draw_albums_section(&mut self, ui: &mut egui::Ui, select: &mut Option<Node>) {
        let label = if self.albums.is_empty() {
            String::from("ALBUMS")
        } else {
            format!("ALBUMS ({})", self.albums.len())
        };
        let (clicked, twist) = tree_row(
            ui,
            0,
            &label,
            false,
            Some(self.open_albums),
            "Open or close liked albums",
        );
        if twist || clicked {
            self.open_albums = !self.open_albums;
        }
        if !self.open_albums {
            return;
        }

        for album in &self.albums {
            let selected = matches!(
                &self.node,
                Node::Album { id, .. } if *id == album.id.to_string()
            );
            let label = format!(
                "{} ({})",
                shorten(&album.title, 16),
                album.track_count.unwrap_or(0)
            );
            let (clicked, _) = tree_row(ui, 1, &label, selected, None, "Open album");
            if clicked {
                *select = Some(Node::Album {
                    id: album.id.to_string(),
                    title: album.title.clone(),
                });
            }
        }
        if self.albums.is_empty() {
            empty_hint(ui, "NO ALBUMS");
        }
    }
}
