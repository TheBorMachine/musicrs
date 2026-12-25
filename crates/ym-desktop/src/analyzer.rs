//! Real audio analysis for the visualizer.
//!
//! A [`Tap`] sits inside the rodio source and copies the samples that reach the
//! sound card. The UI reads a snapshot, runs an FFT, and turns it into bands,
//! a waveform and three coarse levels for the ambience mode.

use std::collections::VecDeque;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use rodio::source::SeekError;
use rodio::{ChannelCount, SampleRate, Source};
use rustfft::num_complex::Complex;
use rustfft::FftPlanner;

/// Samples in one FFT window. 2048 at 44.1 kHz is about 46 ms.
pub const FFT_SIZE: usize = 2048;
/// Spectrum bars.
pub const BANDS: usize = 40;
/// Points in the oscilloscope line.
pub const WAVE_POINTS: usize = 256;

const HISTORY: usize = 8192;

/// Samples shared between the audio thread and the UI thread.
pub struct TapShared {
    samples: Mutex<VecDeque<f32>>,
    sample_rate: u32,
}

impl TapShared {
    pub fn new(sample_rate: u32) -> Self {
        Self {
            samples: Mutex::new(VecDeque::with_capacity(HISTORY)),
            sample_rate,
        }
    }

    fn push(&self, value: f32) {
        if let Ok(mut samples) = self.samples.lock() {
            if samples.len() == HISTORY {
                samples.pop_front();
            }
            samples.push_back(value);
        }
    }

    pub fn sample_rate(&self) -> f32 {
        self.sample_rate as f32
    }

    /// Copy up to `count` of the newest samples.
    fn tail(&self, count: usize) -> Vec<f32> {
        let Ok(samples) = self.samples.lock() else {
            return Vec::new();
        };
        let start = samples.len().saturating_sub(count);
        samples.iter().skip(start).copied().collect()
    }
}

/// Wraps a mono f32 source and copies its samples to a [`TapShared`].
pub struct Tap<S> {
    inner: S,
    shared: Arc<TapShared>,
    channels: u16,
    sum: f32,
    filled: u16,
}

impl<S> Tap<S> {
    pub fn new(inner: S, shared: Arc<TapShared>) -> Self
    where
        S: Source<Item = f32>,
    {
        Self {
            channels: inner.channels().get(),
            inner,
            shared,
            sum: 0.0,
            filled: 0,
        }
    }
}

impl<S> Iterator for Tap<S>
where
    S: Source<Item = f32>,
{
    type Item = f32;

    fn next(&mut self) -> Option<Self::Item> {
        let sample = self.inner.next()?;
        self.sum += sample;
        self.filled += 1;
        if self.filled >= self.channels.max(1) {
            self.shared.push(self.sum / self.filled as f32);
            self.sum = 0.0;
            self.filled = 0;
        }
        Some(sample)
    }
}

impl<S> Source for Tap<S>
where
    S: Source<Item = f32>,
{
    fn current_span_len(&self) -> Option<usize> {
        self.inner.current_span_len()
    }

    fn channels(&self) -> ChannelCount {
        self.inner.channels()
    }

    fn sample_rate(&self) -> SampleRate {
        self.inner.sample_rate()
    }

    fn total_duration(&self) -> Option<Duration> {
        self.inner.total_duration()
    }

    fn try_seek(&mut self, pos: Duration) -> Result<(), SeekError> {
        self.inner.try_seek(pos)
    }
}

/// Smoothed analysis result for one frame.
pub struct Analyzer {
    planner: std::sync::Arc<dyn rustfft::Fft<f32>>,
    window: Vec<f32>,
    ranges: Vec<(usize, usize)>,
    buffer: Vec<Complex<f32>>,

    /// 0..1 per band, smoothed.
    pub levels: Vec<f32>,
    /// Falling peak marker per band.
    pub peaks: Vec<f32>,
    /// -1..1 scope points.
    pub wave: Vec<f32>,
    /// Overall loudness 0..1.
    pub energy: f32,
    /// Loudness of the low, middle and high part of the spectrum.
    pub bands: [f32; 3],
}

impl Default for Analyzer {
    fn default() -> Self {
        Self::new()
    }
}

impl Analyzer {
    pub fn new() -> Self {
        let mut planner = FftPlanner::<f32>::new();
        let fft = planner.plan_fft_forward(FFT_SIZE);
        let window = (0..FFT_SIZE)
            .map(|index| {
                let x = index as f32 / (FFT_SIZE - 1) as f32;
                0.5 - 0.5 * (std::f32::consts::TAU * x).cos()
            })
            .collect();
        Self {
            planner: fft,
            window,
            ranges: band_ranges(44100.0),
            buffer: vec![Complex::default(); FFT_SIZE],
            levels: vec![0.0; BANDS],
            peaks: vec![0.0; BANDS],
            wave: vec![0.0; WAVE_POINTS],
            energy: 0.0,
            bands: [0.0; 3],
        }
    }

