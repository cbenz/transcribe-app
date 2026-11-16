//! Envelope-modulation depth per band: the warble and flutter measure that works on real piano.
//!
//! Recipe from the metrics note §3(b): square-law envelope per band, modulation spectrum along
//! time, then compare the output's 0.5–16 Hz energy with the reference's energy over the band
//! that maps onto it. A source modulation at `f` Hz reappears at `f × speed` in the output, so the
//! reference is read over `[0.5, 16] / speed`. Values are dB of excess modulation: 0 means the
//! engine introduced none, positive means it added flutter or wobble.

use crate::clip::AudioClip;
use crate::metrics::dsp::{fft_in_place, mean};
use crate::metrics::stft::{StftConfig, stft};

/// Band edges in Hz: bass, low-mid, mid, presence. The upper edge is clamped to Nyquist.
const BANDS: [(f64, f64); 4] = [
    (40.0, 250.0),
    (250.0, 1000.0),
    (1000.0, 4000.0),
    (4000.0, 12000.0),
];

/// Graininess lives above the fluctuation band; the research note suggests reporting it apart.
pub const GRAIN_KEY: &str = "env_mod_grain_db";

pub const BAND_KEYS: [&str; 4] = [
    "env_mod_bass_db",
    "env_mod_lowmid_db",
    "env_mod_mid_db",
    "env_mod_high_db",
];

pub fn modulation_excess_db(input: &AudioClip, output: &AudioClip, speed: f64) -> [f64; 4] {
    let config = StftConfig::default();
    let input_spec = stft(&input.mono(), input.sample_rate, &config);
    let output_spec = stft(&output.mono(), output.sample_rate, &config);
    let input_frame_rate = input_spec.frame_rate();
    let output_frame_rate = output_spec.frame_rate();
    let bin_hz = input.sample_rate as f64 / config.n_fft as f64;
    let nyquist = input.sample_rate as f64 / 2.0;

    let mut result = [f64::NAN; 4];
    for (index, (lo_hz, hi_hz)) in BANDS.iter().enumerate() {
        let hi = hi_hz.min(nyquist * 0.95);
        if hi <= *lo_hz {
            continue;
        }
        let lo_bin = ((lo_hz / bin_hz).floor() as usize).max(1);
        let hi_bin = ((hi / bin_hz).ceil() as usize).min(input_spec.bins() - 1);
        if hi_bin <= lo_bin {
            continue;
        }
        let input_env = band_envelope(&input_spec, lo_bin, hi_bin);
        let output_env = band_envelope(&output_spec, lo_bin, hi_bin);

        // Source modulations that land in the output's 0.5–16 Hz window.
        let reference_lo = (0.5 / speed).min(16.0);
        let reference_hi = (16.0 / speed).max(reference_lo + 0.2);
        let reference = band_energy(&input_env, input_frame_rate, reference_lo, reference_hi);
        let introduced = band_energy(&output_env, output_frame_rate, 0.5, 16.0);
        if reference > 1e-12 && introduced > 1e-12 {
            // Compare relative to each signal's mean envelope, so a level change does not count.
            let reference_rel =
                reference / (mean(&input_env).powi(2) * input_env.len() as f64).max(1e-12);
            let output_rel =
                introduced / (mean(&output_env).powi(2) * output_env.len() as f64).max(1e-12);
            result[index] = 10.0 * (output_rel / reference_rel).max(1e-12).log10();
        }
    }
    result
}

/// Absolute modulation depth in the 16–200 Hz band, over the wideband envelope: the graininess
/// diagnostic. Reported per render, unranked, with no reference: at 0.1x the source modulations
/// that would map into this band sit above the modulation Nyquist of the envelope analysis.
pub fn graininess_db(output: &AudioClip) -> f64 {
    let config = StftConfig::default();
    let spec = stft(&output.mono(), output.sample_rate, &config);
    let bin_hz = output.sample_rate as f64 / config.n_fft as f64;
    let lo_bin = ((20.0 / bin_hz).floor() as usize).max(1);
    let hi_bin = spec.bins() - 1;
    if hi_bin <= lo_bin {
        return f64::NAN;
    }
    let envelope = band_envelope(&spec, lo_bin, hi_bin);
    let energy = band_energy(&envelope, spec.frame_rate(), 16.0, 200.0);
    let relative = energy / (mean(&envelope).powi(2) * envelope.len() as f64).max(1e-12);
    10.0 * relative.max(1e-12).log10()
}

fn band_envelope(
    spec: &crate::metrics::stft::Spectrogram,
    lo_bin: usize,
    hi_bin: usize,
) -> Vec<f64> {
    spec.power
        .iter()
        .map(|frame| {
            frame[lo_bin..=hi_bin]
                .iter()
                .map(|p| *p as f64)
                .sum::<f64>()
                .sqrt()
        })
        .collect()
}

/// Energy of the envelope's modulation spectrum between `lo_hz` and `hi_hz`, mean removed.
fn band_energy(envelope: &[f64], frame_rate: f64, lo_hz: f64, hi_hz: f64) -> f64 {
    let n = envelope.len();
    if n < 16 || frame_rate <= 0.0 || hi_hz <= lo_hz {
        return 0.0;
    }
    let mean = mean(envelope);
    let size = (n * 4).next_power_of_two();
    let mut re = vec![0.0f64; size];
    let mut im = vec![0.0f64; size];
    for i in 0..n {
        let w = 0.5 - 0.5 * (2.0 * std::f64::consts::PI * i as f64 / n as f64).cos();
        re[i] = (envelope[i] - mean) * w;
    }
    fft_in_place(&mut re, &mut im);
    let df = frame_rate / size as f64;
    let lo = (lo_hz / df).ceil() as usize;
    let hi = ((hi_hz / df) as usize).min(size / 2);
    let mut energy = 0.0;
    for k in lo..=hi {
        energy += re[k] * re[k] + im[k] * im[k];
    }
    energy
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identity_has_no_excess_modulation() {
        let clip = crate::synth::click_train(44100, 4.0, 2.0);
        let excess = modulation_excess_db(&clip, &clip, 1.0);
        for (index, value) in excess.iter().enumerate() {
            assert!(
                value.abs() < 0.5,
                "band {index} excess {value} dB for the identity"
            );
        }
    }

    #[test]
    fn introduced_amplitude_modulation_shows_up_in_the_bass_band() {
        let sample_rate = 44100;
        let original = crate::synth::sine(110.0, sample_rate, 4.0, 0.5);
        let mut modulated = original.clone();
        for sample_index in 0..modulated.frames() {
            let t = sample_index as f64 / sample_rate as f64;
            let am = (1.0 + 0.6 * (2.0 * std::f64::consts::PI * 3.0 * t).sin()) as f32;
            modulated.data[0][sample_index] *= am;
            modulated.data[1][sample_index] *= am;
        }
        let excess = modulation_excess_db(&original, &modulated, 1.0);
        assert!(
            excess[0] > 3.0,
            "bass band excess {:?} dB should be clearly positive",
            excess
        );
    }
}
