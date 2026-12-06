//! Two time-stretch streams at once: what dual playback costs.
//!
//! The bench has only ever rendered one engine at a time. The dual playhead promises two streams
//! of the same file, each at its own factor, so this measures the case the app is about to ship.
//!
//! ```sh
//! cargo run --release -p engine --example dual_streams -- "/home/cbenz/Music/.../song.m4a"
//! cargo run --release -p engine --example dual_streams            # synthetic excerpt
//! ```
//!
//! In the order the ticket asks:
//!
//! - Render cost of one stream, of two streams on the same excerpt, of two streams on two
//!   positions, and of two decoders alone. Cost is reported as a realtime factor (output
//!   seconds per wall second) and as a core fraction (`cpu / wall`).
//! - Peak RSS of the process after the dual renders.
//! - Whether a 5 ms real-time loop running alongside both renders meets its deadlines.
//! - Whether two instances are sample-exact relative to each other: run-to-run reproducibility,
//!   and the input→output delay on an impulse and on music.
//!
//! Linux-only: it reads `/proc/thread-self/schedstat` and `/proc/self/status`.

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Barrier};
use std::thread;
use std::time::{Duration, Instant};

use engine::metrics::transients;
use engine::{AudioClip, TimeStretchEngine, available_engines, decode, synth};

const EXCERPT_S: f64 = 8.0;
const POS_A_S: f64 = 12.0;
const POS_B_S: f64 = 100.0;
/// The engines v1 ships ([ticket 18](https://github.com/cbenz/transcribe-app/issues/18)).
const SHIPPED: [&str; 2] = ["Signalsmith", "timestretch"];
const SPEEDS: [f64; 4] = [1.0, 0.5, 0.25, 0.1];
const CALLBACK_PERIOD: Duration = Duration::from_millis(5);
/// How many renders feed the delay statistics; run-to-run spread is itself a result.
const REPEATS: usize = 5;

fn engine_named(name: &str) -> Box<dyn TimeStretchEngine> {
    available_engines()
        .into_iter()
        .find(|engine| engine.name() == name)
        .unwrap_or_else(|| panic!("engine {name} is not compiled into this build"))
}

fn compiled(name: &str) -> bool {
    available_engines().iter().any(|e| e.name() == name)
}

/// This thread's CPU time, in nanoseconds: `/proc/thread-self/schedstat` field 0.
fn thread_cpu_ns() -> u64 {
    std::fs::read_to_string("/proc/thread-self/schedstat")
        .ok()
        .and_then(|s| s.split_whitespace().next().and_then(|f| f.parse().ok()))
        .unwrap_or(0)
}

/// Current resident set, in KiB.
fn current_rss_kib() -> u64 {
    let status = std::fs::read_to_string("/proc/self/status").unwrap_or_default();
    status
        .lines()
        .find_map(|line| line.strip_prefix("VmRSS:"))
        .and_then(|rest| rest.split_whitespace().next().and_then(|f| f.parse().ok()))
        .unwrap_or(0)
}

/// Process peak resident set, in KiB, since start: a high-water mark, not a per-run cost.
fn peak_rss_kib() -> u64 {
    let status = std::fs::read_to_string("/proc/self/status").unwrap_or_default();
    status
        .lines()
        .find_map(|line| line.strip_prefix("VmHWM:"))
        .and_then(|rest| rest.split_whitespace().next().and_then(|f| f.parse().ok()))
        .unwrap_or(0)
}

/// How late a real-time thread's 5 ms wake-ups land while both streams render.
#[derive(Default)]
struct CallbackStats {
    max_late: Duration,
    overruns: u64,
}

/// One unit of work, measured on its own thread so its CPU time is separable.
enum Job {
    Render {
        engine: &'static str,
        speed: f64,
        clip: Arc<AudioClip>,
    },
    Decode {
        path: PathBuf,
        start_frame: usize,
        frames: usize,
    },
}

struct JobOut {
    clip: Option<AudioClip>,
    wall: Duration,
    cpu: Duration,
    /// Seconds of audio produced or decoded, for a realtime factor.
    audio_seconds: f64,
}

