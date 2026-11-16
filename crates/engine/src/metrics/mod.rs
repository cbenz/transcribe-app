//! The named metric vector. Never a single score: the bench prints every artefact next to the
//! engine and factor that produced it.

pub mod dsp;
pub mod envelope;
pub mod stft;
pub mod transients;
pub mod warble;

use std::time::Duration;

use crate::clip::AudioClip;
use crate::engines::{Latency, TimeStretchEngine};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Metric {
    pub key: &'static str,
    pub value: f64,
    pub unit: &'static str,
    /// True when bigger is not better or worse but simply different — the bench ranks nothing.
    pub directional: bool,
}

#[derive(Clone, Debug, Default)]
pub struct MetricVector {
    pub engine: String,
    pub license: String,
    pub speed: f64,
    pub metrics: Vec<Metric>,
}

impl MetricVector {
    pub fn get(&self, key: &str) -> Option<f64> {
        self.metrics.iter().find(|m| m.key == key).map(|m| m.value)
    }

    fn push(&mut self, key: &'static str, value: f64, unit: &'static str, directional: bool) {
        self.metrics.push(Metric {
            key,
            value,
            unit,
            directional,
        });
    }

    pub fn to_csv_header() -> String {
        metric_keys()
            .iter()
            .map(|(key, unit)| format!("{key} [{unit}]"))
            .collect::<Vec<_>>()
            .join(",")
    }

    pub fn to_csv_row(&self) -> String {
        metric_keys()
            .iter()
            .map(|(key, _)| self.get(key).map(|v| format!("{v:.4}")).unwrap_or_default())
            .collect::<Vec<_>>()
            .join(",")
    }

    pub fn to_markdown_row(&self) -> String {
        let cells = metric_keys()
            .iter()
            .map(|(key, _)| {
                self.get(key)
                    .map(|v| format!("{v:.3}"))
                    .unwrap_or_else(|| "—".into())
            })
            .collect::<Vec<_>>();
        format!(
            "| {} | {:.3} | {} |",
            self.engine,
            self.speed,
            cells.join(" | ")
        )
    }
}

/// Column order for tables and CSV. Values are reported as named numbers, one column per name.
pub fn metric_keys() -> &'static [(&'static str, &'static str)] {
    &[
        ("realtime_factor", "x"),
        ("render_time_s", "s"),
        ("output_duration_s", "s"),
        ("duration_ratio", "out/(in/speed)"),
        ("level_gain_db", "dB"),
        ("latency_ms", "ms"),
        ("env_mod_bass_db", "dB"),
        ("env_mod_lowmid_db", "dB"),
        ("env_mod_mid_db", "dB"),
        ("env_mod_high_db", "dB"),
        ("env_mod_grain_db", "dB"),
        ("onset_rate_out_per_s", "1/s"),
        ("onset_rate_expected_per_s", "1/s"),
        ("onset_peak_delta_per_s", "1/s"),
        ("attack_kept", "fraction"),
        ("transient_ratio_db", "dB"),
        ("hpss_percussive_ratio_db", "dB"),
        ("attack_slope_ratio", "out/ref"),
        ("pre_onset_db", "dB"),
        ("estimated_offset_ms", "ms"),
    ]
}

/// Everything measured on one render of one excerpt at one factor.
pub struct RenderMeasurement {
    pub vector: MetricVector,
    pub output: AudioClip,
    pub wall_time: Duration,
}

/// Render one excerpt through one engine and measure it against the untouched excerpt.
pub fn measure_render(
    engine: &mut dyn TimeStretchEngine,
    input: &AudioClip,
    speed: f64,
) -> Result<RenderMeasurement, crate::engines::EngineError> {
    let started = std::time::Instant::now();
    let output = engine.render(input, speed)?;
    let wall_time = started.elapsed();
    let latency = engine.latency();

    // Engine delay is not constant and not always reported: Rubber Band's real-time engine moves
    // an impulse by -507 ms but a click train by -50 ms at 0.1x, and Signalsmith's `exact` is
    // already compensated. So no shift is applied here and the comparison tolerates the residual;
    // the estimate below is reported for the reader, not subtracted.
    let expected = ((input.frames() as f64) / speed).round() as usize;
    let _ = expected;
    let offset = transients::estimate_offset(
        &input.mono(),
        input.sample_rate,
        &output.mono(),
        output.sample_rate,
        speed,
    );

    let mut vector = measure(
        engine.name(),
        engine.license(),
        speed,
        input,
        &output,
        wall_time,
        latency,
    );
    vector.push("estimated_offset_ms", offset * 1000.0, "ms", false);
    Ok(RenderMeasurement {
        vector,
        output,
        wall_time,
    })
}

