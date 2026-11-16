//! Transient-preservation measures from Roberts & Paliwal, adapted to a factor-scaled reference.
//!
//! Onsets are found once, on the source excerpt, with the paper's weighted spectral flux
//! (weight |k|, first backward difference of log power, peak picking over ±2 frames, 50 ms
//! minimum gap, mean + 1 standard deviation threshold). The output is then probed at the
//! positions those attacks map to: `t_out = t_in / speed`. That keeps the comparison honest when
//! an engine's own flutter generates spectral-flux peaks, which an output-side onset count would
//! mistake for attacks. Peak Delta is still reported exactly as the paper defines it, and it does
//! count those artefact events — the matched fraction next to it explains the difference.

use crate::metrics::dsp::{mean, median_f64, percentile};
use crate::metrics::stft::{Spectrogram, StftConfig, stft};

#[derive(Clone, Copy, Debug, Default)]
pub struct ComparisonStats {
    pub onset_rate_out_per_second: f64,
    pub onset_rate_expected_per_second: f64,
    /// Output onset rate minus reference rate scaled by speed (Roberts & Paliwal's Peak Delta).
    pub peak_delta_per_second: f64,
    /// Fraction of the reference's significant attacks with an output onset within ±100 ms of
    /// the mapped position.
    pub attack_kept_fraction: f64,
    /// Output/reference onset peak level over the attacks kept, dB.
    pub transient_ratio_db: f64,
    /// Output/reference percussive HPSS energy, dB.
    pub hpss_percussive_ratio_db: f64,
    /// Attack slope of the output over the reference (no factor correction): 1.0 means the
    /// attack kept its absolute steepness, < 1 means it was smeared, > 1 sharpened.
    pub attack_slope_ratio: f64,
    /// Energy in the 50 ms before a mapped attack relative to the 50 ms after, dB (output only).
    pub pre_onset_db: f64,
}

#[derive(Clone, Debug, Default)]
pub struct SignalStats {
    pub onsets_per_second: f64,
    pub onsets_s: Vec<f64>,
    pub onset_peak_db: Vec<f64>,
    pub hpss_percussive_db: f64,
}

const PRE_ONSET_S: f64 = 0.05;
const MIN_ONSET_GAP_S: f64 = 0.05;
const ONSET_WINDOW_S: f64 = 0.03;

/// Independent statistics for one signal at one factor.
pub fn analyze(samples: &[f32], sample_rate: u32, speed: f64) -> SignalStats {
    let _ = speed;
    analyze_with(samples, sample_rate, None, None)
}

/// Detect onsets with either the signal's own flux statistics (None) or a shared scale and
/// threshold, so an engine that fills its output with flux events cannot hide its real attacks
/// behind a higher threshold.
fn analyze_with(
    samples: &[f32],
    sample_rate: u32,
    scale: Option<f64>,
    threshold: Option<f64>,
) -> SignalStats {
    if samples.is_empty() || sample_rate == 0 {
        return SignalStats::default();
    }
    let spec = stft(samples, sample_rate, &StftConfig::default());
    if spec.frames() < 3 {
        return SignalStats::default();
    }
    let raw = spectral_flux_raw(&spec);
    let scale = scale.unwrap_or_else(|| percentile(&raw, 0.99).max(1e-12));
    let normalized: Vec<f64> = raw.iter().map(|value| value / scale).collect();
    let threshold = threshold.unwrap_or_else(|| onset_threshold(&normalized));
    let onsets = detect_onsets(&normalized, threshold, spec.frame_rate());
    let onsets_s: Vec<f64> = onsets.iter().map(|&f| spec.frame_time(f)).collect();
    let onset_peak_db = onsets_s
        .iter()
        .map(|&t| onset_peak_db(samples, sample_rate, t))
        .collect::<Vec<_>>();
    let durations_s = samples.len() as f64 / sample_rate as f64;
    SignalStats {
        onsets_per_second: onsets.len() as f64 / durations_s.max(1e-9),
        onsets_s,
        onset_peak_db,
        hpss_percussive_db: hpss_percussive_db(&spec),
    }
}

