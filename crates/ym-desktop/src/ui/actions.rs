use crate::app::App;
use crate::types::Action;

impl App {
    pub(crate) fn handle_action(&mut self, action: Option<Action>) {
        match action {
            Some(Action::Play(index)) => self.play_index(index),
            Some(Action::Toggle) => self.toggle_action(),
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
    }

    fn toggle_action(&mut self) {
        if self.buffering || self.audio.is_none() {
            return;
        }
        if self.playing {
            if let Some(audio) = &self.audio {
                audio.pause();
            }
            self.playing = false;
            self.status = String::from("PAUSED");
            return;
        }
        let resumable = self.current.is_some()
            && self
                .audio
                .as_ref()
                .map(|audio| !audio.finished())
                .unwrap_or(false);
        if resumable {
            if let Some(audio) = &self.audio {
                audio.play();
            }
            self.playing = true;
            self.status = String::from("PLAYING");
        } else if let Some(index) = self.selection {
            self.play_index(index);
        } else if !self.list.is_empty() {
            self.play_index(0);
        }
    }
}
