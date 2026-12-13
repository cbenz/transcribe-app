//! A beat grid, guessed from the audio.
//!
//! No tempo model exists in the app yet (ADR-0008 decides it, nothing implements it), so this
//! prototype cannot borrow one. It guesses a single tempo and phase from the onset strength and
//! says so on screen. A wrong guess is a fact about the guess, not about the drawing: `--bpm` and
//! `--offset` set the grid by hand when the ear disagrees.

use crate::features::{BUCKETS_PER_SEC, Features};

#[derive(Clone, Copy, Debug)]
pub struct Grid {
    pub bpm: f64,
    /// Time of a beat, in seconds.
    pub phase: f64,
    pub meter: u32,
    /// True when the grid was typed in rather than detected.
    pub given: bool,
}

impl Grid {
    pub fn beat(self) -> f64 {
        60.0 / self.bpm
    }

    pub fn bar(self) -> f64 {
        self.beat() * self.meter as f64
    }

    /// Which bar a time falls in, counted from 0 at the first downbeat.
    pub fn bar_index(&self, time: f64) -> i64 {
        let beats = ((time - self.phase) / self.beat()).floor() as i64;
        beats.div_euclid(self.meter as i64)
    }

    /// The bar a bar line opens. Rounded, not floored: a line's time lands a hair before its own
    /// beat, and flooring it numbers the line one bar short.
    pub fn bar_of_line(&self, time: f64) -> i64 {
        let beats = ((time - self.phase) / self.beat()).round() as i64;
        beats.div_euclid(self.meter as i64)
    }

    /// `(time, is_bar)` for every beat line in `[from, to]`.
    pub fn lines(&self, from: f64, to: f64) -> Vec<(f64, bool)> {
        let beat = self.beat();
        let mut lines = Vec::new();
        let mut index = ((from - self.phase) / beat).floor() as i64;
        loop {
            let time = self.phase + index as f64 * beat;
            if time > to {
                break;
            }
            if time >= from && time >= 0.0 {
                lines.push((time, index.rem_euclid(self.meter as i64) == 0));
            }
            index += 1;
        }
        lines
    }

    pub fn bar_starts(&self, from: f64, to: f64) -> Vec<f64> {
        self.lines(from, to)
            .into_iter()
            .filter(|(_, is_bar)| *is_bar)
            .map(|(time, _)| time)
            .collect()
    }

    pub fn from_bpm(bpm: f64, offset: f64) -> Self {
        Self {
            bpm,
            phase: offset,
            meter: 4,
            given: true,
        }
    }

    pub fn detect(features: &Features) -> Self {
        // A little tolerance: an onset rarely peaks in the bucket the comb lands in.
        let smoothed: Vec<f32> = (0..features.onset.len())
            .map(|index| {
                let lo = index.saturating_sub(2);
                let hi = (index + 3).min(features.onset.len());
                features.onset[lo..hi].iter().copied().fold(0.0, f32::max)
            })
            .collect();

        let mut best = (f64::MIN, 60.0, 0.0);
        let mut period = BUCKETS_PER_SEC * 60.0 / 190.0;
        let slowest = BUCKETS_PER_SEC * 60.0 / 70.0;
        while period <= slowest {
            let mut phase = 0.0;
            while phase < period {
                let score = comb(&smoothed, period, phase);
                if score > best.0 {
                    best = (score, period, phase);
                }
                phase += 1.0;
            }
            period += 0.5;
        }

        // Refine on a finer phase, then trust it.
        let period = best.1;
        let mut best_phase = best.2;
        let mut best_score = best.0;
        let mut phase = (best.2 - 2.0).max(0.0);
        while phase <= best.2 + 2.0 {
            let score = comb(&smoothed, period, phase);
            if score > best_score {
                best_score = score;
                best_phase = phase;
            }
            phase += 0.1;
        }

        Self {
            bpm: BUCKETS_PER_SEC * 60.0 / period,
            phase: best_phase / BUCKETS_PER_SEC,
            meter: 4,
            given: false,
        }
    }
}

/// Mean onset strength at the comb's teeth: penalising a fast period for having more of them.
fn comb(series: &[f32], period: f64, phase: f64) -> f64 {
    let mut sum = 0.0;
    let mut hits = 0.0;
    let mut index = phase;
    while (index as usize) < series.len() {
        sum += series[index as usize] as f64;
        hits += 1.0;
        index += period;
    }
    if hits == 0.0 { 0.0 } else { sum / hits }
}
