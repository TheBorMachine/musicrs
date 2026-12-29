use std::time::Instant;

use eframe::egui;

use crate::app::App;
use crate::types::RepeatMode;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Shortcut {
    CycleVisualizer,
    TogglePlayback,
    NextTrack,
    PrevTrack,
    VolumeUp,
    VolumeDown,
    ToggleMute,
    PlaySelected,
}

/// Keyboard shortcuts in priority order. On macOS, F7/F8/F9 carry the media
/// key icons (previous, play/pause, next) and are reported as those key codes
/// when Fn is held or standard function keys are enabled.
const SHORTCUTS: [(egui::Key, Shortcut); 11] = [
    (egui::Key::V, Shortcut::CycleVisualizer),
    (egui::Key::Space, Shortcut::TogglePlayback),
    (egui::Key::F8, Shortcut::TogglePlayback),
    (egui::Key::ArrowRight, Shortcut::NextTrack),
    (egui::Key::F9, Shortcut::NextTrack),
    (egui::Key::ArrowLeft, Shortcut::PrevTrack),
    (egui::Key::F7, Shortcut::PrevTrack),
    (egui::Key::ArrowUp, Shortcut::VolumeUp),
    (egui::Key::ArrowDown, Shortcut::VolumeDown),
    (egui::Key::M, Shortcut::ToggleMute),
    (egui::Key::Enter, Shortcut::PlaySelected),
];

impl App {
    /// Work done before the window is drawn: messages, audio analysis, keys.
    pub(crate) fn tick(&mut self, ctx: &egui::Context) {
        self.handle_messages();
        self.maybe_extend_wave();
        self.maybe_extend_search();
        self.update_analyzer();
        self.tick_notices();
        self.handle_shortcuts(ctx);
        self.handle_track_end();
    }

    /// Feed the visualizer with the samples that reach the sound card.
    fn update_analyzer(&mut self) {
        let now = Instant::now();
        let dt = (now - self.last_frame).as_secs_f32().clamp(0.001, 0.1);
        self.last_frame = now;
        if self.playing {
            if let Some(shared) = self.audio.as_ref().map(|audio| audio.shared()) {
                self.analyzer.update(shared, dt);
            }
        } else {
            self.analyzer.decay(dt);
        }
    }

    fn handle_shortcuts(&mut self, ctx: &egui::Context) {
        if ctx.input(|input| input.key_pressed(egui::Key::Escape)) {
            if self.show_help {
                self.show_help = false;
            } else if let Some(id) = ctx.memory(|mem| mem.focused()) {
                ctx.memory_mut(|mem| mem.surrender_focus(id));
            } else if let Some(notice) = self.notices.last() {
                self.dismiss_notice(notice.id);
            }
            return;
        }
        // The `?` key shares the physical key with `/` on most layouts.
        let help_key = ctx.input(|input| {
            (input.modifiers.shift && input.key_pressed(egui::Key::Backtick))
                || input.key_pressed(egui::Key::F1)
        });
        if help_key {
            self.show_help = !self.show_help;
            return;
        }
        if self.signin.is_some() || self.show_help {
            return;
        }
        // Never steal keys while the user is typing in the search field.
        if ctx.memory(|mem| mem.focused()).is_some() {
            return;
        }

        let focus_search = ctx.input(|input| {
            input.key_pressed(egui::Key::Slash)
                || ((input.modifiers.ctrl || input.modifiers.command)
                    && input.key_pressed(egui::Key::F))
        });
        if focus_search {
            self.search_focus_requested = true;
            return;
        }

        let pressed: Vec<Shortcut> = ctx.input(|input| active_shortcuts(input).collect());
        for shortcut in pressed {
            self.apply_shortcut(shortcut);
        }
    }

    fn apply_shortcut(&mut self, shortcut: Shortcut) {
        match shortcut {
            Shortcut::CycleVisualizer => self.vis_mode = self.vis_mode.next(),
            Shortcut::TogglePlayback => self.toggle_playback(),
            Shortcut::NextTrack => self.next_track(),
            Shortcut::PrevTrack => self.prev_track(),
            Shortcut::VolumeUp => self.adjust_volume(0.05),
            Shortcut::VolumeDown => self.adjust_volume(-0.05),
            Shortcut::ToggleMute => self.toggle_mute(),
            Shortcut::PlaySelected => {
                if let Some(index) = self.selection {
                    self.play_index(index);
                } else if !self.list.is_empty() {
                    self.play_index(0);
                }
            }
        }
    }

    fn adjust_volume(&mut self, delta: f32) {
        let volume = (self.volume + delta).clamp(0.0, 1.0);
        self.set_volume(volume);
    }

    /// Track end: move on.
    fn handle_track_end(&mut self) {
        if !self.playing {
            return;
        }
        let finished = self
            .audio
            .as_ref()
            .map(|audio| audio.finished())
            .unwrap_or(false);
        if !finished {
            return;
        }
        self.playing = false;
        if self.repeat == RepeatMode::Track {
            let index = self.selection.unwrap_or(0);
            if self.selection.is_some() || !self.list.is_empty() {
                self.play_index(index);
            }
        } else {
            self.next_track();
        }
    }
}

fn active_shortcuts(input: &egui::InputState) -> impl Iterator<Item = Shortcut> + '_ {
    SHORTCUTS
        .iter()
        .filter(|(key, _)| input.key_pressed(*key))
        .map(|(_, shortcut)| *shortcut)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn press(ctx: &egui::Context, key: egui::Key) {
        ctx.input_mut(|input| {
            input.events.push(egui::Event::Key {
                key,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: egui::Modifiers::NONE,
            });
        });
    }

    fn shortcuts(ctx: &egui::Context) -> Vec<Shortcut> {
        ctx.input(|input| active_shortcuts(input).collect())
    }

    #[test]
    fn mac_function_keys_map_to_media_controls() {
        let cases = [
            (egui::Key::F7, Shortcut::PrevTrack),
            (egui::Key::F8, Shortcut::TogglePlayback),
            (egui::Key::F9, Shortcut::NextTrack),
        ];
        for (key, expected) in cases {
            let ctx = egui::Context::default();
            press(&ctx, key);
            assert_eq!(shortcuts(&ctx), vec![expected], "key {key:?}");
        }
    }

    #[test]
    fn existing_shortcuts_are_preserved() {
        let ctx = egui::Context::default();
        press(&ctx, egui::Key::V);
        press(&ctx, egui::Key::Space);
        press(&ctx, egui::Key::ArrowRight);
        press(&ctx, egui::Key::ArrowLeft);
        press(&ctx, egui::Key::ArrowUp);
        press(&ctx, egui::Key::ArrowDown);
        assert_eq!(
            shortcuts(&ctx),
            vec![
                Shortcut::CycleVisualizer,
                Shortcut::TogglePlayback,
                Shortcut::NextTrack,
                Shortcut::PrevTrack,
                Shortcut::VolumeUp,
                Shortcut::VolumeDown,
            ]
        );
    }

    #[test]
    fn unbound_keys_are_ignored() {
        let ctx = egui::Context::default();
        press(&ctx, egui::Key::F6);
        press(&ctx, egui::Key::F10);
        press(&ctx, egui::Key::A);
        assert!(shortcuts(&ctx).is_empty());
    }
}