/// Build the metric vector for an already-rendered output. Exposed so the UI can measure a render
/// it already holds without rendering twice.
pub fn measure(
    engine_name: &str,
    license: &str,
    speed: f64,
    input: &AudioClip,
    output: &AudioClip,
    wall_time: Duration,
    latency: Option<Latency>,
) -> MetricVector {
    let mut vector = MetricVector {
        engine: engine_name.to_string(),
        license: license.to_string(),
        speed,
        metrics: Vec::new(),
    };

    let input_duration = input.duration_secs();
    let output_duration = output.duration_secs();
    let wall = wall_time.as_secs_f64().max(1e-9);

    vector.push("realtime_factor", output_duration / wall, "x", true);
    vector.push("render_time_s", wall, "s", false);
    vector.push("output_duration_s", output_duration, "s", false);
    // 1.0 means the engine produced exactly the duration asked for.
    vector.push(
        "duration_ratio",
        output_duration * speed / input_duration.max(1e-9),
        "out/(in/speed)",
        true,
    );

    // Level match before the double-ended measures; the gain itself is diagnostic.
    let (input_norm, output_norm, level_gain_db) = level_match(input, output);
    vector.push("level_gain_db", level_gain_db, "dB", false);

    vector.push(
        "latency_ms",
        latency.map_or(f64::NAN, |l| {
            l.total_frames(speed) / input.sample_rate as f64 * 1000.0
        }),
        "ms",
        false,
    );

    // Envelope modulation per band: the measure that catches flutter and slow wobble on real
    // piano, where an F0 track would follow changing notes rather than the engine's artefact.
    let modulation = envelope::modulation_excess_db(&input_norm, &output_norm, speed);
    for (key, value) in envelope::BAND_KEYS.iter().zip(modulation.iter()) {
        vector.push(key, *value, "dB", false);
    }
    vector.push(
        envelope::GRAIN_KEY,
        envelope::graininess_db(&output_norm),
        "dB",
        false,
    );

    // Transients: the source's attacks are detected once, then the output is probed at the
    // positions they map to, within a tolerance that absorbs the engine's residual delay.
    let transients = transients::compare(
        &input_norm.mono(),
        input_norm.sample_rate,
        &output_norm.mono(),
        output_norm.sample_rate,
        speed,
        0.0,
    );
    vector.push(
        "onset_rate_out_per_s",
        transients.onset_rate_out_per_second,
        "1/s",
        false,
    );
    vector.push(
        "onset_rate_expected_per_s",
        transients.onset_rate_expected_per_second,
        "1/s",
        false,
    );
    vector.push(
        "onset_peak_delta_per_s",
        transients.peak_delta_per_second,
        "1/s",
        false,
    );
    vector.push(
        "attack_kept",
        transients.attack_kept_fraction,
        "fraction",
        true,
    );
    vector.push(
        "transient_ratio_db",
        transients.transient_ratio_db,
        "dB",
        false,
    );
    vector.push(
        "hpss_percussive_ratio_db",
        transients.hpss_percussive_ratio_db,
        "dB",
        false,
    );
    // 1.0 = the attack kept its absolute steepness; <1 = smeared; >1 = sharpened.
    vector.push(
        "attack_slope_ratio",
        transients.attack_slope_ratio,
        "out/ref",
        false,
    );
    vector.push("pre_onset_db", transients.pre_onset_db, "dB", false);

    vector
}

/// Match the output level to the input (peak normalisation, same reference level).
fn level_match(input: &AudioClip, output: &AudioClip) -> (AudioClip, AudioClip, f64) {
    let mut input_norm = input.clone();
    let mut output_norm = output.clone();
    input_norm.normalize_peak(0.5);
    output_norm.normalize_peak(0.5);
    let gain_db = 20.0 * ((output.rms().max(1e-9) / input.rms().max(1e-9)) as f64).log10();
    (input_norm, output_norm, gain_db)
}

// ---------------------------------------------------------------------------------------------
// Tone battery: the only measure that names warble directly, on a synthetic sustained partial.
// ---------------------------------------------------------------------------------------------

#[derive(Clone, Debug)]
pub struct ToneRow {
    pub engine: String,
    pub speed: f64,
    pub tone_hz: f64,
    pub warble: warble::WarbleStats,
    pub realtime_factor: f64,
}

