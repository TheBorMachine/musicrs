use crate::app::App;
use crate::types::Action;

impl App {
    pub(crate) fn handle_action(&mut self, action: Option<Action>) {
        match action {
            Some(Action::Play(index)) => self.play_index(index),
            Some(Action::Toggle) => self.toggle_playback(),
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
}
