//! Audio output for the desktop player.
//!
//! The track is downloaded as plain MP3 bytes and decoded in memory.

use std::sync::Arc;
use std::time::Duration;

use rodio::Source;

use crate::analyzer::{Tap, TapShared};

/// Keeps the output device alive and owns the player.
pub struct Audio {
    // Must stay alive, or the sound stops.
    _device: rodio::MixerDeviceSink,
    player: rodio::Player,
    shared: Arc<TapShared>,
}

impl Audio {
    /// Open the default audio device, with the reason when it fails.
    ///
    /// `open_default_sink` asks for a fixed 50 ms buffer, and some devices
    /// reject that with "Error opening the stream with the OS". The fallback
    /// path tries every configuration the device reports, so use it directly.
    pub fn open() -> Result<Self, String> {
        let mut device = rodio::DeviceSinkBuilder::from_default_device()
            .and_then(|builder| builder.open_sink_or_fallback())
            .map_err(|error| error.to_string())?;
        device.log_on_drop(false);
        let player = rodio::Player::connect_new(device.mixer());
        Ok(Self {
            _device: device,
            player,
            shared: Arc::new(TapShared::new(44100)),
        })
    }

    /// Samples that the visualizer reads. It points at the current track.
    pub fn shared(&self) -> &Arc<TapShared> {
        &self.shared
    }

    /// Open the default audio device. `None` when the machine has no output.
    pub fn new() -> Option<Self> {
        Self::open().ok()
    }

    /// Replace the current sound with these MP3 bytes.
    ///
    /// The decoder is wrapped in a [`Tap`], so the visualizer sees the samples
    /// that go to the sound card.
    pub fn play_bytes(&mut self, bytes: Vec<u8>) -> Result<(), String> {
        let len = bytes.len() as u64;
        let decoder = rodio::decoder::DecoderBuilder::new()
            .with_data(std::io::Cursor::new(bytes))
            .with_byte_len(len)
            .build()
            .map_err(|error| error.to_string())?;
        let rate = Source::sample_rate(&decoder).get();
        let shared = Arc::new(TapShared::new(rate));
        self.shared = Arc::clone(&shared);
        let tap = Tap::new(decoder, shared);
        self.player.stop();
        self.player.append(tap);
        self.player.play();
        Ok(())
    }

    pub fn play(&self) {
        self.player.play();
    }

    pub fn pause(&self) {
        self.player.pause();
    }

    pub fn stop(&self) {
        self.player.stop();
    }

    pub fn set_volume(&self, volume: f32) {
        self.player.set_volume(volume);
    }

    pub fn position(&self) -> Duration {
        self.player.get_pos()
    }

    /// True when the queue has run out, so the track has ended.
    pub fn finished(&self) -> bool {
        self.player.empty()
    }

    pub fn seek(&self, position: Duration) {
        let _ = self.player.try_seek(position);
    }
}
