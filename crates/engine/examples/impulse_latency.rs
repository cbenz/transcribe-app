//! Where does an impulse land after stretching? Measures the true input→output delay per engine.
//!
//! `cargo run --release -p engine --example impulse_latency -- 0.1`

use engine::{available_engines, synth};

fn main() -> anyhow::Result<()> {
    let speed: f64 = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "0.1".into())
        .parse()?;
    let rate = 44_100;
    let mut clicks = synth::click_train(rate, 4.0, 1.0);
    // Silence everything except one click at 1.0 s.
    for channel in &mut clicks.data {
        let impulse = (rate as f64) as usize;
        for (i, sample) in channel.iter_mut().enumerate() {
            *sample = if i.abs_diff(impulse) < 2 { 0.9 } else { 0.0 };
        }
    }
    for mut engine in available_engines() {
        let rendered = engine.render(&clicks, speed)?;
        let mono = rendered.mono();
        let (peak_index, peak) = mono
            .iter()
            .enumerate()
            .max_by(|a, b| a.1.abs().partial_cmp(&b.1.abs()).unwrap())
            .unwrap();
        let expected = 1.0 / speed;
        println!(
            "{:16} speed {speed}x: peak at {:.3} s (expected {:.3} s, delta {:+.1} ms, amp {:.3}), reported {:?}",
            engine.name(),
            peak_index as f64 / rate as f64,
            expected,
            (peak_index as f64 / rate as f64 - expected) * 1000.0,
            peak,
            engine.latency()
        );
    }
    Ok(())
}
