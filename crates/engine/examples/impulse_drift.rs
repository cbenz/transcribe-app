//! Is the engine's time mapping constant? Places three impulses and reports where each lands.
//!
//! `cargo run --release -p engine --features rubberband --example impulse_drift -- 0.1`

use engine::{available_engines, synth};

fn main() -> anyhow::Result<()> {
    let speed: f64 = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "0.1".into())
        .parse()?;
    let rate = 44_100u32;
    let positions = [0.5f64, 1.5, 3.0];
    let mut clicks = synth::click_train(rate, 4.0, 1.0);
    for channel in &mut clicks.data {
        for (i, sample) in channel.iter_mut().enumerate() {
            let t = i as f64 / rate as f64;
            *sample = if positions.iter().any(|p| (t - p).abs() < 2.0 / rate as f64) {
                0.9
            } else {
                0.0
            };
        }
    }
    for mut engine in available_engines() {
        let rendered = engine.render(&clicks, speed)?;
        let mono = rendered.mono();
        // Peak of each impulse: search a window around the expected position.
        let mut deltas = Vec::new();
        for p in positions {
            let expected = p / speed;
            let half = (0.9 * rate as f64) as usize;
            let centre = (expected * rate as f64) as usize;
            let from = centre.saturating_sub(half);
            let to = (centre + half).min(mono.len());
            let (peak, _) = mono[from..to]
                .iter()
                .enumerate()
                .max_by(|a, b| a.1.abs().partial_cmp(&b.1.abs()).unwrap())
                .unwrap();
            let observed = (from + peak) as f64 / rate as f64;
            deltas.push((observed - expected) * 1000.0);
        }
        println!(
            "{:16} {:?} ms for impulses at {:?} s",
            engine.name(),
            deltas.iter().map(|d| d.round() as i64).collect::<Vec<_>>(),
            positions
        );
    }
    Ok(())
}
