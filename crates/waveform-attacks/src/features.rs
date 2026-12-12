//! One decode pass, 120 buckets a second, six numbers per bucket.
//!
//! The point of the crate is to compare estimators, so the decode gathers them all at once and the
//! drawing picks. Nothing here is meant for `crates/app`: a real player decodes in a stream and
//! keeps what the drawing asks for, not a fixed table.

use std::fs::File;
use std::path::Path;

use anyhow::{Context, Result, bail};
use symphonia::core::codecs::audio::AudioDecoderOptions;
use symphonia::core::errors::Error;
use symphonia::core::formats::probe::Hint;
use symphonia::core::formats::{FormatOptions, TrackType};
use symphonia::core::io::MediaSourceStream;
use symphonia::core::meta::MetadataOptions;

/// Buckets per second. 120 gives 8 ms resolution, the same grid the archive prototype used, so a
/// column at 60 px/s holds two buckets and can still show an attack.
pub const BUCKETS_PER_SEC: f64 = 120.0;

#[derive(Default)]
pub struct Features {
    pub duration: f64,
    pub sample_rate: u32,
    /// Per-bucket lowest and highest sample: today's `waveform_peaks`.
    pub min: Vec<f32>,
    pub max: Vec<f32>,
    /// Loudness body.
    pub rms: Vec<f32>,
    /// Positive rectified derivative: a cheap onset strength with no FFT.
    pub onset: Vec<f32>,
    /// Energy under 200 Hz and over 2 kHz, from two one-pole filters.
    pub low: Vec<f32>,
    pub high: Vec<f32>,
    /// `max(|min|, |max|)` through a fast-attack, slow-release follower.
    pub follower: Vec<f32>,
    /// Normalisers, so every look draws the same file at a comparable height.
    pub peak_norm: f32,
    pub rms_norm: f32,
    pub onset_norm: f32,
    pub low_norm: f32,
    pub high_norm: f32,
}

impl Features {
    pub fn buckets(&self) -> usize {
        self.max.len()
    }

    /// Loudest peak in `[from, to]`: what a pixel column covers at fit zoom.
    pub fn range(&self, from: f64, to: f64) -> (f32, f32) {
        let (start, end) = self.span(from, to);
        let mut low = 0.0f32;
        let mut high = 0.0f32;
        for index in start..end {
            low = low.min(self.min[index]);
            high = high.max(self.max[index]);
        }
        (low, high)
    }

    /// The strongest value of `series` in `[from, to]`.
    pub fn max_in(&self, series: &[f32], from: f64, to: f64) -> f32 {
        let (start, end) = self.span(from, to);
        series[start..end].iter().copied().fold(0.0, f32::max)
    }

    fn span(&self, from: f64, to: f64) -> (usize, usize) {
        let start = (from * BUCKETS_PER_SEC).max(0.0) as usize;
        let end = ((to * BUCKETS_PER_SEC).max(0.0) as usize).min(self.max.len());
        if start >= end {
            let index = start.min(self.max.len().saturating_sub(1));
            return (index, (index + 1).min(self.max.len()));
        }
        (start, end)
    }
}

pub fn load(path: &Path) -> Result<Features> {
    let file = File::open(path).with_context(|| format!("opening {}", path.display()))?;
    let mss = MediaSourceStream::new(Box::new(file), Default::default());
    let mut hint = Hint::new();
    if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
        hint.with_extension(ext);
    }
    let mut format = symphonia::default::get_probe()
        .probe(
            &hint,
            mss,
            FormatOptions::default(),
            MetadataOptions::default(),
        )
        .with_context(|| format!("probing {}", path.display()))?;
    let track = format
        .default_track(TrackType::Audio)
        .context("no audio track in file")?;
    let track_id = track.id;
    let codec_params = track
        .codec_params
        .as_ref()
        .context("audio track without codec parameters")?
        .audio()
        .context("track is not audio")?;
    let mut decoder = symphonia::default::get_codecs()
        .make_audio_decoder(codec_params, &AudioDecoderOptions::default())
        .context("building the audio decoder")?;

    let mut builder = Builder::default();
    let mut channels = 0usize;

    loop {
        let packet = match format.next_packet() {
            Ok(Some(packet)) => packet,
            Ok(None) => break,
            Err(Error::ResetRequired) => bail!("stream reset requested mid-decode"),
            Err(Error::IoError(err)) if err.kind() == std::io::ErrorKind::UnexpectedEof => break,
            Err(err) => return Err(err).context("reading the next packet"),
        };
        if packet.track_id != track_id {
            continue;
        }
        let audio = match decoder.decode(&packet) {
            Ok(audio) => audio,
            Err(Error::DecodeError(_)) => continue,
            Err(err) => return Err(err).context("decoding an audio packet"),
        };
        if builder.rate == 0 {
            builder.set_rate(audio.spec().rate());
            channels = audio.spec().channels().count();
        }
        let mut interleaved = vec![0.0f32; audio.samples_interleaved()];
        audio.copy_to_slice_interleaved(&mut interleaved);
        for frame in interleaved.chunks(channels.max(1)) {
            let mono = frame.iter().copied().sum::<f32>() / channels.max(1) as f32;
            builder.push(mono);
        }
    }

    builder.finish()
}

