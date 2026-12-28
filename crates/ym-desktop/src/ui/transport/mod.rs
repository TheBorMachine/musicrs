use super::*;

mod buttons;
mod seek;
mod volume;

impl App {
    pub(crate) fn draw_transport(&mut self, ui: &mut egui::Ui) -> Option<Action> {
        let width = ui.available_width();
        let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 42.0), Sense::hover());
        bevel(ui.painter(), rect, PANEL, true);

        let inner = rect.shrink(6.0);
        let action = self.draw_transport_buttons(ui, inner);
        self.draw_mode_toggles(ui, inner);
        action
    }
}
