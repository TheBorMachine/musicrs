use super::*;

impl App {
    pub(crate) fn draw_find(&mut self, ui: &mut egui::Ui) {
        let width = ui.available_width();
        let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 28.0), Sense::hover());
        bevel(ui.painter(), rect, PANEL, true);
        let inner = rect.shrink(4.0);
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(inner).id_salt("find"));
        child.set_clip_rect(inner);
        child.horizontal(|ui| {
            ui.label(RichText::new("FIND").monospace().color(TEXT_DIM).size(9.0));
            let field_width = (inner.width() - 76.0).max(30.0);
            let (field_rect, _) = ui.allocate_exact_size(
                Vec2::new(field_width, ui.available_height().max(16.0)),
                Sense::hover(),
            );
            bevel(ui.painter(), field_rect, PANEL_DARK, false);
            let mut field_ui = ui.new_child(
                egui::UiBuilder::new()
                    .max_rect(field_rect.shrink(3.0))
                    .id_salt("find_field"),
            );
            field_ui.set_clip_rect(field_rect.shrink(3.0));
            let edit = TextEdit::singleline(&mut self.search)
                .font(FontId::monospace(11.0))
                .text_color(GREEN)
                .background_color(Color32::TRANSPARENT)
                .frame(false)
                .margin(egui::Margin::symmetric(2, 1))
                .vertical_align(egui::Align::Center)
                .horizontal_align(egui::Align::Min)
                .desired_width(field_width - 6.0);
            let response = field_ui.add(edit);
            let submitted =
                response.lost_focus() && ui.input(|input| input.key_pressed(egui::Key::Enter));
            let (go_rect, go_response) = ui.allocate_exact_size(
                Vec2::new(32.0, ui.available_height().max(16.0)),
                Sense::click(),
            );
            let pressed = go_response.is_pointer_button_down_on();
            bevel(ui.painter(), go_rect, PANEL, !pressed);
            ui.painter().text(
                go_rect.center(),
                Align2::CENTER_CENTER,
                "GO",
                FontId::monospace(9.0),
                if go_response.hovered() {
                    Color32::WHITE
                } else {
                    TEXT
                },
            );
            let go = go_response.clicked();

            let (kind_rect, kind_response) = ui.allocate_exact_size(
                Vec2::new(54.0, ui.available_height().max(16.0)),
                Sense::click(),
            );
            let kind_pressed = kind_response.is_pointer_button_down_on();
            bevel(ui.painter(), kind_rect, PANEL, !kind_pressed);
            ui.painter().text(
                kind_rect.center(),
                Align2::CENTER_CENTER,
                self.search_kind.as_str().to_uppercase(),
                FontId::monospace(8.0),
                if kind_response.hovered() { Color32::WHITE } else { TEXT },
            );
            if kind_response.clicked() {
                self.search_kind = match self.search_kind {
                    ym_api::SearchType::Track => ym_api::SearchType::Album,
                    ym_api::SearchType::Album => ym_api::SearchType::Artist,
                    ym_api::SearchType::Artist => ym_api::SearchType::All,
                    _ => ym_api::SearchType::Track,
                };
            }

            if (submitted || go) && !self.search.trim().is_empty() && !self.searching {
                self.searching = true;
                let text = self.search.trim().to_string();
                self.run_search(text);
            }
        });
    }
}