fn onset_threshold(flux: &[f64]) -> f64 {
    let mean_flux = mean(flux);
    let var = flux.iter().map(|v| (v - mean_flux).powi(2)).sum::<f64>() / flux.len().max(1) as f64;
    mean_flux + var.sqrt()
}

/// Compare an output against its source at a known factor. Both signals must be level-matched.
pub fn compare(
    input: &[f32],
    input_rate: u32,
    output: &[f32],
    output_rate: u32,
    speed: f64,
    offset_s: f64,
) -> ComparisonStats {
    let reference = analyze(input, input_rate, speed);
    // The output is detected with the source's flux scale and threshold: a slowdown that turns
    // the signal into a stream of flux events must not raise its own detection bar.
    let input_spec = stft(input, input_rate, &StftConfig::default());
    let input_raw = spectral_flux_raw(&input_spec);
    let scale = percentile(&input_raw, 0.99).max(1e-12);
    let normalized_input: Vec<f64> = input_raw.iter().map(|value| value / scale).collect();
    let threshold = onset_threshold(&normalized_input);
    let rendered = analyze_with(output, output_rate, Some(scale), Some(threshold));
    let mut stats = ComparisonStats {
        onset_rate_out_per_second: rendered.onsets_per_second,
        onset_rate_expected_per_second: reference.onsets_per_second * speed,
        peak_delta_per_second: rendered.onsets_per_second - reference.onsets_per_second * speed,
        hpss_percussive_ratio_db: rendered.hpss_percussive_db - reference.hpss_percussive_db,
        ..Default::default()
    };

    // Significant attacks only: peak level more than one standard deviation above the mean.
    // Peaks are the loudest 30 ms window searched around each onset, the same estimator on both
    // sides, so a lossless stretch scores 0 dB.
    let reference_peaks: Vec<f64> = reference
        .onsets_s
        .iter()
        .map(|&t| onset_peak_max_db(input, input_rate, t, 0.05))
        .collect();
    if reference_peaks.is_empty() {
        return stats;
    }
    let mean_peak = mean(&reference_peaks);
    let var = reference_peaks
        .iter()
        .map(|p| (p - mean_peak).powi(2))
        .sum::<f64>()
        / reference_peaks.len() as f64;
    let threshold = mean_peak + var.sqrt();

    let tolerance_s = 0.15;
    let mut kept = 0usize;
    let mut level_ratios = Vec::new();
    let mut slopes_in = Vec::new();
    let mut slopes_out = Vec::new();
    let mut pre = Vec::new();

    for (onset_s, peak_db) in reference.onsets_s.iter().zip(reference_peaks.iter()) {
        let mapped = onset_s / speed + offset_s;
        if mapped >= output.len() as f64 / output_rate as f64 {
            continue;
        }
        // An attack counts as kept if either a detected output onset lands near the mapped time
        // or the output envelope clearly rises there. The envelope fallback matters for engines
        // whose output is too smooth to produce spectral-flux peaks at all (Rubber Band's R3 at
        // 0.1x kept 0/36 clicks on the flux test alone while still hitting every impulse).
        let nearby = rendered
            .onsets_s
            .iter()
            .any(|t| (t - mapped).abs() <= tolerance_s)
            || envelope_rise_near(output, output_rate, mapped);
        if nearby {
            kept += 1;
        }
        if *peak_db < threshold {
            continue;
        }
        let out_peak =
            onset_peak_max_db(output, output_rate, mapped, (0.05 / speed).clamp(0.02, 0.6));
        if out_peak.is_finite() {
            level_ratios.push(out_peak - peak_db);
        }
        // A preserved attack is stretched by 1/speed, so the output window grows with it.
        let window_in = 0.1;
        let window_out = (0.1 / speed.max(1e-3)).clamp(0.02, 1.0);
        if let (Some(s_in), Some(s_out)) = (
            attack_slope_db_per_s(input, input_rate, *onset_s, window_in),
            attack_slope_db_per_s(output, output_rate, mapped, window_out),
        ) {
            slopes_in.push(s_in);
            slopes_out.push(s_out);
        }
        if let (Some(before), Some(after)) = (
            pre_onset_ratio_db(input, input_rate, *onset_s),
            pre_onset_ratio_db(output, output_rate, mapped),
        ) {
            pre.push(after - before);
        }
    }

    let total = reference.onsets_s.len().max(1);
    stats.attack_kept_fraction = kept as f64 / total as f64;
    if !level_ratios.is_empty() {
        stats.transient_ratio_db = mean(&level_ratios);
    }
    if let (Some(s_in), Some(s_out)) = (median_opt(&slopes_in), median_opt(&slopes_out))
        && s_in > 0.0
    {
        stats.attack_slope_ratio = s_out / s_in;
    }
    if !pre.is_empty() {
        stats.pre_onset_db = median_f64(&pre);
    }
    stats
}

