use eframe::egui::{self, Rect, Vec2};

use crate::app::App;
use crate::constants::*;
use crate::types::Action;

impl App {
    pub(crate) fn layout(&mut self, ctx: &egui::Context) {
        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(BG))
            .show(ctx, |ui| {
                ui.painter().rect_filled(ui.max_rect(), 0.0, BG);

                // The panel keeps the full window rect, so inset the content here.
                let content = ui.max_rect().shrink(8.0);
                let mut ui = ui.new_child(egui::UiBuilder::new().max_rect(content));
                ui.set_clip_rect(content);

                let mut action = self.draw_header(&mut ui);
                action = self.draw_columns(&mut ui).or(action);
                self.handle_action(action);
                self.draw_notifications(ctx, content);
            });
    }

    /// Two columns: the library tree and track list on the left, the display
    /// and visualizer on the right.
    fn draw_columns(&mut self, ui: &mut egui::Ui) -> Option<Action> {
        let area = ui.available_rect_before_wrap();
        let gap = 8.0;
        let left_width = (area.width() * 0.36).clamp(200.0, 320.0);
        let left_rect = Rect::from_min_size(area.min, Vec2::new(left_width, area.height()));
        let right_rect =
            Rect::from_min_max(egui::pos2(left_rect.right() + gap, area.top()), area.max);

        let mut left = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(left_rect)
                .id_salt("library"),
        );
        left.set_clip_rect(left_rect);
        let mut right = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(right_rect)
                .id_salt("player"),
        );
        right.set_clip_rect(right_rect);

        self.draw_tree(&mut left);
        self.draw_find(&mut left);
        self.draw_list(&mut left);
        self.draw_right(&mut right)
    }
}
