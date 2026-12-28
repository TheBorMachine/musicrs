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
        let label = if signed_in { "SIGN OUT" } else { "SIGN IN" };
        let chip_width = 64.0;
        let chip = Rect::from_min_size(
            egui::pos2(rect.right() - 4.0 - chip_width, rect.center().y - 8.0),
            Vec2::new(chip_width, 16.0),
        );
        let tip = if signed_in {
            "Sign out and clear the saved token"
        } else {
            "Sign in to Yandex Music"
        };
        let mut action = None;
        if small_chip(ui, chip, label, signed_in, tip) {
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
        let name_text = shorten(&name, 22);
        let name_width = ui
            .painter()
            .layout_no_wrap(name_text.clone(), FontId::proportional(10.0), TEXT_DIM)
            .size()
            .x;
        ui.painter().text(
            egui::pos2(chip.left() - 8.0, rect.center().y),
            Align2::RIGHT_CENTER,
            name_text,
            FontId::proportional(10.0),
            if signed_in { TEXT } else { TEXT_DIM },
        );
        let name_rect = Rect::from_min_size(
            egui::pos2(chip.left() - 12.0 - name_width, rect.center().y - 8.0),
            Vec2::new(name_width + 8.0, 16.0),
        );
        ui.interact(name_rect, ui.id().with("account_name"), Sense::hover())
            .on_hover_text(&name);
        action
    }
}