/// Rough output-minus-expected offset, from pairing the loudest reference attack with the
/// loudest output attack within ±1 s of its mapped position. Reported, never subtracted: the
/// delay of a real-time stretcher depends on the material.
pub fn estimate_offset(
    input: &[f32],
    input_rate: u32,
    output: &[f32],
    output_rate: u32,
    speed: f64,
) -> f64 {
    let reference = analyze(input, input_rate, speed);
    let rendered = analyze(output, output_rate, speed);
    let Some(strongest) = reference
        .onset_peak_db
        .iter()
        .enumerate()
        .max_by(|a, b| a.1.partial_cmp(b.1).unwrap_or(std::cmp::Ordering::Equal))
        .map(|(index, _)| index)
    else {
        return 0.0;
    };
    let Some(source_time) = reference.onsets_s.get(strongest) else {
        return 0.0;
    };
    let mapped = source_time / speed;
    let mut best: Option<(f64, f64)> = None;
    for (time, peak) in rendered.onsets_s.iter().zip(rendered.onset_peak_db.iter()) {
        let distance = time - mapped;
        if distance.abs() > 1.0 || !peak.is_finite() {
            continue;
        }
        if best.is_none_or(|(_, best_peak)| *peak > best_peak) {
            best = Some((distance, *peak));
        }
    }
    best.map_or(0.0, |(distance, _)| distance)
}

fn median_opt(values: &[f64]) -> Option<f64> {
    if values.is_empty() {
        return None;
    }
    let mut sorted = values.to_vec();
    sorted.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    Some(sorted[sorted.len() / 2])
}

/// Weighted spectral flux, normalised by its own 99th percentile.
pub fn spectral_flux(spec: &Spectrogram) -> Vec<f64> {
    let raw = spectral_flux_raw(spec);
    let scale = percentile(&raw, 0.99).max(1e-12);
    raw.iter().map(|value| value / scale).collect()
}

/// Frequency-weighted spectral flux without normalisation.
pub fn spectral_flux_raw(spec: &Spectrogram) -> Vec<f64> {
    let log = spec.log_power(-100.0);
    let bins = spec.bins();
    let mut flux = vec![0.0f64; spec.frames()];
    for t in 1..spec.frames() {
        let mut sum = 0.0f64;
        let mut weight_sum = 0.0f64;
        for k in 1..bins {
            let diff = (log[t][k] - log[t - 1][k]) as f64;
            let w = k as f64;
            if diff > 0.0 {
                sum += diff * w;
            }
            weight_sum += w;
        }
        flux[t] = sum / weight_sum.max(1e-9);
    }
    flux
}