    /// Read the newest samples and update every value. `dt` is the frame time
    /// in seconds and keeps the decay smooth at any frame rate.
    pub fn update(&mut self, shared: &TapShared, dt: f32) {
        let rate = shared.sample_rate();
        if (rate - 44100.0).abs() > 1.0 {
            self.ranges = band_ranges(rate);
        }
        let samples = shared.tail(FFT_SIZE);
        self.update_wave(&samples);
        self.update_spectrum(&samples, dt);
    }

    /// Let everything fall to zero when no sound plays.
    pub fn decay(&mut self, dt: f32) {
        let fall = (dt * 3.0).clamp(0.0, 1.0);
        for level in &mut self.levels {
            *level *= 1.0 - fall;
        }
        for peak in &mut self.peaks {
            *peak = (*peak - fall * 0.5).max(0.0);
        }
        for point in &mut self.wave {
            *point *= 1.0 - fall;
        }
        self.energy *= 1.0 - fall;
        for band in &mut self.bands {
            *band *= 1.0 - fall;
        }
    }

    fn update_wave(&mut self, samples: &[f32]) {
        if samples.is_empty() {
            return;
        }
        let take = samples.len().min(WAVE_POINTS * 2);
        let start = samples.len() - take;
        let step = (take / WAVE_POINTS).max(1);
        for (index, point) in self.wave.iter_mut().enumerate() {
            let from = start + index * step;
            let to = (from + step).min(samples.len());
            if from >= to {
                *point = 0.0;
                continue;
            }
            // Keep the sample with the largest absolute value in this group.
            let mut best: f32 = 0.0;
            for value in &samples[from..to] {
                if value.abs() > best.abs() {
                    best = *value;
                }
            }
            *point = (best * 1.8).clamp(-1.0, 1.0);
        }
    }

    fn update_spectrum(&mut self, samples: &[f32], dt: f32) {
        if samples.len() < FFT_SIZE / 4 {
            self.decay(dt);
            return;
        }
        for (index, slot) in self.buffer.iter_mut().enumerate() {
            let value = samples
                .get(samples.len().saturating_sub(FFT_SIZE) + index)
                .copied()
                .unwrap_or(0.0);
            *slot = Complex::new(value * self.window[index], 0.0);
        }
        self.planner.process(&mut self.buffer);

        let scale = 2.0 / FFT_SIZE as f32;
        let attack = (dt * 22.0).clamp(0.0, 1.0);
        let release = (dt * 6.0).clamp(0.0, 1.0);

        let mut sum = 0.0;
        for (band, (from, to)) in self.ranges.iter().copied().enumerate() {
            let power: f32 = self.buffer[from..=to].iter().map(|bin| bin.norm()).sum();
            let count = (to - from + 1) as f32;
            let magnitude = (power / count) * scale;
            let db = 20.0 * (magnitude + 1e-9).log10();
            // -68 dB is silence for this display, 0 dB is the top.
            let target = ((db + 68.0) / 68.0).clamp(0.0, 1.0);
            let current = self.levels[band];
            self.levels[band] =
                current + (target - current) * if target > current { attack } else { release };

            let peak = self.peaks[band];
            self.peaks[band] = if self.levels[band] > peak {
                self.levels[band]
            } else {
                (peak - dt * 0.55).max(self.levels[band])
            };
            sum += self.levels[band];
        }

        self.energy = (sum / BANDS as f32).clamp(0.0, 1.0);
        self.bands = [
            average(&self.levels[0..14]),
            average(&self.levels[14..27]),
            average(&self.levels[27..BANDS]),
        ];
    }
}

fn average(values: &[f32]) -> f32 {
    if values.is_empty() {
        return 0.0;
    }
    values.iter().sum::<f32>() / values.len() as f32
}

/// Log-spaced FFT bin ranges, from 40 Hz to 16 kHz.
fn band_ranges(sample_rate: f32) -> Vec<(usize, usize)> {
    let bins = FFT_SIZE / 2;
    let low = 40.0f32;
    let high = (sample_rate / 2.0).min(16_000.0);
    let ratio = (high / low).powf(1.0 / BANDS as f32);
    let mut ranges = Vec::with_capacity(BANDS);
    let mut frequency = low;
    for _ in 0..BANDS {
        let next = frequency * ratio;
        let from = ((frequency / sample_rate) * FFT_SIZE as f32).floor() as usize;
        let to = ((next / sample_rate) * FFT_SIZE as f32).ceil() as usize;
        let from = from.clamp(1, bins - 1);
        let to = to.clamp(from, bins - 1);
        ranges.push((from, to));
        frequency = next;
    }
    ranges
}
