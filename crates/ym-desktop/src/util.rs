use std::time::Duration;

use eframe::egui::{self, Align2, Color32, FontId, Rect, Sense, Stroke, Vec2};

use crate::constants::*;

pub(crate) fn pseudo_random(len: usize, seed: usize) -> usize {
    if len <= 1 {
        return 0;
    }
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| elapsed.subsec_nanos() as usize)
        .unwrap_or(0);
    let index = (seed + nanos) % len;
    if index == seed {
        (index + 1) % len
    } else {
        index
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Icon {
    Prev,
    Play,
    Pause,
    Stop,
    Next,
    Eject,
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

pub(crate) fn icon_button(ui: &mut egui::Ui, rect: Rect, icon: Icon, active: bool) -> bool {
    let response = ui.interact(
        rect,
        ui.id().with(("icon", icon_name(icon))),
        Sense::click(),
    );
    let pressed = response.is_pointer_button_down_on();
    let fill = if active {
        Color32::from_rgb(0x32, 0x44, 0x32)
    } else {
        PANEL
    };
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
        Icon::Eject => {
            filled_triangle(painter, center - Vec2::new(0.0, 2.0), s, color);
            painter.rect_filled(
                Rect::from_center_size(center + Vec2::new(0.0, 6.0), Vec2::new(11.0, 2.0)),
                0.0,
                color,
            );
        }
    }
    response.clicked()
}

pub(crate) fn icon_name(icon: Icon) -> &'static str {
    match icon {
        Icon::Prev => "prev",
        Icon::Play => "play",
        Icon::Pause => "pause",
        Icon::Stop => "stop",
        Icon::Next => "next",
        Icon::Eject => "eject",
    }
}

pub(crate) fn filled_triangle(painter: &egui::Painter, center: egui::Pos2, size: f32, color: Color32) {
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
pub(crate) fn small_chip(ui: &mut egui::Ui, rect: Rect, label: &str, active: bool) -> bool {
    let response = ui.interact(rect, ui.id().with(("chip", label)), Sense::click());
    let pressed = response.is_pointer_button_down_on();
    let fill = if active {
        Color32::from_rgb(0x32, 0x44, 0x32)
    } else {
        PANEL_DARK
    };
    bevel(ui.painter(), rect, fill, !pressed);
    ui.painter().text(
        rect.center(),
        Align2::CENTER_CENTER,
        label,
        FontId::monospace(9.0),
        if active { GREEN } else { GREEN_DIM },
    );
    response.clicked()
}

pub(crate) fn small_toggle(ui: &mut egui::Ui, rect: Rect, label: &str, on: bool) -> bool {
    let response = ui.interact(rect, ui.id().with(("toggle", label)), Sense::click());
    let pressed = response.is_pointer_button_down_on();
    bevel(ui.painter(), rect, PANEL, !pressed);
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
    response.clicked()
}

/// One row of the library tree: indent, a twisty box for folders, a label.
/// Returns (label clicked, twisty clicked).
pub(crate) fn tree_row(
    ui: &mut egui::Ui,
    depth: usize,
    label: &str,
    selected: bool,
    twisty: Option<bool>,
) -> (bool, bool) {
    let (rect, response) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), 19.0), Sense::click());
    if selected {
        ui.painter()
            .rect_filled(rect, 0.0, Color32::from_rgb(0x2A, 0x3D, 0x2A));
    } else if response.hovered() {
        ui.painter()
            .rect_filled(rect, 0.0, Color32::from_rgb(0x24, 0x28, 0x24));
    }

    let left = rect.left() + 3.0 + depth as f32 * 13.0;
    let mut twisty_clicked = false;
    if let Some(open) = twisty {
        let box_rect =
            Rect::from_center_size(egui::pos2(left + 5.0, rect.center().y), Vec2::new(11.0, 11.0));
        let twisty_response = ui.interact(box_rect, ui.id().with(("twisty", label)), Sense::click());
        let painter = ui.painter();
        painter.rect_filled(box_rect, 0.0, PANEL_DARK);
        painter.rect_stroke(
            box_rect,
            0.0,
            Stroke::new(1.0_f32, BEVEL_LIGHT),
            egui::StrokeKind::Outside,
        );
        painter.line_segment(
            [
                egui::pos2(box_rect.left() + 3.0, box_rect.center().y),
                egui::pos2(box_rect.right() - 3.0, box_rect.center().y),
            ],
            Stroke::new(1.0_f32, GREEN),
        );
        if !open {
            painter.line_segment(
                [
                    egui::pos2(box_rect.center().x, box_rect.top() + 3.0),
                    egui::pos2(box_rect.center().x, box_rect.bottom() - 3.0),
                ],
                Stroke::new(1.0_f32, GREEN),
            );
        }
        twisty_clicked = twisty_response.clicked();
    }

    let text_x = left + if twisty.is_some() { 16.0 } else { 4.0 };
    ui.painter().text(
        egui::pos2(text_x, rect.center().y),
        Align2::LEFT_CENTER,
        label,
        FontId::monospace(10.0),
        if selected { GREEN } else { TEXT },
    );

    (response.clicked() && !twisty_clicked, twisty_clicked)
}

