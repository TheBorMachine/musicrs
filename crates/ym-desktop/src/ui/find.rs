use super::*;
use ym_api::SearchType;

impl App {
    pub(crate) fn draw_find(&mut self, ui: &mut egui::Ui) {
        let width = ui.available_width();
        let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 28.0), Sense::hover());
        bevel(ui.painter(), rect, PANEL, true);
        let inner = rect.shrink(4.0);
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(inner).id_salt("find"));
        child.set_clip_rect(inner);

        let (submitted, go, cycle_kind) = child
            .horizontal(|ui| {
                ui.label(RichText::new("FIND").monospace().color(TEXT_DIM).size(9.0));
                let field_width = (inner.width() - 76.0).max(30.0);
                let submitted = draw_search_field(ui, &mut self.search, field_width);
                let go = draw_go_button(ui);
                let cycle_kind = draw_kind_button(ui, self.search_kind);
                (submitted, go, cycle_kind)
            })
            .inner;

        if cycle_kind {
            self.search_kind = next_search_kind(self.search_kind);
        }
        if (submitted || go) && !self.search.trim().is_empty() && !self.searching {
            self.searching = true;
            let text = self.search.trim().to_string();
            self.run_search(text);
        }
    }
}

/// Beveled single-line search input. Returns true when Enter was pressed.
fn draw_search_field(ui: &mut egui::Ui, search: &mut String, field_width: f32) -> bool {
    let (field_rect, _) = ui.allocate_exact_size(
        Vec2::new(field_width, ui.available_height().max(16.0)),
        Sense::hover(),
    );
    bevel(ui.painter(), field_rect, PANEL_DARK, false);
    let inner = field_rect.shrink(3.0);
    let mut field_ui = ui.new_child(egui::UiBuilder::new().max_rect(inner).id_salt("find_field"));
    field_ui.set_clip_rect(inner);
    let edit = TextEdit::singleline(search)
        .font(FontId::monospace(11.0))
        .text_color(GREEN)
        .background_color(Color32::TRANSPARENT)
        .frame(false)
        .margin(egui::Margin::symmetric(2, 1))
        .vertical_align(egui::Align::Center)
        .horizontal_align(egui::Align::Min)
        .desired_width(field_width - 6.0);
    let response = field_ui.add(edit);
    response.lost_focus() && ui.input(|input| input.key_pressed(egui::Key::Enter))
}

fn draw_go_button(ui: &mut egui::Ui) -> bool {
    let (rect, response) = ui.allocate_exact_size(
        Vec2::new(32.0, ui.available_height().max(16.0)),
        Sense::click(),
    );
    let pressed = response.is_pointer_button_down_on();
    bevel(ui.painter(), rect, PANEL, !pressed);
    ui.painter().text(
        rect.center(),
        Align2::CENTER_CENTER,
        "GO",
        FontId::monospace(9.0),
        if response.hovered() {
            Color32::WHITE
        } else {
            TEXT
        },
    );
    response.clicked()
}

fn draw_kind_button(ui: &mut egui::Ui, kind: SearchType) -> bool {
    let (rect, response) = ui.allocate_exact_size(
        Vec2::new(54.0, ui.available_height().max(16.0)),
        Sense::click(),
    );
    let pressed = response.is_pointer_button_down_on();
    bevel(ui.painter(), rect, PANEL, !pressed);
    ui.painter().text(
        rect.center(),
        Align2::CENTER_CENTER,
        kind.as_str().to_uppercase(),
        FontId::monospace(8.0),
        if response.hovered() {
            Color32::WHITE
        } else {
            TEXT
        },
    );
    response.clicked()
}

fn next_search_kind(kind: SearchType) -> SearchType {
    match kind {
        SearchType::Track => SearchType::Album,
        SearchType::Album => SearchType::Artist,
        SearchType::Artist => SearchType::All,
        _ => SearchType::Track,
    }
}