fn run_job(job: Job, barrier: Arc<Barrier>) -> JobOut {
    barrier.wait();
    let cpu_before = thread_cpu_ns();
    let started = Instant::now();
    let (clip, audio_seconds) = match job {
        Job::Render {
            engine,
            speed,
            clip,
        } => {
            let mut engine = engine_named(engine);
            let rendered = engine.render(&clip, speed).expect("render");
            let seconds = rendered.duration_secs();
            (Some(rendered), seconds)
        }
        Job::Decode {
            path,
            start_frame,
            frames,
        } => {
            let source = decode::decode_file(&path).expect("decode");
            let clip = source.excerpt(start_frame, frames);
            let seconds = clip.duration_secs();
            (Some(clip), seconds)
        }
    };
    let wall = started.elapsed();
    let cpu = Duration::from_nanos(thread_cpu_ns().saturating_sub(cpu_before));
    JobOut {
        clip,
        wall,
        cpu,
        audio_seconds,
    }
}

/// Start every job at once, wait for all of them, and hold the 5 ms callback loop over the run.
fn run_together(jobs: Vec<Job>) -> (Vec<JobOut>, CallbackStats, Duration) {
    let stop = Arc::new(AtomicBool::new(false));
    // Main thread plus one participant per job; the monitor never waits on it.
    let barrier = Arc::new(Barrier::new(jobs.len() + 1));

    let monitor = {
        let stop = Arc::clone(&stop);
        thread::spawn(move || {
            let mut stats = CallbackStats::default();
            let mut next = Instant::now();
            while !stop.load(Ordering::Relaxed) {
                next += CALLBACK_PERIOD;
                thread::sleep(next.saturating_duration_since(Instant::now()));
                let late = Instant::now().saturating_duration_since(next);
                stats.max_late = stats.max_late.max(late);
                if late > CALLBACK_PERIOD {
                    stats.overruns += 1;
                }
            }
            stats
        })
    };

    let handles: Vec<_> = jobs
        .into_iter()
        .map(|job| {
            let barrier = Arc::clone(&barrier);
            thread::spawn(move || run_job(job, barrier))
        })
        .collect();

    let started = Instant::now();
    barrier.wait();
    let outputs: Vec<JobOut> = handles
        .into_iter()
        .map(|handle| handle.join().expect("worker thread"))
        .collect();
    let wall = started.elapsed();
    stop.store(true, Ordering::Relaxed);
    let stats = monitor.join().expect("callback monitor");
    (outputs, stats, wall)
}

fn realtime(output: &JobOut) -> f64 {
    output.audio_seconds / output.wall.as_secs_f64().max(1e-9)
}

fn core_fraction(output: &JobOut) -> f64 {
    output.cpu.as_secs_f64() / output.wall.as_secs_f64().max(1e-9)
}

fn max_abs_diff(a: &AudioClip, b: &AudioClip) -> f32 {
    if a.frames() != b.frames() || a.channels() != b.channels() {
        return f32::INFINITY;
    }
    let mut max = 0.0f32;
    for ch in 0..a.channels() {
        for i in 0..a.frames() {
            max = max.max((a.data[ch][i] - b.data[ch][i]).abs());
        }
    }
    max
}

/// An impulse at 1.0 s in silence: where does it land, in ms, against where the factor says.
fn impulse_clip(rate: u32) -> AudioClip {
    let mut clicks = synth::click_train(rate, 4.0, 1.0);
    let impulse = rate as usize;
    for channel in &mut clicks.data {
        for (i, sample) in channel.iter_mut().enumerate() {
            *sample = if i.abs_diff(impulse) < 2 { 0.9 } else { 0.0 };
        }
    }
    clicks
}

