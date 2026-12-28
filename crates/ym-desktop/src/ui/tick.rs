use std::time::Instant;

use eframe::egui;

use crate::app::App;
use crate::types::RepeatMode;

impl App {
    /// Work done before the window is drawn: messages, audio analysis, keys.
    pub(crate) fn tick(&mut self, ctx: &egui::Context) {
        self.handle_messages();
        self.update_analyzer();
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
        if ctx.input(|input| input.key_pressed(egui::Key::V)) {
            self.vis_mode = self.vis_mode.next();
        }
        if ctx.input(|input| input.key_pressed(egui::Key::Space)) {
            self.toggle_playback();
        }
        if ctx.input(|input| input.key_pressed(egui::Key::ArrowRight)) {
            self.next_track();
        }
        if ctx.input(|input| input.key_pressed(egui::Key::ArrowLeft)) {
            self.prev_track();
        }
        if ctx.input(|input| input.key_pressed(egui::Key::ArrowUp)) {
            self.adjust_volume(0.05);
        }
        if ctx.input(|input| input.key_pressed(egui::Key::ArrowDown)) {
            self.adjust_volume(-0.05);
        }
    }

    fn adjust_volume(&mut self, delta: f32) {
        self.volume = (self.volume + delta).clamp(0.0, 1.0);
        if let Some(audio) = &self.audio {
            audio.set_volume(self.volume);
        }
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
