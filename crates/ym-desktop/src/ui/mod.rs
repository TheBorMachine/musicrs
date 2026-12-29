use std::time::Duration;

use eframe::egui::{self, Align2, Color32, FontId, Rect, RichText, Sense, Stroke, TextEdit, Vec2};

use crate::analyzer;
use crate::app::App;
use crate::constants::*;
use crate::types::*;
use crate::util::*;

mod actions;
mod auth_modal;
mod find;
mod header;
mod help;
mod layout;
mod lcd;
mod list;
mod lyrics;
mod notices;
mod right;
mod screenshot;
mod status;
mod tick;
mod transport;
mod tree;
mod visualizer;
mod widgets;
mod window_controls;

use widgets::*;

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.tick(ctx);
        self.layout(ctx);
        self.draw_auth_modal(ctx);
        self.draw_help_modal(ctx);

        // Fake spectrum bars need a steady clock.
        ctx.request_repaint_after(Duration::from_millis(60));
        self.maybe_screenshot(ctx);
    }

    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        BG.to_normalized_gamma_f32()
    }
}
