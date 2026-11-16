//! Sanity check on a synthetic piano-ish click train: attack preservation per engine and factor.
//!
//! `cargo run --release -p engine --features rubberband --example engines_on_clicks`

use engine::metrics::{measure_render, transients};
use engine::{available_engines, synth};

fn main() -> anyhow::Result<()> {
    let rate = 44_100;
    let clip = synth::click_train(rate, 6.0, 2.0);
    for speed in [1.0, 0.5, 0.1] {
        println!(
            "\nspeed {speed}x ({} onsets/s in the source)",
            transients::analyze(&clip.mono(), rate, speed).onsets_per_second
        );
        for mut engine in available_engines() {
            let measurement = measure_render(engine.as_mut(), &clip, speed)?;
            let v = &measurement.vector;
            let offset = engine::metrics::transients::estimate_offset(
                &clip.mono(),
                rate,
                &measurement.output.mono(),
                measurement.output.sample_rate,
                speed,
            );
            println!(
                "  {:16} kept {:>5.2}  transient {:>+6.2} dB  hpss {:>+6.2} dB  slope {:>5.2}  offset {:>+7.0} ms  dur ratio {:>6.3}",
                engine.name(),
                v.get("attack_kept").unwrap_or(f64::NAN),
                v.get("transient_ratio_db").unwrap_or(f64::NAN),
                v.get("hpss_percussive_ratio_db").unwrap_or(f64::NAN),
                v.get("attack_slope_ratio").unwrap_or(f64::NAN),
                offset * 1000.0,
                v.get("duration_ratio").unwrap_or(f64::NAN),
            );
        }
    }
    Ok(())
}