fn impulse_delay_ms(name: &str, speed: f64, rate: u32, clip: &AudioClip) -> f64 {
    let mut engine = engine_named(name);
    let rendered = engine.render(clip, speed).expect("impulse render");
    let mono = rendered.mono();
    let (peak_index, _) = mono
        .iter()
        .enumerate()
        .max_by(|a, b| a.1.abs().partial_cmp(&b.1.abs()).unwrap())
        .expect("non-empty render");
    (peak_index as f64 / rate as f64 - 1.0 / speed) * 1000.0
}

/// Loudest-onset delay on real music, the same measure the bench reports as `estimated_offset_ms`.
fn music_offset_ms(name: &str, speed: f64, clip: &AudioClip) -> f64 {
    let mut engine = engine_named(name);
    let rendered = engine.render(clip, speed).expect("music render");
    transients::estimate_offset(
        &clip.mono(),
        clip.sample_rate,
        &rendered.mono(),
        rendered.sample_rate,
        speed,
    ) * 1000.0
}

struct Spread {
    mean: f64,
    sd: f64,
    min: f64,
    max: f64,
}

fn spread(values: &[f64]) -> Spread {
    let n = values.len().max(1) as f64;
    let mean = values.iter().sum::<f64>() / n;
    let sd = (values.iter().map(|v| (v - mean).powi(2)).sum::<f64>() / n).sqrt();
    Spread {
        mean,
        sd,
        min: values.iter().copied().fold(f64::INFINITY, f64::min),
        max: values.iter().copied().fold(f64::NEG_INFINITY, f64::max),
    }
}