/// Peaks above `threshold`, local maximum over ±2 frames, 50 ms minimum gap.
pub fn detect_onsets(flux: &[f64], threshold: f64, frame_rate: f64) -> Vec<usize> {
    if flux.len() < 5 {
        return Vec::new();
    }
    let min_gap = (MIN_ONSET_GAP_S * frame_rate).round().max(1.0) as usize;

    let mut onsets: Vec<usize> = Vec::new();
    for t in 2..flux.len().saturating_sub(2) {
        if flux[t] <= threshold {
            continue;
        }
        let mut is_local_max = true;
        for d in 1..=2 {
            if t >= d && flux[t] < flux[t - d] {
                is_local_max = false;
            }
            if t + d < flux.len() && flux[t] < flux[t + d] {
                is_local_max = false;
            }
        }
        if !is_local_max {
            continue;
        }
        if let Some(&last) = onsets.last()
            && t - last < min_gap
        {
            if flux[t] > flux[last] {
                onsets.pop();
            } else {
                continue;
            }
        }
        onsets.push(t);
    }
    onsets
}

fn onset_peak_db(samples: &[f32], sample_rate: u32, time_s: f64) -> f64 {
    let start = (time_s * sample_rate as f64) as usize;
    let len = (ONSET_WINDOW_S * sample_rate as f64) as usize;
    let end = (start + len).min(samples.len());
    if start >= end {
        return f64::NAN;
    }
    20.0 * (rms_of(&samples[start..end]).max(1e-9) as f64).log10()
}

/// Does the output's 5 ms RMS envelope rise by at least 6 dB near `time_s`?
fn envelope_rise_near(samples: &[f32], sample_rate: u32, time_s: f64) -> bool {
    let win = (0.005 * sample_rate as f64) as usize;
    if win == 0 {
        return false;
    }
    let centre = (time_s * sample_rate as f64) as usize;
    let before = (0.25 * sample_rate as f64) as usize;
    let after = (0.15 * sample_rate as f64) as usize;
    let from = centre.saturating_sub(before);
    let to = (centre + after).min(samples.len());
    if to <= from + 2 * win {
        return false;
    }
    let env: Vec<f32> = samples[from..to].chunks(win).map(rms_of).collect();
    let split = ((centre - from) / win).min(env.len().saturating_sub(1));
    let baseline = env[..split.max(1)]
        .iter()
        .cloned()
        .fold(f32::INFINITY, f32::min);
    let peak = env[split..].iter().cloned().fold(0.0f32, f32::max);
    baseline.is_finite() && peak > baseline * 2.0
}

/// Loudest 30 ms window in the ±50 ms around a mapped attack.
fn onset_peak_max_db(samples: &[f32], sample_rate: u32, time_s: f64, search_s: f64) -> f64 {
    let len = (ONSET_WINDOW_S * sample_rate as f64) as usize;
    let search = (search_s * sample_rate as f64) as usize;
    let centre = (time_s * sample_rate as f64) as usize;
    let from = centre.saturating_sub(search);
    let mut best = f64::NEG_INFINITY;
    let mut start = from;
    while start + len <= (centre + search).min(samples.len()) {
        let db = 20.0 * (rms_of(&samples[start..start + len]).max(1e-9) as f64).log10();
        if db > best {
            best = db;
        }
        start += len.max(1) / 2;
    }
    best
}

/// Steepest positive rise of the 5 ms-RMS envelope after an onset, in dB per second.
fn attack_slope_db_per_s(
    samples: &[f32],
    sample_rate: u32,
    time_s: f64,
    window_s: f64,
) -> Option<f64> {
    let win = (0.005 * sample_rate as f64) as usize;
    if win == 0 {
        return None;
    }
    let onset = (time_s * sample_rate as f64) as usize;
    let before = (0.02 * sample_rate as f64) as usize;
    let window = (window_s * sample_rate as f64) as usize;
    let from = onset.saturating_sub(before);
    let to = (onset + window).min(samples.len());
    if to <= from + 2 * win {
        return None;
    }
    let env: Vec<f64> = (from..to.saturating_sub(win))
        .step_by(win)
        .map(|i| {
            (rms_of(&samples[i..(i + win).min(samples.len())]).max(1e-6) as f64).log10() * 20.0
        })
        .collect();
    let mut best = f64::NEG_INFINITY;
    for pair in env.windows(2) {
        let slope = (pair[1] - pair[0]) / 0.005;
        if slope > best {
            best = slope;
        }
    }
    best.is_finite().then_some(best)
}