pub(crate) fn empty_hint(ui: &mut egui::Ui, text: &str) {
    let rect = Rect::from_min_size(
        egui::pos2(ui.min_rect().left() + 6.0, ui.min_rect().top() + 6.0),
        Vec2::new(ui.available_width(), 16.0),
    );
    ui.painter().text(
        rect.left_center(),
        Align2::LEFT_CENTER,
        text,
        FontId::monospace(10.0),
        GREEN_DIM,
    );
}

pub(crate) fn format_time(duration: Duration) -> String {
    let seconds = duration.as_secs();
    format!("{:02}:{:02}", seconds / 60, seconds % 60)
}

pub(crate) fn shorten(text: &str, limit: usize) -> String {
    let chars: Vec<char> = text.chars().collect();
    if chars.len() <= limit {
        text.to_string()
    } else {
        let mut out: String = chars.iter().take(limit.saturating_sub(1)).collect();
        out.push('…');
        out
    }
}

/// Open a web page in the system browser. Errors are ignored on purpose.
pub(crate) fn open_browser(url: &str) {
    if std::env::var_os("YM_NO_BROWSER").is_some() {
        return;
    }
    #[cfg(target_os = "macos")]
    let program = "open";
    #[cfg(target_os = "windows")]
    let program = "cmd";
    #[cfg(all(not(target_os = "macos"), not(target_os = "windows")))]
    let program = "xdg-open";

    let mut command = std::process::Command::new(program);
    if cfg!(target_os = "windows") {
        command.args(["/C", "start", "", url]);
    } else {
        command.arg(url);
    }
    let _ = command.spawn();
}

/// Put the token in `.env.local`, keep other lines, restrict the file.
pub(crate) fn save_dotenv_token(token: &str) -> std::io::Result<()> {
    let path = ".env.local";
    let mut content = String::new();
    if let Ok(text) = std::fs::read_to_string(path) {
        for line in text.lines() {
            if line.starts_with("YM_TOKEN=") {
                continue;
            }
            content.push_str(line);
            content.push('\n');
        }
    }
    content.push_str(&format!("YM_TOKEN={token}\n"));
    std::fs::write(path, content)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600))?;
    }
    Ok(())
}

/// Remove the saved token, so the next start is signed out.
pub(crate) fn clear_dotenv_token() -> std::io::Result<()> {
    let path = ".env.local";
    let Ok(text) = std::fs::read_to_string(path) else {
        return Ok(());
    };
    if !text.lines().any(|line| line.starts_with("YM_TOKEN=")) {
        return Ok(());
    }
    let mut content = String::new();
    for line in text.lines() {
        if line.starts_with("YM_TOKEN=") {
            continue;
        }
        content.push_str(line);
        content.push('\n');
    }
    std::fs::write(path, content)
}

pub(crate) fn token_from_dotenv() -> Option<String> {
    [".env.local", ".env"].iter().find_map(|path| {
        std::fs::read_to_string(path)
            .ok()
            .as_deref()
            .and_then(|text| parse_dotenv("YM_TOKEN", text))
    })
}

pub(crate) fn parse_dotenv(key: &str, text: &str) -> Option<String> {
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let Some((name, value)) = line.split_once('=') else {
            continue;
        };
        if name.trim() != key {
            continue;
        }
        let value = value.trim().trim_matches('"').trim_matches('\'');
        if !value.is_empty() {
            return Some(value.to_string());
        }
    }
    None
}


/// Where the app stores its own token, so no `.env` file is needed.
pub(crate) fn token_file_path() -> Option<std::path::PathBuf> {
    let base = std::env::var("HOME")
        .or_else(|_| std::env::var("USERPROFILE"))
        .ok()?;
    Some(std::path::PathBuf::from(base).join(".ym-desktop").join("token"))
}

pub(crate) fn save_token_file(token: &str) -> std::io::Result<()> {
    let path = token_file_path().ok_or_else(|| std::io::Error::new(std::io::ErrorKind::NotFound, "no home dir"))?;
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(&path, token)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600))?;
    }
    Ok(())
}

pub(crate) fn clear_token_file() -> std::io::Result<()> {
    if let Some(path) = token_file_path() {
        let _ = std::fs::remove_file(path);
    }
    Ok(())
}

pub(crate) fn token_from_file() -> Option<String> {
    token_file_path()
        .and_then(|path| std::fs::read_to_string(path).ok())
        .map(|text| text.trim().to_string())
        .filter(|token| !token.is_empty())
}

pub(crate) fn session_path() -> Option<std::path::PathBuf> {
    let base = std::env::var("HOME").or_else(|_| std::env::var("USERPROFILE")).ok()?;
    Some(std::path::PathBuf::from(base).join(".ym-desktop").join("session"))
}

pub(crate) fn save_session(volume: f32, shuffle: bool, repeat: &str) {
    if let Some(path) = session_path() {
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let _ = std::fs::write(path, format!("volume={volume}\nshuffle={shuffle}\nrepeat={repeat}\n"));
    }
}

pub(crate) fn session_value(key: &str) -> Option<String> {
    session_path()
        .and_then(|path| std::fs::read_to_string(path).ok())
        .and_then(|text| {
            for line in text.lines() {
                if let Some((name, value)) = line.split_once('=') {
                    if name.trim() == key {
                        return Some(value.trim().to_string());
                    }
                }
            }
            None
        })
}
