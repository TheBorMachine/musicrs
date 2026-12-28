use super::*;
use ym_api::Track;

impl App {
    pub(crate) fn draw_list(&mut self, ui: &mut egui::Ui) {
        let height = ui.available_height();
        let width = ui.available_width();
        let (rect, _) = ui.allocate_exact_size(Vec2::new(width, height.max(80.0)), Sense::hover());
        bevel(ui.painter(), rect, PANEL_DARK, false);

        let inner = rect.shrink(4.0);
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(inner).id_salt("list"));
        child.set_clip_rect(inner);

        let header_rect = |ui: &mut egui::Ui| {
            let width = ui.available_width();
            let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 18.0), Sense::hover());
            rect
        };

        if self.searching {
            let header = header_rect(&mut child);
            section_header(&mut child, header, "SEARCHING...");
            empty_hint(&mut child, "PLEASE WAIT");
            return;
        }

        let title = if self.list_title.is_empty() {
            String::from("TRACK LIST")
        } else {
            self.list_title.clone()
        };
        let header = header_rect(&mut child);
        section_header(&mut child, header, &shorten(&title, 34));

        let scroll_height = child.available_height();
        let mut clicked: Option<usize> = None;
        egui::ScrollArea::vertical()
            .id_salt("tracks_scroll")
            .auto_shrink([false, false])
            .max_height(scroll_height)
            .show(&mut child, |ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                for (index, track) in self.list.iter().enumerate() {
                    let (row_rect, row_clicked) = draw_track_row(
                        ui,
                        index,
                        track,
                        &self.selection,
                        &self.current,
                        self.playing,
                    );
                    if self.scroll_to_selection == Some(index) {
                        ui.scroll_to_rect(row_rect, Some(egui::Align::Center));
                    }
                    if row_clicked {
                        clicked = Some(index);
                    }
                }
                if self.list.is_empty() {
                    self.draw_empty_state(ui);
                }
            });
        self.scroll_to_selection = None;

        if let Some(index) = clicked {
            self.play_index(index);
        }
    }

    fn draw_empty_state(&mut self, ui: &mut egui::Ui) {
        if self.library_loading {
            empty_hint(ui, "LOADING LIBRARY...");
            return;
        }
        if self.client.token().is_none() {
            empty_hint(ui, "SIGN IN TO LOAD YOUR LIBRARY");
            ui.add_space(6.0);
            let pos = egui::pos2(ui.min_rect().left() + 8.0, ui.min_rect().top() + 4.0);
            let rect = Rect::from_min_size(pos, Vec2::new(92.0, 22.0));
            if small_chip(ui, rect, "SIGN IN", false, "Sign in to Yandex Music") {
                self.start_sign_in();
            }
            ui.add_space(6.0);
            empty_hint(ui, "SEARCH WORKS WITHOUT SIGNING IN");
            return;
        }
        if matches!(self.node, Node::SearchTracks | Node::SearchEpisodes) {
            if let Some(results) = &self.search_results {
                empty_hint(
                    ui,
                    &format!("NO RESULTS FOR {}", shorten(&results.query, 28)),
                );
                ui.add_space(4.0);
                empty_hint(ui, "TRY ANOTHER WORD OR PRESS MORE");
                return;
            }
        }
        empty_hint(ui, "NOTHING LOADED YET");
        ui.add_space(4.0);
        empty_hint(ui, "PICK A FOLDER ABOVE OR SEARCH FOR MUSIC");
    }
}

/// One track row: number, play marker for the active track, artist/title, duration.
/// Returns (row rect, clicked).
fn draw_track_row(
    ui: &mut egui::Ui,
    index: usize,
    track: &Track,
    selection: &Option<usize>,
    current: &Option<Track>,
    playing: bool,
) -> (Rect, bool) {
    let selected = *selection == Some(index);
    let is_current = current
        .as_ref()
        .map(|current| current.id == track.id)
        .unwrap_or(false);
    let (rect, response) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), 21.0), Sense::click());
    if selected {
        ui.painter().rect_filled(rect, 0.0, ROW_SELECTED);
    } else if is_current {
        ui.painter().rect_filled(rect, 0.0, ROW_CURRENT);
    } else if response.hovered() {
        ui.painter().rect_filled(rect, 0.0, ROW_HOVER);
    }

    let painter = ui.painter();
    let color = if is_current {
        AMBER
    } else if selected {
        GREEN
    } else if response.hovered() {
        Color32::WHITE
    } else {
        TEXT
    };
    painter.text(
        egui::pos2(rect.left() + 4.0, rect.center().y),
        Align2::LEFT_CENTER,
        format!("{:>2}", index + 1),
        FontId::monospace(10.0),
        GREEN_DIM,
    );
    let marker = egui::pos2(rect.left() + 25.0, rect.center().y);
    if is_current {
        if playing {
            painter.rect_filled(
                Rect::from_center_size(marker - Vec2::new(1.2, 0.0), Vec2::new(1.6, 7.0)),
                0.0,
                AMBER,
            );
            painter.rect_filled(
                Rect::from_center_size(marker + Vec2::new(1.2, 0.0), Vec2::new(1.6, 7.0)),
                0.0,
                AMBER,
            );
        } else {
            filled_triangle(painter, marker, 3.5, AMBER);
        }
    } else if response.hovered() {
        filled_triangle(painter, marker, 3.5, GREEN_DIM);
    }

    let line = format!("{} – {}", track.artists_line(), track.title);
    let title_clip = Rect::from_min_max(
        egui::pos2(rect.left() + 33.0, rect.top()),
        egui::pos2(rect.right() - 46.0, rect.bottom()),
    );
    painter.with_clip_rect(title_clip).text(
        egui::pos2(rect.left() + 33.0, rect.center().y),
        Align2::LEFT_CENTER,
        line,
        FontId::proportional(12.0),
        color,
    );
    painter.text(
        egui::pos2(rect.right() - 5.0, rect.center().y),
        Align2::RIGHT_CENTER,
        track.duration().map(format_time).unwrap_or_default(),
        FontId::monospace(10.0),
        TEXT_DIM,
    );

    let response = if response.hovered() {
        response.on_hover_text(format!("Play {} – {}", track.artists_line(), track.title))
    } else {
        response
    };
    (rect, response.clicked())
}
