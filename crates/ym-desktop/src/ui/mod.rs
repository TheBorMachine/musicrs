use std::time::{Duration, Instant};

use eframe::egui::{self, Align2, Color32, FontId, Rect, RichText, Sense, Stroke, TextEdit, Vec2};

use crate::analyzer;
use crate::app::App;
use crate::constants::*;
use crate::types::*;
use crate::util::*;

mod find;
mod header;
mod lcd;
mod lyrics;
mod list;
mod status;
mod transport;
mod tree;
mod visualizer;

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.handle_messages();

        // Feed the visualizer with the samples that reach the sound card.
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
            self.volume = (self.volume + 0.05).min(1.0);
            if let Some(audio) = &self.audio {
                audio.set_volume(self.volume);
            }
        }
        if ctx.input(|input| input.key_pressed(egui::Key::ArrowDown)) {
            self.volume = (self.volume - 0.05).max(0.0);
            if let Some(audio) = &self.audio {
                audio.set_volume(self.volume);
            }
        }

        // Track end: move on.
        if self.playing {
            if let Some(audio) = &self.audio {
                if audio.finished() {
                    self.playing = false;
                    if self.repeat == RepeatMode::Track {
                        if let Some(index) = self.selection {
                            self.play_index(index);
                        } else if !self.list.is_empty() {
                            self.play_index(0);
                        }
                    } else {
                        self.next_track();
                    }
                }
            }
        }

        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(BG))
            .show(ctx, |ui| {
                ui.painter().rect_filled(ui.max_rect(), 0.0, BG);

                // The panel keeps the full window rect, so inset the content here.
                let content = ui.max_rect().shrink(8.0);
                let mut ui = ui.new_child(egui::UiBuilder::new().max_rect(content));
                ui.set_clip_rect(content);

                let mut action = self.draw_header(&mut ui);

                // Two columns: the library tree and the track list on the
                // left, the track display and the visualizer on the right.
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

                let area = right.available_rect_before_wrap();
                right.painter().rect_filled(area, 0.0, BG);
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

                let mut vis_ui = right.new_child(egui::UiBuilder::new().max_rect(vis_rect));
                self.draw_visualizer(&mut vis_ui);
                let mut lyrics_ui = right.new_child(egui::UiBuilder::new().max_rect(lyrics_rect));
                self.draw_lyrics(&mut lyrics_ui);
                let mut bottom_ui = right.new_child(egui::UiBuilder::new().max_rect(bottom_rect));
                self.draw_lcd(&mut bottom_ui);
                if let Some(a) = self.draw_transport(&mut bottom_ui) {
                    action = Some(a);
                }
                self.draw_seek(&mut bottom_ui);
                self.draw_volume(&mut bottom_ui);
                self.draw_status(&mut bottom_ui);

                right.add_space(area.height());

                match action {
                    Some(Action::Play(index)) => self.play_index(index),
                    Some(Action::Toggle) => {
                        if let Some(audio) = &self.audio {
                            if self.buffering {
                                return;
                            }
                            if self.playing {
                                audio.pause();
                                self.playing = false;
                                self.status = String::from("PAUSED");
                            } else if self.current.is_some() && !audio.finished() {
                                audio.play();
                                self.playing = true;
                                self.status = String::from("PLAYING");
                            } else if self.selection.is_some() {
                                let index = self.selection.unwrap_or(0);
                                self.play_index(index);
                            } else if !self.list.is_empty() {
                                self.play_index(0);
                            }
                        }
                    }
                    Some(Action::Stop) => {
                        if let Some(audio) = &self.audio {
                            audio.stop();
                        }
                        self.playing = false;
                        self.status = String::from("STOPPED");
                    }
                    Some(Action::Next) => self.next_track(),
                    Some(Action::Prev) => self.prev_track(),
                    Some(Action::SignIn) => self.start_sign_in(),
                    Some(Action::SignOut) => self.sign_out(),
                    None => {}
                }
            });

        self.draw_auth_modal(ctx);

        // Fake spectrum bars need a steady clock.
        ctx.request_repaint_after(Duration::from_millis(60));
        self.maybe_screenshot(ctx);
    }

    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        BG.to_normalized_gamma_f32()
    }
}
