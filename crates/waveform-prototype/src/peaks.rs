//! Peak pyramid for drawing. Decoding is streamed and downsampled on the fly: an hour of audio
//! must not sit decoded in memory just to draw a few thousand columns.

use std::fs::File;
use std::path::Path;

use anyhow::{Context, Result, bail};
use symphonia::core::audio::sample::Sample;
use symphonia::core::codecs::audio::AudioDecoderOptions;
use symphonia::core::errors::Error;
use symphonia::core::formats::probe::Hint;
use symphonia::core::formats::{FormatOptions, TrackType};
use symphonia::core::io::MediaSourceStream;
use symphonia::core::meta::MetadataOptions;

/// Buckets per second. 120 gives 8 ms resolution: enough for a 1 px wide wavelet at any zoom the
/// prototype offers, small enough that an hour is 430k buckets.
pub const BUCKETS_PER_SEC: f64 = 120.0;

pub struct Peaks {
    pub duration: f64,
    /// 0 for the synthetic signal.
    pub sample_rate: u32,
    pub min: Vec<f32>,
    pub max: Vec<f32>,
    pub source: String,
}

impl Peaks {
    /// `(min, max)` at time `t`, clamped to the media.
    pub fn at(&self, t: f64) -> (f32, f32) {
        let index = (t * BUCKETS_PER_SEC).max(0.0) as usize;
        match (self.min.get(index), self.max.get(index)) {
            (Some(min), Some(max)) => (*min, *max),
            _ => (0.0, 0.0),
        }
    }

    /// Loudest peak in `[from, to]`, for the overview rail.
    pub fn range(&self, from: f64, to: f64) -> (f32, f32) {
        let start = (from * BUCKETS_PER_SEC).max(0.0) as usize;
        let end = ((to * BUCKETS_PER_SEC).max(0.0) as usize).min(self.min.len());
        if start >= end {
            return (0.0, 0.0);
        }
        let mut lo = 0.0f32;
        let mut hi = 0.0f32;
        for index in start..end {
            lo = lo.min(self.min[index]);
            hi = hi.max(self.max[index]);
        }
        (lo, hi)
    }
}

pub fn load(path: &Path) -> Result<Peaks> {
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

    let mut sample_rate = 0u32;
    let mut channels = 0usize;
    let mut buckets = Accumulator::default();
    let mut frames = 0u64;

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
            // A damaged packet is not a reason to lose the whole file.
            Err(Error::DecodeError(_)) => continue,
            Err(err) => return Err(err).context("decoding an audio packet"),
        };
        if sample_rate == 0 {
            sample_rate = audio.spec().rate();
            channels = audio.spec().channels().count();
            buckets.set_rate(sample_rate);
        }
        let mut interleaved = vec![f32::MID; audio.samples_interleaved()];
        audio.copy_to_slice_interleaved(&mut interleaved);
        for frame in interleaved.chunks(channels.max(1)) {
            let mono = frame.iter().copied().sum::<f32>() / channels.max(1) as f32;
            buckets.push(mono);
        }
        frames += audio.frames() as u64;
    }

    if sample_rate == 0 {
        bail!("decoder produced no audio");
    }
    let duration = frames as f64 / f64::from(sample_rate);
    Ok(Peaks {
        duration,
        sample_rate,
        min: buckets.min,
        max: buckets.max,
        source: path
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_else(|| path.display().to_string()),
    })
}

#[derive(Default)]
struct Accumulator {
    sample_rate: u32,
    /// Bucket length in samples, fractional so slow rates do not drift.
    step: f64,
    position: f64,
    min: Vec<f32>,
    max: Vec<f32>,
    current_min: f32,
    current_max: f32,
    current_len: u32,
}

impl Accumulator {
    fn set_rate(&mut self, sample_rate: u32) {
        self.sample_rate = sample_rate;
        self.step = f64::from(sample_rate) / BUCKETS_PER_SEC;
        self.reset_bucket();
    }

    fn reset_bucket(&mut self) {
        self.current_min = 0.0;
        self.current_max = 0.0;
        self.current_len = 0;
    }

    fn push(&mut self, sample: f32) {
        if self.step <= 0.0 {
            return;
        }
        self.current_min = self.current_min.min(sample);
        self.current_max = self.current_max.max(sample);
        self.current_len += 1;
        self.position += 1.0;
        if self.position >= self.step {
            self.position -= self.step;
            self.flush();
        }
    }

    fn flush(&mut self) {
        if self.current_len == 0 {
            return;
        }
        self.min.push(self.current_min);
        self.max.push(self.current_max);
        self.reset_bucket();
    }
}

/// A synthetic hour when no audio is given: it must still exercise the layout (marks, structure,
/// a playhead far from the start), so it carries a piano-ish envelope instead of noise.
pub fn synthetic(duration: f64, seed: u64) -> Peaks {
    let count = (duration * BUCKETS_PER_SEC) as usize;
    let mut state = seed
        .wrapping_mul(2862933555777941757)
        .wrapping_add(3037000493);
    let mut next = move || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        (state >> 11) as f64 / (1u64 << 53) as f64
    };
    let mut min = Vec::with_capacity(count);
    let mut max = Vec::with_capacity(count);
    let mut phase = 0.0f64;
    for index in 0..count {
        let t = index as f64 / BUCKETS_PER_SEC;
        // A note every 0.35s, decaying over ~0.4s, with accents on the beat.
        let beat = (t / 0.35).floor();
        let since = t - beat * 0.35;
        let accent = if (beat as u64) % 4 == 0 { 1.0 } else { 0.55 };
        let envelope = accent * (-since * 7.0).exp() * (0.55 + 0.45 * next());
        phase += 0.13;
        let wobble = 0.85 + 0.15 * (phase + (index as f64 * 0.01).sin());
        let amplitude = (envelope * wobble * 0.9).min(1.0) as f32;
        min.push(-amplitude);
        max.push(amplitude);
    }
    Peaks {
        duration,
        sample_rate: 0,
        min,
        max,
        source: format!("synthetic {duration:.0}s"),
    }
}
