use super::*;

impl App {
    pub(super) fn draw_podcasts_section(&mut self, ui: &mut egui::Ui, select: &mut Option<Node>) {
        let label = if self.podcasts.is_empty() {
            String::from("PODCASTS")
        } else {
            format!("PODCASTS ({})", self.podcasts.len())
        };
        let (clicked, twist) = tree_row(
            ui,
            0,
            &label,
            false,
            Some(self.open_podcasts),
            "Open or close podcasts",
        );
        if twist || clicked {
            self.open_podcasts = !self.open_podcasts;
        }
        if !self.open_podcasts {
            return;
        }

        for album in &self.podcasts {
            let selected = matches!(
                &self.node,
                Node::Podcast { id, .. } if *id == album.id.to_string()
            );
            let label = shorten(&album.title, 18);
            let (clicked, _) = tree_row(ui, 1, &label, selected, None, "Open podcast");
            if clicked {
                *select = Some(Node::Podcast {
                    id: album.id.to_string(),
                    title: album.title.clone(),
                });
            }
        }
        if self.podcasts.is_empty() {
            empty_hint(ui, "NO PODCASTS");
        }
    }
}
