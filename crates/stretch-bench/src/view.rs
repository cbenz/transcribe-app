//! Drawing helpers: spectrogram image, waveform peaks, colour map.

use engine::AudioClip;
use engine::metrics::stft::{StftConfig, stft};

pub struct SpectrogramImage {
    pub width: usize,
    pub height: usize,
    /// RGBA8, row 0 = lowest frequency.
    pub pixels: Vec<u8>,
}

impl SpectrogramImage {
    pub fn as_color_image(&self) -> egui::ColorImage {
        egui::ColorImage::from_rgba_unmultiplied([self.width, self.height], &self.pixels)
    }
}

/// STFT power in dB, mapped through a dark-to-heat ramp.
///
/// The image is flipped so row 0 is the top (high frequency), as egui textures expect.
pub fn spectrogram_image(clip: &AudioClip, max_hz: f64) -> SpectrogramImage {
    let mono = clip.mono();
    let spec = stft(&mono, clip.sample_rate, &StftConfig::default());
    let bin_hz = clip.sample_rate as f64 / spec.n_fft as f64;
    let max_bin = ((max_hz / bin_hz) as usize).min(spec.bins() - 1).max(2);
    let width = spec.frames().max(1);
    // Compress frequency to a perceptual-ish scale by resampling rows.
    let height = 256usize;
    let mut pixels = vec![0u8; width * height * 4];
    let powers = &spec.power;

    // Auto-scale to this excerpt: the top of the colour map is the loud bins' 99.5th percentile,
    // the bottom 70 dB below it. Fixed dB limits wash out over on quiet or loud material.
    let mut all_db: Vec<f64> = Vec::with_capacity(width * height);
    for column in powers {
        for y in 0..height {
            let t = 1.0 - y as f64 / (height - 1) as f64;
            let hz = 40.0 * (max_hz / 40.0).powf(t);
            let bin = ((hz / bin_hz).round() as usize).min(max_bin);
            let power = column.get(bin).copied().unwrap_or(0.0) as f64;
            all_db.push(10.0 * power.max(1e-12).log10());
        }
    }
    all_db.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let ceil_db = all_db[(all_db.len() as f64 * 0.999) as usize % all_db.len()];
    let floor_db = ceil_db - 85.0;

    for x in 0..width {
        let column = &powers[x.min(powers.len() - 1)];
        for y in 0..height {
            // y = 0 is the top of the image -> highest frequency, log-spaced from 40 Hz up.
            let t = 1.0 - y as f64 / (height - 1) as f64;
            let hz = 40.0 * (max_hz / 40.0).powf(t);
            let bin = ((hz / bin_hz).round() as usize).min(max_bin);
            let power = column.get(bin).copied().unwrap_or(0.0) as f64;
            let db = 10.0 * power.max(1e-12).log10();
            let norm = ((db - floor_db) / (ceil_db - floor_db)).clamp(0.0, 1.0);
            let norm = norm.powf(1.1);
            let (r, g, b) = magma(norm);
            let i = (y * width + x) * 4;
            pixels[i] = r;
            pixels[i + 1] = g;
            pixels[i + 2] = b;
            pixels[i + 3] = 255;
        }
    }

    SpectrogramImage {
        width,
        height,
        pixels,
    }
}

/// Dark-to-bright ramp: black, deep red, orange, pale yellow. Monotonic in each channel, so the
/// quiet bins stay black and the loud ones read as heat rather than as a rainbow.
fn magma(t: f64) -> (u8, u8, u8) {
    const STOPS: [(f64, f64, f64, f64); 5] = [
        (0.00, 0.00, 0.00, 0.00),
        (0.25, 0.28, 0.02, 0.09),
        (0.50, 0.62, 0.10, 0.06),
        (0.78, 0.93, 0.45, 0.07),
        (1.00, 1.00, 0.97, 0.78),
    ];
    let t = t.clamp(0.0, 1.0);
    let mut i = 0;
    while i + 1 < STOPS.len() && t > STOPS[i + 1].0 {
        i += 1;
    }
    let (t0, r0, g0, b0) = STOPS[i];
    let (t1, r1, g1, b1) = STOPS[(i + 1).min(STOPS.len() - 1)];
    let f = if (t1 - t0).abs() > 1e-9 {
        (t - t0) / (t1 - t0)
    } else {
        0.0
    };
    let r = r0 + (r1 - r0) * f;
    let g = g0 + (g1 - g0) * f;
    let b = b0 + (b1 - b0) * f;
    (
        (r * 255.0).clamp(0.0, 255.0) as u8,
        (g * 255.0).clamp(0.0, 255.0) as u8,
        (b * 255.0).clamp(0.0, 255.0) as u8,
    )
}

/// Min/max peaks per column, for the overview waveform.
pub fn waveform_peaks(clip: &AudioClip, columns: usize) -> Vec<(f32, f32)> {
    let frames = clip.frames();
    if frames == 0 || columns == 0 {
        return Vec::new();
    }
    let mono = clip.mono();
    let per_column = frames.div_ceil(columns).max(1);
    (0..columns)
        .map(|c| {
            let start = c * per_column;
            let end = (start + per_column).min(frames);
            if start >= end {
                return (0.0, 0.0);
            }
            let mut lo = 0.0f32;
            let mut hi = 0.0f32;
            for sample in &mono[start..end] {
                lo = lo.min(*sample);
                hi = hi.max(*sample);
            }
            (lo, hi)
        })
        .collect()
}
