//! Warble as periodic frequency modulation, measured on the F0 track of a sustained partial.
//!
//! The recipe follows the metrics note §3(a): track the instantaneous frequency of one partial,
//! report its static error against the expected pitch (tone battery only), then the AC part of
//! that track after removing the static offset and a >0.3 Hz trend: RMS and p95 in cents, plus
//! the frequency of the strongest modulation component in 0.3–20 Hz.

use crate::metrics::dsp::{fft_in_place, median_f64, percentile_sorted};
use crate::metrics::stft::{StftConfig, stft};

#[derive(Clone, Debug, Default)]
pub struct F0Track {
    /// Seconds per track sample (uniform grid).
    pub frame_rate: f64,
    pub hz: Vec<f64>,
}

impl F0Track {
    pub fn coverage(&self) -> f64 {
        if self.hz.is_empty() {
            return 0.0;
        }
        self.hz.iter().filter(|v| v.is_finite()).count() as f64 / self.hz.len() as f64
    }

    fn cents_against(&self, reference_hz: f64) -> Vec<f64> {
        self.hz
            .iter()
            .map(|hz| {
                if hz.is_finite() && *hz > 0.0 && reference_hz > 0.0 {
                    1200.0 * (hz / reference_hz).log2()
                } else {
                    f64::NAN
                }
            })
            .collect()
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct WarbleStats {
    /// Static deviation from the nominal pitch, in cents (tone battery).
    pub static_error_cents: f64,
    /// RMS of the AC part of the F0 deviation, in cents.
    pub rms_cents: f64,
    /// 95th percentile of |AC part|, in cents.
    pub p95_cents: f64,
    /// Frequency of the strongest modulation component in 0.3–20 Hz, in Hz.
    pub peak_hz: f64,
    /// Fraction of analysis frames where a partial was tracked at all.
    pub coverage: f64,
}

/// Track the strongest partial per frame, with a small continuity window to avoid octave jumps.
///
/// `n_fft` is larger than the metrics STFT: 4096 at 44.1 kHz gives 10.8 Hz bins and, with
/// parabolic interpolation on the log magnitude, well under a cent of quantisation on a stable
/// partial.
pub fn track_f0(samples: &[f32], sample_rate: u32) -> F0Track {
    let config = StftConfig {
        n_fft: 4096,
        hop: 512,
    };
    let spec = stft(samples, sample_rate, &config);
    let frame_rate = spec.frame_rate();
    let bin_hz = sample_rate as f64 / config.n_fft as f64;
    let min_bin = (50.0 / bin_hz).ceil() as usize;
    let max_bin = ((4000.0 / bin_hz) as usize).min(spec.bins() - 2);

    let mut hz = Vec::with_capacity(spec.frames());
    let mut previous: Option<f64> = None;
    for frame in 0..spec.frames() {
        let row = &spec.power[frame];
        let energy: f32 = row.iter().sum();
        if energy <= 1e-12 {
            hz.push(f64::NAN);
            continue;
        }
        // Restrict the search around the previous peak (or the whole band on the first frames).
        let (lo, hi) = match previous {
            Some(p) if p > 0.0 => {
                let lo = ((p * 0.92) / bin_hz).floor().max(min_bin as f64) as usize;
                let hi = ((p * 1.08) / bin_hz).ceil().min(max_bin as f64) as usize;
                if lo + 2 < hi {
                    (lo, hi)
                } else {
                    (min_bin, max_bin)
                }
            }
            _ => (min_bin, max_bin),
        };
        let mut peak = lo;
        for k in lo + 1..=hi {
            if row[k] > row[peak] {
                peak = k;
            }
        }
        let peak_power = row[peak];
        let mean_power = energy / row.len() as f32;
        if peak_power < mean_power * 4.0 || peak <= 1 || peak + 1 >= row.len() {
            hz.push(f64::NAN);
            continue;
        }
        // Parabolic interpolation of log magnitude around the peak.
        let l = (row[peak - 1].max(1e-20)).ln();
        let c = (row[peak].max(1e-20)).ln();
        let r = (row[peak + 1].max(1e-20)).ln();
        let denom = l - 2.0 * c + r;
        let delta = if denom.abs() > 1e-9 {
            0.5 * (l - r) / denom
        } else {
            0.0
        }
        .clamp(-0.5, 0.5);
        let f = (peak as f64 + delta as f64) * bin_hz;
        previous = Some(f);
        hz.push(f);
    }

    F0Track { frame_rate, hz }
}

/// Remove the static offset and a moving-average trend (>0.3 Hz), then measure what wobbles.
pub fn warble_stats(track: &F0Track, expected_hz: Option<f64>) -> WarbleStats {
    let coverage = track.coverage();
    let valid: Vec<f64> = track
        .hz
        .iter()
        .copied()
        .filter(|h| h.is_finite() && *h > 0.0)
        .collect();
    if valid.len() < 8 {
        return WarbleStats {
            coverage,
            ..Default::default()
        };
    }

    let median_hz = median_f64(&valid);
    let reference = expected_hz.filter(|hz| *hz > 0.0).unwrap_or(median_hz);
    let static_error_cents = 1200.0 * (median_hz / reference).log2();

    // Drop everything not measurable; the modulation analysis runs on the valid samples only.
    let mut values = Vec::with_capacity(valid.len());
    for c in track.cents_against(reference) {
        if c.is_finite() {
            values.push(c);
        }
    }
    let mean = values.iter().sum::<f64>() / values.len() as f64;
    for v in &mut values {
        *v -= mean;
    }
    let detrended = remove_moving_average(&values, trend_frames(track.frame_rate));

    let rms = (detrended.iter().map(|v| v * v).sum::<f64>() / detrended.len() as f64).sqrt();
    let mut abs = detrended.iter().map(|v| v.abs()).collect::<Vec<_>>();
    abs.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let p95 = percentile_sorted(&abs, 0.95);

    WarbleStats {
        static_error_cents,
        rms_cents: rms,
        p95_cents: p95,
        peak_hz: modulation_peak_hz(&detrended, track.frame_rate),
        coverage,
    }
}

/// A 0.3 Hz high-pass is a moving average about 3.3 s long.
fn trend_frames(frame_rate: f64) -> usize {
    ((frame_rate / 0.3).round() as usize).max(3)
}

fn remove_moving_average(values: &[f64], window: usize) -> Vec<f64> {
    let window = window.min(values.len()).max(1);
    let half = window / 2;
    (0..values.len())
        .map(|i| {
            let lo = i.saturating_sub(half);
            let hi = (i + half + 1).min(values.len());
            let mean = values[lo..hi].iter().sum::<f64>() / (hi - lo) as f64;
            values[i] - mean
        })
        .collect()
}

/// Zero-padded DFT of the detrended track, peak in 0.3–20 Hz.
fn modulation_peak_hz(values: &[f64], frame_rate: f64) -> f64 {
    let n = values.len();
    if n < 16 || frame_rate <= 0.0 {
        return 0.0;
    }
    let mut size = 1usize;
    while size < n * 8 {
        size <<= 1;
    }
    let mean = values.iter().sum::<f64>() / n as f64;
    // Hann window on the data, zero padding to `size`.
    let mut re: Vec<f64> = (0..size)
        .map(|i| {
            if i < n {
                let w = 0.5 - 0.5 * (2.0 * std::f64::consts::PI * i as f64 / n as f64).cos();
                (values[i] - mean) * w
            } else {
                0.0
            }
        })
        .collect();
    let mut im = vec![0.0f64; size];
    fft_in_place(&mut re, &mut im);

    let df = frame_rate / size as f64;
    let lo = (0.3 / df).ceil() as usize;
    let hi = ((20.0 / df) as usize).min(size / 2);
    let mut best = lo;
    for k in lo + 1..=hi {
        let power = re[k] * re[k] + im[k] * im[k];
        let best_power = re[best] * re[best] + im[best] * im[best];
        if power > best_power {
            best = k;
        }
    }
    best as f64 * df
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A 3 s sine with known FM: the estimator should recover the modulation depth.
    fn fm_tone(f0: f64, depth_cents: f64, rate_hz: f64, sample_rate: u32) -> Vec<f32> {
        let frames = (3.0 * sample_rate as f64) as usize;
        let mut phase = 0.0f64;
        let mut samples = Vec::with_capacity(frames);
        for i in 0..frames {
            let t = i as f64 / sample_rate as f64;
            let deviation = depth_cents / 1200.0 * (2.0 * std::f64::consts::PI * rate_hz * t).sin();
            let f = f0 * 2.0f64.powf(deviation);
            phase += 2.0 * std::f64::consts::PI * f / sample_rate as f64;
            samples.push((0.5 * phase.sin()) as f32);
        }
        samples
    }

    #[test]
    fn tracks_a_known_fm_depth() {
        let samples = fm_tone(440.0, 20.0, 3.0, 44100);
        let track = track_f0(&samples, 44100);
        let stats = warble_stats(&track, Some(440.0));
        // RMS of a sine of amplitude 20 cents is 20/sqrt(2) ~ 14.1 cents.
        assert!(
            (stats.rms_cents - 14.1).abs() < 4.0,
            "rms {} cents, expected ~14.1",
            stats.rms_cents
        );
        assert!((stats.peak_hz - 3.0).abs() < 0.6, "peak {}", stats.peak_hz);
    }

    #[test]
    fn amplitude_modulation_is_not_reported_as_warble() {
        let sample_rate = 44100;
        let frames = (3.0 * sample_rate as f64) as usize;
        let mut samples = Vec::with_capacity(frames);
        for i in 0..frames {
            let t = i as f64 / sample_rate as f64;
            let am = 1.0 + 0.5 * (2.0 * std::f64::consts::PI * 4.0 * t).sin();
            samples.push((0.25 * am * (2.0 * std::f64::consts::PI * 440.0 * t).sin()) as f32);
        }
        let track = track_f0(&samples, sample_rate);
        let stats = warble_stats(&track, Some(440.0));
        assert!(stats.rms_cents < 2.0, "rms {} cents", stats.rms_cents);
    }
}
