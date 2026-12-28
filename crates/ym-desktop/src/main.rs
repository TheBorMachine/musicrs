//! ym-desktop: a desktop Yandex Music player with a 2000s skin.
//!
//! Real data from the Yandex Music API and real audio playback. The look is a
//! nod to the small brushed-metal players of the early 2000s: beveled panels,
//! a green LCD, chunky buttons and a thin spectrum strip.

mod analyzer;
mod audio;
mod app;
mod constants;
mod types;
mod ui;
mod util;

use std::time::Duration;

use eframe::egui::{self};
use crate::analyzer::Analyzer;
use ym_api::{DownloadQuality, YandexMusicClient};

use crate::app::{App, DEFAULT_WAVE_PREFETCH};
use crate::types::{LaunchOptions, VisMode};
use crate::util::{token_from_dotenv, token_from_file};

fn main() -> eframe::Result {
    let mut args = std::env::args().skip(1);
    let env_token = std::env::var("YM_TOKEN")
        .ok()
        .or_else(|| std::env::var("YANDEX_MUSIC_TOKEN").ok());
    let mut token: Option<String> = env_token.clone().or_else(token_from_dotenv).or_else(token_from_file);
    let mut screenshot = None;
    let mut selftest = None;
    let mut autoplay = false;
    let mut start_signin = false;
    let mut initial_mode = VisMode::Bars;
    let mut wave_prefetch = std::env::var("YM_WAVE_PREFETCH")
        .ok()
        .and_then(|value| value.parse().ok())
        .unwrap_or(DEFAULT_WAVE_PREFETCH);

    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--token" => token = args.next(),
            "--screenshot" => screenshot = args.next(),
            "--selftest" => selftest = args.next(),
            "--vis" => {
                if let Some(mode) = args.next().as_deref().and_then(VisMode::parse) {
                    initial_mode = mode;
                }
            }
            "--wave-prefetch" => {
                if let Some(value) = args.next().and_then(|value| value.parse().ok()) {
                    wave_prefetch = value;
                }
            }
            "--autoplay" => autoplay = true,
            "--signin" => start_signin = true,
            _ => {}
        }
    }

    let client = match token {
        Some(token) => YandexMusicClient::with_token(token),
        None => YandexMusicClient::anonymous(),
    };

    if let Some(track_id) = selftest {
        run_selftest(&client, &track_id);
        return Ok(());
    }

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([760.0, 820.0])
            .with_min_inner_size([640.0, 640.0])
            .with_title("ym desktop")
            .with_decorations(false)
            .with_movable_by_background(false),
        ..Default::default()
    };

    eframe::run_native(
        "ym desktop",
        options,
        Box::new(move |cc| {
            Ok(Box::new(App::new(
                cc,
                client,
                LaunchOptions {
                    screenshot,
                    autoplay,
                    initial_mode,
                    start_signin,
                    token_from_env: env_token.is_some(),
                    wave_prefetch,
                },
            )))
        }),
    )
}

fn run_selftest(client: &YandexMusicClient, track_id: &str) {
    let rt = tokio::runtime::Runtime::new().expect("tokio runtime");
    let info = match rt.block_on(client.file_info(track_id, DownloadQuality::Lossless)) {
        Ok(info) => info,
        Err(error) => {
            println!("selftest: file_info failed: {error}");
            return;
        }
    };
    println!(
        "selftest: codec={:?} bitrate={:?} quality={:?}",
        info.codec, info.bitrate, info.quality
    );
    let bytes = match rt.block_on(client.download(track_id, DownloadQuality::Lossless)) {
        Ok(bytes) => bytes,
        Err(error) => {
            println!("selftest: download failed: {error}");
            return;
        }
    };
    println!("selftest: downloaded {} KiB", bytes.len() / 1024);

    let mut audio = match audio::Audio::open() {
        Ok(audio) => audio,
        Err(error) => {
            println!("selftest: cannot open the audio device: {error}");
            return;
        }
    };
    audio.set_volume(0.0);
    match audio.play_bytes(bytes) {
        Ok(()) => println!("selftest: decoder started"),
        Err(error) => {
            println!("selftest: decode failed: {error}");
            return;
        }
    }
    std::thread::sleep(Duration::from_millis(1500));
    let position = audio.position();
    println!(
        "selftest: position after 1.5 s = {:.2} s",
        position.as_secs_f64()
    );

    // Check the visualizer path: FFT bands, waveform and levels.
    let mut analyzer = Analyzer::new();
    for _ in 0..40 {
        analyzer.update(audio.shared(), 1.0 / 60.0);
        std::thread::sleep(Duration::from_millis(16));
    }
    let peak = analyzer.levels.iter().copied().fold(0.0f32, f32::max);
    let wave = analyzer
        .wave
        .iter()
        .fold(0.0f32, |acc, value| acc.max(value.abs()));
    println!(
        "selftest: visualizer peak {:.2}, energy {:.2}, wave {:.2}, bands {:?}",
        peak,
        analyzer.energy,
        wave,
        analyzer.bands.map(|band| (band * 100.0).round() / 100.0)
    );
    audio.stop();
    println!(
        "selftest: {}",
        if position.as_millis() > 500 {
            "OK"
        } else {
            "no progress"
        }
    );
}

