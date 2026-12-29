use std::time::{Duration, Instant};

use super::*;

#[derive(Default)]
struct ModalClicks {
    retry: bool,
    cancel: bool,
    open_page: bool,
    copy: bool,
}

struct AuthState {
    user_code: Option<String>,
    url: Option<String>,
    error: Option<String>,
    left: Duration,
}

impl App {
    /// Sign-in dialog: the device code, a copy button and cancel.
    pub(crate) fn draw_auth_modal(&mut self, ctx: &egui::Context) {
        let Some(signin) = self.signin.as_ref() else {
            return;
        };
        let state = AuthState {
            user_code: signin.user_code.clone(),
            url: signin.url.clone(),
            error: signin.error.clone(),
            left: signin
                .deadline
                .map(|deadline| deadline.saturating_duration_since(Instant::now()))
                .unwrap_or_default(),
        };

        let frame = egui::Frame::new()
            .fill(PANEL)
            .stroke(Stroke::new(1.0_f32, BEVEL_LIGHT))
            .inner_margin(14.0);

        let mut clicks = ModalClicks::default();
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

                if let Some(error) = &state.error {
                    draw_error_view(ui, error, &mut clicks);
                } else if let Some(code) = &state.user_code {
                    draw_code_view(ui, code, state.url.as_deref(), state.left, &mut clicks);
                } else {
                    draw_waiting_view(ui, &mut clicks);
                }
            });

        if clicks.copy {
            if let Some(code) = &state.user_code {
                ctx.copy_text(code.clone());
                self.notify_info("Sign-in code copied to clipboard");
            }
        }
        if clicks.open_page {
            if let Some(url) = &state.url {
                open_browser(url);
            }
        }
        if clicks.retry {
            self.start_sign_in();
        } else if clicks.cancel || response.should_close() {
            self.cancel_sign_in();
        }
    }
}

fn draw_error_view(ui: &mut egui::Ui, error: &str, clicks: &mut ModalClicks) {
    ui.label(
        RichText::new(format!("FAILED: {}", shorten(error, 56)))
            .monospace()
            .color(AMBER)
            .size(10.0),
    );
    ui.add_space(8.0);
    ui.horizontal(|ui| {
        clicks.retry = ui
            .button(RichText::new("TRY AGAIN").monospace().size(10.0))
            .clicked();
        clicks.cancel = ui
            .button(RichText::new("CLOSE").monospace().size(10.0))
            .clicked();
    });
}

fn draw_waiting_view(ui: &mut egui::Ui, clicks: &mut ModalClicks) {
    ui.label(
        RichText::new("REQUESTING A CODE FROM YANDEX...")
            .monospace()
            .color(TEXT_DIM)
            .size(10.0),
    );
    ui.add_space(8.0);
    clicks.cancel = ui
        .button(RichText::new("CANCEL").monospace().size(10.0))
        .clicked();
}

fn draw_code_view(
    ui: &mut egui::Ui,
    code: &str,
    url: Option<&str>,
    left: Duration,
    clicks: &mut ModalClicks,
) {
    ui.label(
        RichText::new("1. OPEN THIS PAGE")
            .monospace()
            .color(TEXT_DIM)
            .size(10.0),
    );
    if let Some(url) = url {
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
        clicks.copy = ui
            .button(RichText::new("COPY CODE").monospace().size(10.0))
            .clicked();
        clicks.open_page = ui
            .button(RichText::new("OPEN PAGE").monospace().size(10.0))
            .clicked();
        clicks.cancel = ui
            .button(RichText::new("CANCEL").monospace().size(10.0))
            .clicked();
    });
}