/// Render steady sines at 110, 440 and 1760 Hz through one engine at each factor and measure the
/// F0 track's deviation in cents. The modulation spectrum's peak says at which rate it wobbles.
pub fn tone_battery(
    engine: &mut dyn TimeStretchEngine,
    speeds: &[f64],
    tones_hz: &[f64],
    duration_s: f64,
    sample_rate: u32,
) -> Vec<ToneRow> {
    let mut rows = Vec::new();
    for &speed in speeds {
        for &tone_hz in tones_hz {
            let tone = crate::synth::sine(tone_hz, sample_rate, duration_s, 0.5);
            // The estimator has a small bias of its own on a low partial; measure the input
            // through the same tracker and subtract it, so the number is the engine's error.
            let reference_track = warble::track_f0(&tone.mono(), sample_rate);
            let reference = warble::warble_stats(&reference_track, Some(tone_hz));

            let started = std::time::Instant::now();
            let rendered = match engine.render(&tone, speed) {
                Ok(rendered) => rendered,
                Err(_) => continue,
            };
            let elapsed = started.elapsed().as_secs_f64().max(1e-9);
            let mut normalized = rendered.clone();
            normalized.normalize_peak(0.5);
            let track = warble::track_f0(&normalized.mono(), normalized.sample_rate);
            let mut stats = warble::warble_stats(&track, Some(tone_hz));
            stats.static_error_cents -= reference.static_error_cents;
            rows.push(ToneRow {
                engine: engine.name().to_string(),
                speed,
                tone_hz,
                warble: stats,
                realtime_factor: rendered.duration_secs() / elapsed,
            });
        }
    }
    rows
}

/// Markdown rendering of the tone battery, one table per speed.
pub fn tone_battery_markdown(rows: &[ToneRow]) -> String {
    let mut out = String::new();
    let mut speeds: Vec<f64> = rows.iter().map(|r| r.speed).collect();
    speeds.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    speeds.dedup_by(|a, b| (*a - *b).abs() < 1e-9);
    for speed in speeds {
        out.push_str(&format!(
            "\n### Tone battery at {speed:.3}x (steady sines, 3 s)\n\n"
        ));
        out.push_str(
            "| engine | tone Hz | static error (cents) | warble RMS (cents) | warble p95 (cents) | modulation peak (Hz) | coverage | realtime (x) |\n",
        );
        out.push_str("|---|---|---|---|---|---|---|---|\n");
        for row in rows.iter().filter(|r| (r.speed - speed).abs() < 1e-9) {
            out.push_str(&format!(
                "| {} | {:.0} | {:.2} | {:.2} | {:.2} | {:.2} | {:.2} | {:.1} |\n",
                row.engine,
                row.tone_hz,
                row.warble.static_error_cents,
                row.warble.rms_cents,
                row.warble.p95_cents,
                row.warble.peak_hz,
                row.warble.coverage,
                row.realtime_factor,
            ));
        }
    }
    out
}

/// Markdown of a full engine × factor measurement table.
pub fn measurements_markdown(vectors: &[MetricVector]) -> String {
    let mut out = String::new();
    let mut speeds: Vec<f64> = vectors.iter().map(|v| v.speed).collect();
    speeds.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    speeds.dedup_by(|a, b| (*a - *b).abs() < 1e-9);
    for speed in speeds {
        out.push_str(&format!("\n### Measurements at {speed:.3}x\n\n"));
        out.push_str("| engine | speed | ");
        for (key, unit) in metric_keys() {
            out.push_str(&format!("{key} ({unit}) | "));
        }
        out.push('\n');
        out.push_str("|---|---|");
        for _ in metric_keys() {
            out.push_str("---|");
        }
        out.push('\n');
        for vector in vectors.iter().filter(|v| (v.speed - speed).abs() < 1e-9) {
            out.push_str(&vector.to_markdown_row());
            out.push('\n');
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stft_of_a_sine_peaks_at_its_frequency() {
        let clip = crate::synth::sine(440.0, 48000, 1.0, 0.5);
        let spec = stft::stft(&clip.mono(), 48000, &stft::StftConfig::default());
        let frame = &spec.power[spec.frames() / 2];
        let peak = frame
            .iter()
            .enumerate()
            .max_by(|a, b| a.1.partial_cmp(b.1).unwrap())
            .map(|(k, _)| k)
            .unwrap();
        let hz = peak as f64 * 48000.0 / spec.n_fft as f64;
        assert!((hz - 440.0).abs() < 15.0, "peak at {hz} Hz");
    }

    #[test]
    fn f0_track_of_a_pure_tone_is_flat() {
        let clip = crate::synth::sine(440.0, 44100, 2.0, 0.5);
        let track = warble::track_f0(&clip.mono(), clip.sample_rate);
        let stats = warble::warble_stats(&track, Some(440.0));
        assert!(stats.coverage > 0.9, "coverage {}", stats.coverage);
        assert!(stats.static_error_cents.abs() < 4.0);
        assert!(stats.rms_cents < 1.0, "rms {}", stats.rms_cents);
    }

    #[test]
    fn onsets_are_found_in_a_click_train() {
        let clicks = crate::synth::click_train(44100, 2.0, 4.0);
        let stats = transients::analyze(&clicks.mono(), 44100, 1.0);
        assert!(
            (stats.onsets_per_second - 4.0).abs() < 1.5,
            "{} onsets/s",
            stats.onsets_per_second
        );
    }
}
