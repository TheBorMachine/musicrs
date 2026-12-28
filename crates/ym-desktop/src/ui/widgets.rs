use eframe::egui::{self, Align2, Color32, FontId, Rect, Sense, Stroke, Vec2};

use crate::constants::*;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Icon {
    Prev,
    Play,
    Pause,
    Stop,
    Next,
    Speaker,
    Muted,
}

pub(crate) fn bevel(painter: &egui::Painter, rect: Rect, fill: Color32, raised: bool) {
    painter.rect_filled(rect, 0.0, fill);
    let (hi, lo) = if raised {
        (BEVEL_LIGHT, BEVEL_DARK)
    } else {
        (BEVEL_DARK, BEVEL_LIGHT)
    };
    let stroke = |color| Stroke::new(1.0_f32, color);
    painter.line_segment([rect.left_top(), rect.right_top()], stroke(hi));
    painter.line_segment([rect.left_top(), rect.left_bottom()], stroke(hi));
    painter.line_segment([rect.left_bottom(), rect.right_bottom()], stroke(lo));
    painter.line_segment([rect.right_top(), rect.right_bottom()], stroke(lo));
    let inner = rect.shrink(1.0);
    if inner.width() > 3.0 {
        let dark = Stroke::new(1.0_f32, Color32::from_rgb(0x16, 0x17, 0x1A));
        painter.line_segment([inner.left_bottom(), inner.right_bottom()], dark);
        painter.line_segment([inner.right_top(), inner.right_bottom()], dark);
    }
}

/// Chunky beveled transport key. The tooltip is what makes the icons learnable.
pub(crate) fn icon_button(
    ui: &mut egui::Ui,
    rect: Rect,
    icon: Icon,
    active: bool,
    tooltip: &str,
) -> bool {
    let response = ui.interact(
        rect,
        ui.id().with(("icon", icon_name(icon))),
        Sense::click(),
    );
    let pressed = response.is_pointer_button_down_on();
    let fill = if active { LED_ACTIVE } else { PANEL };
    bevel(ui.painter(), rect, fill, !pressed);
    let painter = ui.painter();
    let color = if active {
        GREEN
    } else if response.hovered() {
        Color32::WHITE
    } else {
        TEXT
    };
    let center = rect.center();
    let s = 4.5;
    match icon {
        Icon::Play => filled_triangle(painter, center, s, color),
        Icon::Pause => {
            painter.rect_filled(
                Rect::from_center_size(center - Vec2::new(3.5, 0.0), Vec2::new(2.5, 10.0)),
                0.0,
                color,
            );
            painter.rect_filled(
                Rect::from_center_size(center + Vec2::new(3.5, 0.0), Vec2::new(2.5, 10.0)),
                0.0,
                color,
            );
        }
        Icon::Stop => {
            painter.rect_filled(Rect::from_center_size(center, Vec2::splat(9.0)), 0.0, color);
        }
        Icon::Prev | Icon::Next => {
            let direction = if matches!(icon, Icon::Next) {
                1.0
            } else {
                -1.0
            };
            filled_triangle(painter, center + Vec2::new(2.0 * direction, 0.0), s, color);
            let bar = Rect::from_center_size(
                center + Vec2::new(-5.0 * direction, 0.0),
                Vec2::new(2.0, 10.0),
            );
            painter.rect_filled(bar, 0.0, color);
        }
        Icon::Speaker | Icon::Muted => {
            let body = [
                egui::pos2(center.x - 6.0, center.y - 3.0),
                egui::pos2(center.x - 3.0, center.y - 3.0),
                egui::pos2(center.x + 1.0, center.y - 6.0),
                egui::pos2(center.x + 1.0, center.y + 6.0),
                egui::pos2(center.x - 3.0, center.y + 3.0),
                egui::pos2(center.x - 6.0, center.y + 3.0),
            ];
            painter.add(egui::Shape::convex_polygon(
                body.to_vec(),
                color,
                Stroke::NONE,
            ));
            if icon == Icon::Muted {
                painter.line_segment(
                    [
                        egui::pos2(center.x + 3.0, center.y - 3.5),
                        egui::pos2(center.x + 7.5, center.y + 3.5),
                    ],
                    Stroke::new(1.5_f32, color),
                );
                painter.line_segment(
                    [
                        egui::pos2(center.x + 7.5, center.y - 3.5),
                        egui::pos2(center.x + 3.0, center.y + 3.5),
                    ],
                    Stroke::new(1.5_f32, color),
                );
            } else {
                let wave = Stroke::new(1.3_f32, color);
                painter.line_segment(
                    [
                        egui::pos2(center.x + 3.0, center.y - 3.0),
                        egui::pos2(center.x + 5.5, center.y - 5.0),
                    ],
                    wave,
                );
                painter.line_segment(
                    [
                        egui::pos2(center.x + 3.0, center.y + 3.0),
                        egui::pos2(center.x + 5.5, center.y + 5.0),
                    ],
                    wave,
                );
            }
        }
    }
    response.on_hover_text(tooltip).clicked()
}

pub(crate) fn icon_name(icon: Icon) -> &'static str {
    match icon {
        Icon::Prev => "prev",
        Icon::Play => "play",
        Icon::Pause => "pause",
        Icon::Stop => "stop",
        Icon::Next => "next",
        Icon::Speaker => "speaker",
        Icon::Muted => "muted",
    }
}