fn main() -> anyhow::Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let path = args.first().map(PathBuf::from);
    let (source, label) = match &path {
        Some(path) => (decode::decode_file(path)?, path.display().to_string()),
        None => (
            synth::click_train(44_100, 120.0, 2.0),
            "synthetic click train".to_string(),
        ),
    };
    let rate = source.sample_rate;
    let excerpt_frames = (EXCERPT_S * rate as f64) as usize;
    let start_a = (POS_A_S * rate as f64) as usize;
    let start_b = (POS_B_S * rate as f64) as usize;
    let clip_a = Arc::new(source.excerpt(start_a, excerpt_frames));
    let clip_b = Arc::new(source.excerpt(start_b, excerpt_frames));
    let impulse = impulse_clip(rate);

    let threads = thread::available_parallelism().map_or(0, |n| n.get());
    println!("# Two streams at once — measurements\n");
    println!("- source: {label}");
    println!(
        "- excerpt: {EXCERPT_S:.2} s at {POS_A_S:.2} s (stream A) and {POS_B_S:.2} s (stream B), \
         {rate} Hz, {} channel(s)",
        source.channels()
    );
    println!(
        "- machine: {threads} hardware threads; peak RSS before measuring {} MiB",
        peak_rss_kib() / 1024
    );
    println!(
        "- cost: `rt` is output seconds per wall second for one stream, `core` is `cpu / wall`. A \
         real-time player budgets `1 / rt` of a core per stream."
    );
    println!(
        "- the callback column is a 5 ms wake-up loop running alongside the two renders: worst \
         lateness and how many wake-ups were more than one period late."
    );
    println!("- delays are `output time - expected output time`, in ms; negative means early.");

    for name in SHIPPED {
        if !compiled(name) {
            println!("\n## {name} — not compiled into this build, skipped");
            continue;
        }
        println!("\n## {name}\n");
        println!(
            "| speed | solo rt (x) | dual same rt (x) | dual split rt (x) | core same | core split | 2 decoders rt (x) | 2 decoders core | RSS growth (MiB) | callback late (µs) | overruns |"
        );
        println!("|---|---|---|---|---|---|---|---|---|---|---|");

        for speed in SPEEDS {
            let solo = run_together(vec![Job::Render {
                engine: name,
                speed,
                clip: Arc::clone(&clip_a),
            }])
            .0
            .remove(0);

            let (same, _, _) = run_together(vec![
                Job::Render {
                    engine: name,
                    speed,
                    clip: Arc::clone(&clip_a),
                },
                Job::Render {
                    engine: name,
                    speed,
                    clip: Arc::clone(&clip_a),
                },
            ]);

            let rss_before = current_rss_kib();
            let (split, callback, _) = run_together(vec![
                Job::Render {
                    engine: name,
                    speed,
                    clip: Arc::clone(&clip_a),
                },
                Job::Render {
                    engine: name,
                    speed,
                    clip: Arc::clone(&clip_b),
                },
            ]);

            let decoders = match &path {
                Some(path) => run_together(vec![
                    Job::Decode {
                        path: path.clone(),
                        start_frame: start_a,
                        frames: excerpt_frames,
                    },
                    Job::Decode {
                        path: path.clone(),
                        start_frame: start_b,
                        frames: excerpt_frames,
                    },
                ]),
                None => (Vec::new(), CallbackStats::default(), Duration::ZERO),
            };
            let decoder_rt: Option<(f64, f64)> = (!decoders.0.is_empty()).then(|| {
                let rt = decoders.0.iter().map(realtime).sum::<f64>() / decoders.0.len() as f64;
                let cores = decoders.0.iter().map(core_fraction).sum::<f64>();
                (rt, cores)
            });

            // Growth across the dual split with both outputs still alive: two outputs at 0.1x
            // are 2 x 80 s of stereo f32, 28 MB each. Includes allocator slack, so read it as an
            // upper bound on what a second player costs.
            let rss = current_rss_kib().saturating_sub(rss_before) / 1024;
            let same_rt: Vec<f64> = same.iter().map(realtime).collect();
            let split_rt: Vec<f64> = split.iter().map(realtime).collect();
            println!(
                "| {speed:.3} | {:.1} | {:.1}/{:.1} | {:.1}/{:.1} | {:.2} | {:.2} | {} | {} | {rss} | {:.0} | {} |",
                realtime(&solo),
                same_rt[0],
                same_rt[1],
                split_rt[0],
                split_rt[1],
                same.iter().map(core_fraction).sum::<f64>(),
                split.iter().map(core_fraction).sum::<f64>(),
                decoder_rt.map_or("—".to_string(), |(rt, _)| format!("{rt:.1}")),
                decoder_rt.map_or("—".to_string(), |(_, cores)| format!("{cores:.2}")),
                callback.max_late.as_micros(),
                callback.overruns,
            );

            // Reproducibility: is a render repeatable at all, and are the two concurrent
            // instances identical to each other?
            let mut engine = engine_named(name);
            let again = engine.render(&clip_a, speed).expect("repeat render");
            let repeat_diff = max_abs_diff(same[0].clip.as_ref().unwrap(), &again);
            let pair_diff = max_abs_diff(
                same[0].clip.as_ref().unwrap(),
                same[1].clip.as_ref().unwrap(),
            );
            // Same clip, rendered while the other stream ran on other content: does a
            // neighbour change the result?
            let split_pair_diff =
                max_abs_diff(split[0].clip.as_ref().unwrap(), solo.clip.as_ref().unwrap());

            let impulse_delays: Vec<f64> = (0..REPEATS)
                .map(|_| impulse_delay_ms(name, speed, rate, &impulse))
                .collect();
            let impulse_stats = spread(&impulse_delays);
            let music_delays: Vec<f64> = (0..REPEATS.min(3))
                .map(|_| music_offset_ms(name, speed, &clip_a))
                .collect();
            let music_stats = spread(&music_delays);

            println!(
                "  - {speed:.3}x: two runs |Δ| {repeat_diff:.1e}, two concurrent instances on the same input |Δ| {pair_diff:.1e}, A beside another clip vs A alone |Δ| {split_pair_diff:.1e}; \
                 impulse delay {:.1} ± {:.1} ms [{:.1}, {:.1}]; loudest-onset delay on music {:.0} ± {:.0} ms [{:.0}, {:.0}]",
                impulse_stats.mean,
                impulse_stats.sd,
                impulse_stats.min,
                impulse_stats.max,
                music_stats.mean,
                music_stats.sd,
                music_stats.min,
                music_stats.max,
            );
        }
    }

    Ok(())
}
