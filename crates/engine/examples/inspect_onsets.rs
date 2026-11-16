//! Dev aid: inspect what the onset detector sees on a real render.
//!
//! `cargo run --release -p engine --example inspect_onsets -- <file> <speed> [engine]`

use std::path::Path;

use engine::metrics::dsp::{mean, percentile};
use engine::metrics::stft::{StftConfig, stft};
use engine::metrics::transients::{analyze, compare, spectral_flux};
use engine::{available_engines, decode};

fn main() -> anyhow::Result<()> {
    let mut args = std::env::args().skip(1);
    let path = args.next().expect("file");
    let speed: f64 = args.next().unwrap_or_else(|| "0.1".into()).parse()?;
    let wanted = args.next();
    let start: f64 = args.next().unwrap_or_else(|| "20".into()).parse()?;

    let clip = decode::decode_file(Path::new(&path))?;
    let rate = clip.sample_rate;
    let excerpt = clip.excerpt((start * rate as f64) as usize, (8.0 * rate as f64) as usize);
    println!("excerpt {:.2} s", excerpt.duration_secs());

    let mut engines = available_engines();
    for engine in engines.iter_mut() {
        if let Some(wanted) = &wanted
            && engine.name() != wanted
        {
            continue;
        }
        let rendered = engine.render(&excerpt, speed)?;
        println!(
            "\n{} at {speed}x: {:.2} s output",
            engine.name(),
            rendered.duration_secs()
        );
        for (label, signal) in [("input", &excerpt), ("output", &rendered)] {
            let mono = signal.mono();
            let spec = stft(&mono, signal.sample_rate, &StftConfig::default());
            let flux = spectral_flux(&spec);
            let in_range: Vec<f64> = flux.iter().copied().skip(2).collect();
            let stats = analyze(&mono, signal.sample_rate, speed);
            println!(
                "  {label}: onsets/s {:.2} ({}), flux p50 {:.4} p90 {:.4} p99 {:.4} max {:.4}, mean {:.4}",
                stats.onsets_per_second,
                stats.onsets_s.len(),
                percentile(&in_range, 0.5),
                percentile(&in_range, 0.9),
                percentile(&in_range, 0.99),
                in_range.iter().cloned().fold(0.0, f64::max),
                mean(&in_range),
            );
            let frames = spec.frames();
            let above: usize = in_range.iter().filter(|v| **v > 0.25).count();
            println!(
                "    {frames} frames, {above} frames above the fixed 0.25 level, peak level {:.2} dB",
                20.0 * (signal.peak().max(1e-9) as f64).log10()
            );
        }
        let cmp = compare(
            &excerpt.mono(),
            excerpt.sample_rate,
            &rendered.mono(),
            rendered.sample_rate,
            speed,
            0.0,
        );
        println!(
            "  compare: kept {:.2}, transient {:+.1} dB, hpss {:+.1} dB, slope x{:.2}, pre-onset {:+.1} dB",
            cmp.attack_kept_fraction,
            cmp.transient_ratio_db,
            cmp.hpss_percussive_ratio_db,
            cmp.attack_slope_ratio,
            cmp.pre_onset_db,
        );
    }
    Ok(())
}
