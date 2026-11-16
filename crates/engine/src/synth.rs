//! Signal generators: the tone battery, plus a fallback excerpt when no audio file is available.

use crate::clip::AudioClip;

/// Stereo sine at `freq`, `amp` peak.
pub fn sine(freq: f64, sample_rate: u32, duration_s: f64, amp: f32) -> AudioClip {
    let frames = (duration_s * sample_rate as f64) as usize;
    let mut clip = AudioClip::new(sample_rate, 1, frames);
    for (i, sample) in clip.data[0].iter_mut().enumerate() {
        let t = i as f64 / sample_rate as f64;
        *sample = amp * (2.0 * std::f64::consts::PI * freq * t).sin() as f32;
    }
    clip.to_stereo()
}

/// Four decaying piano-ish notes a second: harmonics with 8 ms attacks, useful when no file is
/// open. Not a substitute for the real recording; it exercises attacks and sustained partials.
pub fn click_train(sample_rate: u32, duration_s: f64, rate_hz: f64) -> AudioClip {
    let frames = (duration_s * sample_rate as f64) as usize;
    let mut clip = AudioClip::new(sample_rate, 1, frames);
    let period = (sample_rate as f64 / rate_hz.max(0.1)) as usize;
    let notes = [220.0, 277.18, 329.63, 440.0, 554.37];
    let mut note = 0;
    let mut start = 0;
    while start < frames {
        let f0 = notes[note % notes.len()];
        note += 1;
        let len = (period * 2).min(frames - start);
        for i in 0..len {
            let t = i as f64 / sample_rate as f64;
            let attack = (t / 0.008).min(1.0);
            let decay = (-t / 0.35).exp();
            let mut v = 0.0;
            for (h, amp) in [(1.0, 1.0), (2.0, 0.5), (3.0, 0.25), (4.0, 0.12)].iter() {
                v += amp * (2.0 * std::f64::consts::PI * f0 * h * t).sin();
            }
            clip.data[0][start + i] += (0.25 * attack * decay * v) as f32;
        }
        start += period;
    }
    clip.sanitize();
    clip.to_stereo()
}

/// Deterministic pseudo-random test signal: tone plus filtered noise plus clicks.
pub fn synthetic_excerpt(sample_rate: u32, duration_s: f64) -> AudioClip {
    let mut clip = click_train(sample_rate, duration_s, 1.5);
    let tones = sine(110.0, sample_rate, duration_s, 0.12);
    let frames = clip.frames().min(tones.frames());
    for ch in 0..clip.channels() {
        for i in 0..frames {
            clip.data[ch][i] += tones.data[ch][i];
        }
    }
    clip.normalize_peak(0.6);
    clip
}
