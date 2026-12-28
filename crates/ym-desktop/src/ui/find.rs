use super::*;

impl App {
    pub(crate) fn draw_find(&mut self, ui: &mut egui::Ui) {
        let width = ui.available_width();
        let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 30.0), Sense::hover());
        bevel(ui.painter(), rect, PANEL, true);
        let inner = rect.shrink(4.0);
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(inner).id_salt("find"));
        child.set_clip_rect(inner);

        let (submitted, go, next_page, clear) = child
            .horizontal(|ui| {
                ui.label(RichText::new("FIND").monospace().color(TEXT_DIM).size(9.0));
                let field_width = (inner.width() - 132.0).max(40.0);
                let submitted = draw_search_field(
                    ui,
                    &mut self.search,
                    field_width,
                    self.search_focus_requested,
                );
                let clear = draw_clear_button(ui, !self.search.is_empty());
                let go = draw_go_button(ui);
                let (has_more, loading) = self
                    .search_results
                    .as_ref()
                    .map(|results| (results.has_more, results.loading_more))
                    .unwrap_or((false, false));
                let next_page = draw_next_page_button(ui, has_more, loading);
                (submitted, go, next_page, clear)
            })
            .inner;
        self.search_focus_requested = false;

        if clear {
            self.search.clear();
        }
        if next_page {
            self.load_search_more();
        }
        if (submitted || go) && !self.search.trim().is_empty() && !self.searching {
            self.searching = true;
            let text = self.search.trim().to_string();
            self.run_search(text);
        }
    }
}

/// Beveled single-line search input. Returns true when Enter was pressed.
fn draw_search_field(
    ui: &mut egui::Ui,
    search: &mut String,
    field_width: f32,
    focus_requested: bool,
) -> bool {
    let (field_rect, _) = ui.allocate_exact_size(
        Vec2::new(field_width, ui.available_height().max(16.0)),
        Sense::hover(),
    );
    bevel(ui.painter(), field_rect, PANEL_DARK, false);
    let inner = field_rect.shrink(3.0);
    let mut field_ui = ui.new_child(egui::UiBuilder::new().max_rect(inner).id_salt("find_field"));
    field_ui.set_clip_rect(inner);
    let edit = TextEdit::singleline(search)
        .hint_text("artist or track")
        .font(FontId::monospace(11.0))
        .text_color(GREEN)
        .background_color(Color32::TRANSPARENT)
        .frame(false)
        .margin(egui::Margin::symmetric(2, 1))
        .vertical_align(egui::Align::Center)
        .horizontal_align(egui::Align::Min)
        .desired_width(field_width - 6.0);
    let response = field_ui.add(edit);
    if focus_requested {
        response.request_focus();
    }
    response.lost_focus() && ui.input(|input| input.key_pressed(egui::Key::Enter))
}

fn draw_clear_button(ui: &mut egui::Ui, visible: bool) -> bool {
    let (rect, response) = ui.allocate_exact_size(
        Vec2::new(16.0, ui.available_height().max(16.0)),
        Sense::click(),
    );
    if visible {
        let pressed = response.is_pointer_button_down_on();
        bevel(
            ui.painter(),
            rect,
            if response.hovered() {
                LED_ACTIVE
            } else {
                PANEL
            },
            !pressed,
        );
        ui.painter().text(
            rect.center(),
            Align2::CENTER_CENTER,
            "X",
            FontId::monospace(9.0),
            if response.hovered() { GREEN } else { TEXT_DIM },
        );
        response.on_hover_text("Clear search").clicked()
    } else {
        false
    }
}

fn draw_go_button(ui: &mut egui::Ui) -> bool {
    let (rect, response) = ui.allocate_exact_size(
        Vec2::new(30.0, ui.available_height().max(16.0)),
        Sense::click(),
    );
    let pressed = response.is_pointer_button_down_on();
    bevel(ui.painter(), rect, PANEL, !pressed);
    ui.painter().text(
        rect.center(),
        Align2::CENTER_CENTER,
        "GO",
        FontId::monospace(9.0),
        if response.hovered() { GREEN } else { TEXT },
    );
    response.on_hover_text("Search (Enter)").clicked()
}

/// Beveled "MORE" button that loads the next page of search results.
/// Highlighted green when another page is available, dim otherwise.
fn draw_next_page_button(ui: &mut egui::Ui, has_more: bool, loading: bool) -> bool {
    let (rect, response) = ui.allocate_exact_size(
        Vec2::new(32.0, ui.available_height().max(16.0)),
        Sense::click(),
    );
    let enabled = has_more && !loading;
    let pressed = response.is_pointer_button_down_on();
    bevel(
        ui.painter(),
        rect,
        if enabled && response.hovered() {
            LED_ACTIVE
        } else {
            PANEL
        },
        enabled && !pressed,
    );
    ui.painter().text(
        rect.center(),
        Align2::CENTER_CENTER,
        if loading { "..." } else { "MORE" },
        FontId::monospace(9.0),
        if !enabled {
            TEXT_DIM
        } else if response.hovered() {
            Color32::WHITE
        } else {
            GREEN
        },
    );
    let response = response.on_hover_text(if loading {
        "Loading more results"
    } else if has_more {
        "Load next page of search results"
    } else {
        "No more search pages"
    });
    enabled && response.clicked()
}
