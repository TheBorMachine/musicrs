use eframe::egui::{self, Rect, Vec2};

use crate::app::App;
use crate::constants::*;
use crate::types::Action;

impl App {
    /// The right column: visualizer, lyrics, LCD, transport and sliders.
    pub(crate) fn draw_right(&mut self, ui: &mut egui::Ui) -> Option<Action> {
        let area = ui.available_rect_before_wrap();
        ui.painter().rect_filled(area, 0.0, BG);
        let vis_height = (area.height() * 0.18).clamp(70.0, 100.0);
        let bottom_height = (area.height() * 0.38).clamp(200.0, 280.0);
        let lyrics_height = (area.height() - vis_height - bottom_height).max(40.0);

        let vis_rect = Rect::from_min_size(area.min, Vec2::new(area.width(), vis_height));
        let lyrics_rect = Rect::from_min_size(
            egui::pos2(area.left(), area.top() + vis_height),
            Vec2::new(area.width(), lyrics_height),
        );
        let bottom_rect = Rect::from_min_size(
            egui::pos2(area.left(), area.top() + vis_height + lyrics_height),
            Vec2::new(area.width(), bottom_height),
        );

        let mut vis_ui = ui.new_child(egui::UiBuilder::new().max_rect(vis_rect));
        self.draw_visualizer(&mut vis_ui);
        let mut lyrics_ui = ui.new_child(egui::UiBuilder::new().max_rect(lyrics_rect));
        self.draw_lyrics(&mut lyrics_ui);
        let mut bottom_ui = ui.new_child(egui::UiBuilder::new().max_rect(bottom_rect));
        self.draw_lcd(&mut bottom_ui);
        let action = self.draw_transport(&mut bottom_ui);
        self.draw_seek(&mut bottom_ui);
        self.draw_volume(&mut bottom_ui);
        self.draw_status(&mut bottom_ui);

        ui.add_space(area.height());
        action
    }
}
