use super::*;

impl App {
    pub(crate) fn draw_header(&mut self, ui: &mut egui::Ui) -> Option<Action> {
        let width = ui.available_width();
        let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 26.0), Sense::hover());
        let painter = ui.painter();
        bevel(painter, rect, PANEL, true);
        let drag = ui.interact(rect, ui.id().with("titlebar_drag"), Sense::drag());
        if drag.drag_started() {
            ui.ctx().send_viewport_cmd(egui::ViewportCommand::StartDrag);
        }

        // Logo: three chrome blocks, a small nod to old media players.
        // Window controls (square window, no native title bar).
        let mut x = rect.left() + 12.0;
        let control_y = rect.center().y;
        let close_rect = Rect::from_center_size(egui::pos2(x, control_y), Vec2::splat(14.0));
        if ui
            .interact(close_rect, ui.id().with("close"), Sense::click())
            .clicked()
        {
            ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
        }
        painter.circle_filled(
            close_rect.center(),
            5.0,
            Color32::from_rgb(0xFF, 0x5F, 0x57),
        );
        x += 18.0;
        let min_rect = Rect::from_center_size(egui::pos2(x, control_y), Vec2::splat(14.0));
        if ui
            .interact(min_rect, ui.id().with("min"), Sense::click())
            .clicked()
        {
            ui.ctx()
                .send_viewport_cmd(egui::ViewportCommand::Minimized(true));
        }
        painter.circle_filled(min_rect.center(), 5.0, Color32::from_rgb(0xFE, 0xBC, 0x2E));
        x += 18.0;
        let max_rect = Rect::from_center_size(egui::pos2(x, control_y), Vec2::splat(14.0));
        if ui
            .interact(max_rect, ui.id().with("max"), Sense::click())
            .clicked()
        {
            let maximized = ui
                .ctx()
                .input(|input| input.viewport().maximized.unwrap_or(false));
            ui.ctx()
                .send_viewport_cmd(egui::ViewportCommand::Maximized(!maximized));
        }
        painter.circle_filled(max_rect.center(), 5.0, Color32::from_rgb(0x28, 0xC8, 0x40));
        x += 24.0;

        // Space between the window controls and the title.
        x += 12.0;

        painter.text(
            egui::pos2(x, rect.center().y),
            Align2::LEFT_CENTER,
            "YM DESKTOP",
            FontId::monospace(12.0),
            COLOR_TITLE,
        );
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

    /// Sign-in dialog: the device code, a copy button and cancel.
    pub(crate) fn draw_auth_modal(&mut self, ctx: &egui::Context) {
        let Some(signin) = self.signin.as_ref() else {
            return;
        };
        let user_code = signin.user_code.clone();
        let url = signin.url.clone();
        let error = signin.error.clone();
        let left = signin
            .deadline
            .map(|deadline| deadline.saturating_duration_since(Instant::now()))
            .unwrap_or_default();

        let frame = egui::Frame::new()
            .fill(PANEL)
            .stroke(Stroke::new(1.0_f32, BEVEL_LIGHT))
            .inner_margin(14.0);

        let mut retry = false;
        let mut cancel = false;
        let mut open_page = false;
        let mut copy = false;

        let response = egui::Modal::new(egui::Id::new("signin_modal"))
            .frame(frame)
            .show(ctx, |ui| {
                ui.set_width(320.0);
                ui.label(
                    RichText::new("SIGN IN TO YANDEX MUSIC")
                        .monospace()
                        .color(GREEN)
                        .size(12.0),
                );
                ui.add_space(8.0);

                if let Some(error) = &error {
                    ui.label(
                        RichText::new(format!("FAILED: {}", shorten(error, 56)))
                            .monospace()
                            .color(AMBER)
                            .size(10.0),
                    );
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        retry = ui
                            .button(RichText::new("TRY AGAIN").monospace().size(10.0))
                            .clicked();
                        cancel = ui
                            .button(RichText::new("CLOSE").monospace().size(10.0))
                            .clicked();
                    });
                    return;
                }

                let Some(code) = &user_code else {
                    ui.label(
                        RichText::new("REQUESTING A CODE FROM YANDEX...")
                            .monospace()
                            .color(TEXT_DIM)
                            .size(10.0),
                    );
                    ui.add_space(8.0);
                    cancel = ui
                        .button(RichText::new("CANCEL").monospace().size(10.0))
                        .clicked();
                    return;
                };

                ui.label(
                    RichText::new("1. OPEN THIS PAGE")
                        .monospace()
                        .color(TEXT_DIM)
                        .size(10.0),
                );
                if let Some(url) = &url {
                    ui.add(
                        egui::Label::new(
                            RichText::new(shorten(url, 44))
                                .monospace()
                                .color(TEXT)
                                .size(10.0),
                        )
                        .selectable(true),
                    );
                }
                ui.add_space(8.0);
                ui.label(
                    RichText::new("2. TYPE THIS CODE")
                        .monospace()
                        .color(TEXT_DIM)
                        .size(10.0),
                );
                ui.label(RichText::new(code).monospace().color(GREEN).size(26.0));
                ui.add_space(8.0);
                ui.label(
                    RichText::new(format!(
                        "WAITING FOR CONFIRMATION · CODE STOPS IN {}",
                        format_time(left)
                    ))
                    .monospace()
                    .color(GREEN_DIM)
                    .size(9.0),
                );
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    copy = ui
                        .button(RichText::new("COPY CODE").monospace().size(10.0))
                        .clicked();
                    open_page = ui
                        .button(RichText::new("OPEN PAGE").monospace().size(10.0))
                        .clicked();
                    cancel = ui
                        .button(RichText::new("CANCEL").monospace().size(10.0))
                        .clicked();
                });
            });

        if copy {
            if let Some(code) = &user_code {
                ctx.copy_text(code.clone());
                self.status = String::from("CODE COPIED");
            }
        }
        if open_page {
            if let Some(url) = &url {
                open_browser(url);
            }
        }
        if retry {
            self.start_sign_in();
        } else if cancel || response.should_close() {
            self.cancel_sign_in();
        }
    }
}
