use super::*;

mod clock;
mod info;
mod marquee;

impl App {
    pub(crate) fn draw_lcd(&mut self, ui: &mut egui::Ui) {
        let width = ui.available_width();
        let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 120.0), Sense::hover());
        bevel(ui.painter(), rect, PANEL, true);
        let lcd = rect.shrink(5.0);
        let painter = ui.painter();
        painter.rect_filled(lcd, 2.0, LCD_BG);
        painter.rect_stroke(
            lcd,
            2.0,
            Stroke::new(1.0_f32, Color32::from_rgb(0x22, 0x33, 0x22)),
            egui::StrokeKind::Inside,
        );

        let time = self.started.elapsed().as_secs_f64();
        self.draw_lcd_marquee(ui, lcd, time);
        self.draw_lcd_info(ui, lcd);
        self.draw_lcd_clock(ui, lcd);
    }
}
