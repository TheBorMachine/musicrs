use super::window_controls::draw_window_controls;
use super::*;

impl App {
    pub(crate) fn draw_header(&mut self, ui: &mut egui::Ui) -> Option<Action> {
        let width = ui.available_width();
        let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 26.0), Sense::hover());
        bevel(ui.painter(), rect, PANEL, true);
        let drag = ui.interact(rect, ui.id().with("titlebar_drag"), Sense::drag());
        if drag.drag_started() {
            ui.ctx().send_viewport_cmd(egui::ViewportCommand::StartDrag);
        }

        // Logo: three chrome blocks, a small nod to old media players.
        // Window controls (square window, no native title bar).
        let title_x = draw_window_controls(ui, rect);
        ui.painter().text(
            egui::pos2(title_x, rect.center().y),
            Align2::LEFT_CENTER,
            "YM DESKTOP",
            FontId::monospace(12.0),
            COLOR_TITLE,
        );
        self.draw_account_area(ui, rect)
    }

    /// Sign in/out chip and the account name on the right edge of the title bar.
    fn draw_account_area(&mut self, ui: &mut egui::Ui, rect: Rect) -> Option<Action> {
        let signed_in = self.client.token().is_some();
        let chip = Rect::from_min_size(
            egui::pos2(rect.right() - 68.0, rect.center().y - 8.0),
            Vec2::new(61.0, 16.0),
        );
        let mut action = None;
        if small_chip(
            ui,
            chip,
            if signed_in { "SIGN OUT" } else { "SIGN IN" },
            signed_in,
        ) {
            action = Some(if signed_in {
                Action::SignOut
            } else {
                Action::SignIn
            });
        }

        let name = if signed_in {
            self.account
                .clone()
                .unwrap_or_else(|| String::from("CONNECTING"))
        } else {
            String::from("OFFLINE")
        };
        ui.painter().text(
            egui::pos2(rect.right() - 74.0, rect.center().y),
            Align2::RIGHT_CENTER,
            shorten(&name, 22),
            FontId::proportional(10.0),
            TEXT_DIM,
        );
        action
    }
}