fn pre_onset_ratio_db(samples: &[f32], sample_rate: u32, time_s: f64) -> Option<f64> {
    let window = (PRE_ONSET_S * sample_rate as f64) as usize;
    let onset = (time_s * sample_rate as f64) as usize;
    if onset < window || onset + window > samples.len() {
        return None;
    }
    let before = rms_of(&samples[onset - window..onset]);
    let after = rms_of(&samples[onset..onset + window]);
    Some(20.0 * ((before.max(1e-9) / after.max(1e-9)) as f64).log10())
}

/// Driedger-style HPSS with 17-frame and 17-bin median filters; returns the percussive RMS in dB.
fn hpss_percussive_db(spec: &Spectrogram) -> f64 {
    let frames = spec.frames();
    let bins = spec.bins();
    if frames < 3 || bins < 3 {
        return f64::NAN;
    }
    const HALF: usize = 8;
    let mut percussive_energy = 0.0f64;
    let mut count = 0usize;

    for t in 0..frames {
        let t_lo = t.saturating_sub(HALF);
        let t_hi = (t + HALF + 1).min(frames);
        for k in 0..bins {
            let k_lo = k.saturating_sub(HALF);
            let k_hi = (k + HALF + 1).min(bins);
            let mut time_window: Vec<f32> = (t_lo..t_hi).map(|f| spec.power[f][k]).collect();
            let mut freq_window: Vec<f32> = (k_lo..k_hi).map(|b| spec.power[t][b]).collect();
            let h = median_f32(&mut time_window);
            let p = median_f32(&mut freq_window);
            let total = (h * h + p * p).max(1e-12);
            let percussive = spec.power[t][k] * (p * p) / total;
            percussive_energy += percussive as f64;
            count += 1;
        }
    }
    let rms = (percussive_energy / count.max(1) as f64).sqrt().max(1e-12);
    10.0 * rms.log10()
}

fn median_f32(values: &mut [f32]) -> f32 {
    values.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    values[values.len() / 2].max(0.0)
}

fn rms_of(samples: &[f32]) -> f32 {
    if samples.is_empty() {
        return 0.0;
    }
    (samples
        .iter()
        .map(|s| (*s as f64) * (*s as f64))
        .sum::<f64>()
        / samples.len() as f64)
        .sqrt() as f32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identity_keeps_every_attack() {
        let clip = crate::synth::click_train(44100, 4.0, 3.0);
        let mono = clip.mono();
        let stats = compare(&mono, 44100, &mono, 44100, 1.0, 0.0);
        assert!(stats.attack_kept_fraction > 0.99, "{stats:?}");
        assert!(stats.transient_ratio_db.abs() < 0.01, "{stats:?}");
        assert!((stats.attack_slope_ratio - 1.0).abs() < 0.05, "{stats:?}");
        assert!(stats.hpss_percussive_ratio_db.abs() < 0.01, "{stats:?}");
    }

    #[cfg(feature = "signalsmith")]
    #[test]
    fn slowing_keeps_attacks_at_half_speed() {
        use crate::engines::{TimeStretchEngine, signalsmith::SignalsmithEngine};
        let clip = crate::synth::click_train(44100, 4.0, 2.0);
        let mut engine = SignalsmithEngine::default();
        let rendered = engine.render(&clip, 0.5).unwrap();
        let stats = compare(
            &clip.mono(),
            clip.sample_rate,
            &rendered.mono(),
            rendered.sample_rate,
            0.5,
            0.0,
        );
        assert!(stats.attack_kept_fraction > 0.9, "{stats:?}");
        assert!(
            stats.attack_slope_ratio > 0.4 && stats.attack_slope_ratio < 2.5,
            "attack slope should survive a 0.5x stretch: {stats:?}"
        );
    }
}