#[derive(Default)]
struct Builder {
    rate: u32,
    per_bucket: f64,
    sample: u64,
    bucket: usize,
    // One-pole filters, kept causal: the drawing does not care about a few samples of delay.
    a_low: f32,
    a_high: f32,
    lp_low: f32,
    lp_high: f32,
    previous: f32,
    min: f32,
    max: f32,
    squares: f64,
    onset: f64,
    low_squares: f64,
    high_squares: f64,
    count: u32,
    features: Features,
}

impl Builder {
    fn set_rate(&mut self, rate: u32) {
        self.rate = rate;
        self.per_bucket = rate as f64 / BUCKETS_PER_SEC;
        self.a_low = one_pole(200.0, rate);
        self.a_high = one_pole(2_000.0, rate);
        self.features.sample_rate = rate;
    }

    fn push(&mut self, sample: f32) {
        self.lp_low += self.a_low * (sample - self.lp_low);
        self.lp_high += self.a_high * (sample - self.lp_high);
        let high = sample - self.lp_high;
        let onset = (sample - self.previous).max(0.0) as f64;
        self.previous = sample;

        if self.count == 0 {
            self.min = sample;
            self.max = sample;
        } else {
            self.min = self.min.min(sample);
            self.max = self.max.max(sample);
        }
        self.squares += (sample as f64) * (sample as f64);
        self.onset += onset;
        self.low_squares += (self.lp_low as f64) * (self.lp_low as f64);
        self.high_squares += (high as f64) * (high as f64);
        self.count += 1;
        self.sample += 1;

        let target = (self.sample as f64 / self.per_bucket) as usize;
        if target > self.bucket {
            self.flush();
        }
    }

    fn flush(&mut self) {
        if self.count == 0 {
            return;
        }
        let n = self.count as f64;
        let f = &mut self.features;
        f.min.push(self.min);
        f.max.push(self.max);
        f.rms.push((self.squares / n).sqrt() as f32);
        f.onset.push((self.onset / n) as f32);
        f.low.push((self.low_squares / n).sqrt() as f32);
        f.high.push((self.high_squares / n).sqrt() as f32);
        self.bucket = f.max.len();
        self.min = 0.0;
        self.max = 0.0;
        self.squares = 0.0;
        self.onset = 0.0;
        self.low_squares = 0.0;
        self.high_squares = 0.0;
        self.count = 0;
    }

    fn finish(mut self) -> Result<Features> {
        self.flush();
        let mut f = self.features;
        if f.max.is_empty() {
            bail!("no audio decoded");
        }
        f.duration = f.max.len() as f64 / BUCKETS_PER_SEC;
        f.peak_norm = percentile_abs(&f.max, 0.995).max(1e-4);
        f.rms_norm = percentile(&f.rms, 0.99).max(1e-4);
        f.onset_norm = percentile(&f.onset, 0.99).max(1e-4);
        f.low_norm = percentile(&f.low, 0.99).max(1e-4);
        f.high_norm = percentile(&f.high, 0.99).max(1e-4);

        // Envelope follower: what a contour drawing would show, and the answer to "is one bucket
        // per column enough, or does an attack need a slower estimator".
        let mut value = 0.0f32;
        f.follower = Vec::with_capacity(f.max.len());
        for index in 0..f.max.len() {
            let peak = f.max[index].abs().max(f.min[index].abs());
            let attack = 0.55;
            let release = 0.045;
            let alpha = if peak > value { attack } else { release };
            value += alpha * (peak - value);
            f.follower.push(value);
        }
        Ok(f)
    }
}

fn one_pole(cutoff: f32, rate: u32) -> f32 {
    1.0 - (-std::f32::consts::TAU * cutoff / rate as f32).exp()
}

fn percentile(series: &[f32], q: f64) -> f32 {
    if series.is_empty() {
        return 0.0;
    }
    let mut sorted: Vec<f32> = series.to_vec();
    sorted.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let index = ((sorted.len() - 1) as f64 * q).round() as usize;
    sorted[index]
}

fn percentile_abs(series: &[f32], q: f64) -> f32 {
    let absolute: Vec<f32> = series.iter().map(|value| value.abs()).collect();
    percentile(&absolute, q)
}
