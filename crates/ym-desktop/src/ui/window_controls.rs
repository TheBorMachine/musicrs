use eframe::egui::{self, Color32, Rect, Sense, Vec2};

/// Traffic-light window buttons on the custom title bar.
/// Returns the x coordinate where the title text should start.
pub(crate) fn draw_window_controls(ui: &mut egui::Ui, rect: Rect) -> f32 {
    let mut x = rect.left() + 12.0;
    let control_y = rect.center().y;

    window_button(
        ui,
        egui::pos2(x, control_y),
        "close",
        Color32::from_rgb(0xFF, 0x5F, 0x57),
        egui::ViewportCommand::Close,
    );
    x += 18.0;
    window_button(
        ui,
        egui::pos2(x, control_y),
        "min",
        Color32::from_rgb(0xFE, 0xBC, 0x2E),
        egui::ViewportCommand::Minimized(true),
    );
    x += 18.0;
    let maximized = ui
        .ctx()
        .input(|input| input.viewport().maximized.unwrap_or(false));
    window_button(
        ui,
        egui::pos2(x, control_y),
        "max",
        Color32::from_rgb(0x28, 0xC8, 0x40),
        egui::ViewportCommand::Maximized(!maximized),
    );

    // Space between the window controls and the title.
    x + 24.0 + 12.0
}

fn window_button(
    ui: &mut egui::Ui,
    center: egui::Pos2,
    id: &str,
    color: Color32,
    command: egui::ViewportCommand,
) {
    let rect = Rect::from_center_size(center, Vec2::splat(14.0));
    if ui
        .interact(rect, ui.id().with(id), Sense::click())
        .clicked()
    {
        ui.ctx().send_viewport_cmd(command);
    }
    ui.painter().circle_filled(center, 5.0, color);
}