pub(crate) fn filled_triangle(
    painter: &egui::Painter,
    center: egui::Pos2,
    size: f32,
    color: Color32,
) {
    painter.add(egui::Shape::convex_polygon(
        vec![
            egui::pos2(center.x - size * 0.6, center.y - size),
            egui::pos2(center.x - size * 0.6, center.y + size),
            egui::pos2(center.x + size, center.y),
        ],
        color,
        Stroke::NONE,
    ));
}

/// Small flat chip, like the mode buttons of an old display.
pub(crate) fn small_chip(
    ui: &mut egui::Ui,
    rect: Rect,
    label: &str,
    active: bool,
    tooltip: &str,
) -> bool {
    let response = ui.interact(rect, ui.id().with(("chip", label)), Sense::click());
    let pressed = response.is_pointer_button_down_on();
    let fill = if active { LED_ACTIVE } else { PANEL_DARK };
    bevel(ui.painter(), rect, fill, !pressed);
    ui.painter().text(
        rect.center(),
        Align2::CENTER_CENTER,
        label,
        FontId::monospace(9.0),
        if active { GREEN } else { GREEN_DIM },
    );
    response.on_hover_text(tooltip).clicked()
}

pub(crate) fn small_toggle(
    ui: &mut egui::Ui,
    rect: Rect,
    label: &str,
    on: bool,
    tooltip: &str,
) -> bool {
    let response = ui.interact(rect, ui.id().with(("toggle", label)), Sense::click());
    let pressed = response.is_pointer_button_down_on();
    bevel(
        ui.painter(),
        rect,
        if on { LED_ACTIVE } else { PANEL },
        !pressed,
    );
    ui.painter().text(
        rect.center(),
        Align2::CENTER_CENTER,
        label,
        FontId::monospace(9.0),
        if on { GREEN } else { TEXT_DIM },
    );
    if on {
        ui.painter().rect_filled(
            Rect::from_min_size(rect.left_top() + Vec2::new(2.0, 2.0), Vec2::new(3.0, 3.0)),
            0.0,
            GREEN,
        );
    }
    response.on_hover_text(tooltip).clicked()
}

/// Small green section header with a thin rule underneath.
pub(crate) fn section_header(ui: &mut egui::Ui, rect: Rect, label: &str) {
    let painter = ui.painter();
    painter.rect_filled(rect, 0.0, HEADER_BG);
    painter.text(
        egui::pos2(rect.left() + 6.0, rect.center().y),
        Align2::LEFT_CENTER,
        label,
        FontId::monospace(10.0),
        GREEN,
    );
    painter.line_segment(
        [rect.left_bottom(), rect.right_bottom()],
        Stroke::new(1.0_f32, GREEN_DIM),
    );
}

/// One row of the library tree: indent, a twisty box for folders, a label.
/// Returns (label clicked, twisty clicked).
pub(crate) fn tree_row(
    ui: &mut egui::Ui,
    depth: usize,
    label: &str,
    selected: bool,
    twisty: Option<bool>,
    tooltip: &str,
) -> (bool, bool) {
    let (rect, response) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), 20.0), Sense::click());
    if selected {
        ui.painter().rect_filled(rect, 0.0, ROW_SELECTED);
    } else if response.hovered() {
        ui.painter().rect_filled(rect, 0.0, ROW_HOVER);
    }

    let left = rect.left() + 3.0 + depth as f32 * 13.0;
    let mut twisty_clicked = false;
    if let Some(open) = twisty {
        let box_rect = Rect::from_center_size(
            egui::pos2(left + 5.0, rect.center().y),
            Vec2::new(11.0, 11.0),
        );
        let twisty_response =
            ui.interact(box_rect, ui.id().with(("twisty", label)), Sense::click());
        let painter = ui.painter();
        painter.rect_filled(box_rect, 0.0, PANEL_DARK);
        painter.rect_stroke(
            box_rect,
            0.0,
            Stroke::new(1.0_f32, BEVEL_LIGHT),
            egui::StrokeKind::Outside,
        );
        let color = if twisty_response.hovered() {
            GREEN
        } else {
            GREEN_DIM
        };
        painter.line_segment(
            [
                egui::pos2(box_rect.left() + 3.0, box_rect.center().y),
                egui::pos2(box_rect.right() - 3.0, box_rect.center().y),
            ],
            Stroke::new(1.0_f32, color),
        );
        if !open {
            painter.line_segment(
                [
                    egui::pos2(box_rect.center().x, box_rect.top() + 3.0),
                    egui::pos2(box_rect.center().x, box_rect.bottom() - 3.0),
                ],
                Stroke::new(1.0_f32, color),
            );
        }
        twisty_clicked = twisty_response.clicked();
    }

    let text_x = left + if twisty.is_some() { 16.0 } else { 4.0 };
    ui.painter().text(
        egui::pos2(text_x, rect.center().y),
        Align2::LEFT_CENTER,
        label,
        FontId::monospace(10.5),
        if selected { GREEN } else { TEXT },
    );

    (
        response.on_hover_text(tooltip).clicked() && !twisty_clicked,
        twisty_clicked,
    )
}

pub(crate) fn empty_hint(ui: &mut egui::Ui, text: &str) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 16.0), Sense::hover());
    ui.painter().text(
        egui::pos2(rect.left() + 6.0, rect.center().y),
        Align2::LEFT_CENTER,
        text,
        FontId::monospace(10.0),
        GREEN_DIM,
    );
}
