//! Headless measurement run: renders every engine at every factor and writes a Markdown + CSV
//! report. This is the path the write-up quotes; the GUI shows the same numbers.

use std::fs;

use anyhow::{Context, Result, bail};
use engine::metrics::{measurements_markdown, tone_battery, tone_battery_markdown};
use engine::{
    AudioClip, MetricVector, available_engines, decode, known_engines, measure_render, synth,
};

pub struct ReportArgs {
    pub file: Option<String>,
    /// One or more excerpt start positions; each gets its own section in the report.
    pub starts_s: Vec<f64>,
    pub duration_s: f64,
    pub speeds: Vec<f64>,
    pub out: String,
    pub tones: bool,
}

impl Default for ReportArgs {
    fn default() -> Self {
        Self {
            file: default_test_file(),
            starts_s: vec![10.0],
            duration_s: 8.0,
            speeds: vec![0.1, 0.25, 0.5, 1.0],
            out: "bench-results.md".to_string(),
            tones: true,
        }
    }
}

/// The file the ticket names, when it exists on this machine.
pub fn default_test_file() -> Option<String> {
    let path = std::path::PathBuf::from(std::env::var("HOME").ok()?)
        .join("Music/Transcription/Erroll Garner - Like It Is.m4a");
    path.exists().then(|| path.display().to_string())
}

pub fn parse(args: &[String]) -> Result<ReportArgs> {
    let mut parsed = ReportArgs::default();
    let mut index = 0;
    while index < args.len() {
        let arg = args[index].as_str();
        let next = |name: &str| -> Result<String> {
            args.get(index + 1)
                .cloned()
                .with_context(|| format!("{name} needs a value"))
        };
        match arg {
            "--report" => {}
            "--file" => {
                parsed.file = Some(next("--file")?);
                index += 1;
            }
            "--start" => {
                parsed.starts_s = vec![next("--start")?.parse()?];
                index += 1;
            }
            "--starts" => {
                let raw = next("--starts")?;
                parsed.starts_s = raw
                    .split(',')
                    .map(|s| s.trim().parse::<f64>())
                    .collect::<Result<Vec<_>, _>>()
                    .with_context(|| format!("parsing --starts {raw:?}"))?;
                index += 1;
            }
            "--duration" => {
                parsed.duration_s = next("--duration")?.parse()?;
                index += 1;
            }
            "--speeds" => {
                let raw = next("--speeds")?;
                parsed.speeds = raw
                    .split(',')
                    .map(|s| s.trim().parse::<f64>())
                    .collect::<Result<Vec<_>, _>>()
                    .with_context(|| format!("parsing --speeds {raw:?}"))?;
                index += 1;
            }
            "--out" => {
                parsed.out = next("--out")?;
                index += 1;
            }
            "--no-tones" => parsed.tones = false,
            other if other.starts_with("--") => bail!("unknown flag {other}"),
            _ => {}
        }
        index += 1;
    }
    if parsed.speeds.is_empty() {
        bail!("--speeds must not be empty");
    }
    Ok(parsed)
}

pub fn run(args: &ReportArgs) -> Result<()> {
    let (clip, source_label) = load_source(args)?;
    let sample_rate = clip.sample_rate;
    println!(
        "source: {source_label} — {} Hz, {} ch, {:.2} s total",
        sample_rate,
        clip.channels(),
        clip.duration_secs()
    );

    let frames = (args.duration_s * sample_rate as f64) as usize;
    let mut windows: Vec<(f64, AudioClip, Vec<MetricVector>)> = Vec::new();
    for &start_s in &args.starts_s {
        let start_frame = (start_s * sample_rate as f64) as usize;
        let excerpt = clip.excerpt(start_frame, frames);
        println!(
            "\nexcerpt: {:.2} s at {:.2} s",
            excerpt.duration_secs(),
            start_s
        );
        let mut vectors: Vec<MetricVector> = Vec::new();
        for mut engine in available_engines() {
            for &speed in &args.speeds {
                match measure_render(engine.as_mut(), &excerpt, speed) {
                    Ok(measurement) => {
                        let vector = measurement.vector;
                        println!(
                            "{:<18} {:>5.2}x  render {:>7.2} s  {:>8.1}x realtime  attacks kept {:>5.2}  transient {:>+6.1} dB  env-mod mid {:>+6.1} dB  slope x{:>5.2}",
                            vector.engine,
                            speed,
                            vector.get("render_time_s").unwrap_or(f64::NAN),
                            vector.get("realtime_factor").unwrap_or(f64::NAN),
                            vector.get("attack_kept").unwrap_or(f64::NAN),
                            vector.get("transient_ratio_db").unwrap_or(f64::NAN),
                            vector.get("env_mod_mid_db").unwrap_or(f64::NAN),
                            vector.get("attack_slope_ratio").unwrap_or(f64::NAN),
                        );
                        vectors.push(vector);
                    }
                    Err(error) => eprintln!("{} at {speed}x failed: {error}", engine.name()),
                }
            }
        }
        if vectors.is_empty() {
            bail!("no engine produced a render at {start_s} s");
        }
        windows.push((start_s, excerpt, vectors));
    }

    // Tone battery: the only measure that names warble directly.
    let mut tone_rows = Vec::new();
    let mut tone_speeds: Vec<f64> = args.speeds.clone();
    tone_speeds.retain(|s| *s <= 1.0);
    if args.tones && !tone_speeds.is_empty() {
        for mut engine in available_engines() {
            tone_rows.extend(tone_battery(
                engine.as_mut(),
                &tone_speeds,
                &[110.0, 440.0, 1760.0],
                3.0,
                sample_rate,
            ));
        }
    }

    let mut markdown = String::new();
    markdown.push_str("# Time-stretch bench — generated measurements\n\n");
    markdown.push_str(&format!("- source: `{source_label}`\n"));
    markdown.push_str(&format!(
        "- excerpt length: {:.2} s, start positions: {}\n",
        args.duration_s,
        args.starts_s
            .iter()
            .map(|s| format!("{s:.2} s"))
            .collect::<Vec<_>>()
            .join(", ")
    ));
    markdown.push_str(&format!(
        "- sample rate: {} Hz, {} channel(s)\n",
        sample_rate,
        clip.channels()
    ));
    markdown.push_str(&format!(
        "- factors: {}\n",
        args.speeds
            .iter()
            .map(|s| format!("{s}x"))
            .collect::<Vec<_>>()
            .join(", ")
    ));
    markdown.push_str(
        "- duration_ratio is `output_duration × speed / input_duration`; 1.0 means the engine \
         produced exactly the requested duration.\n",
    );
    markdown.push_str(
        "- onset_peak_delta_per_s is the output onset rate minus the input rate scaled by speed; \
         the three transient ratios are Roberts & Paliwal's, computed after peak normalisation.\n",
    );
    markdown
        .push_str("- No score is computed and nothing is ranked: the vector is the result.\n\n");

    markdown.push_str("## Engines compiled into this binary\n\n");
    markdown.push_str("| engine | crate | licence |\n|---|---|---|\n");
    let active: Vec<&str> = available_engines().iter().map(|e| e.name()).collect();
    for (name, krate, licence) in known_engines() {
        if active.contains(name) {
            markdown.push_str(&format!("| {name} | {krate} | {licence} |\n"));
        }
    }
    for name in &active {
        if !known_engines().iter().any(|(known, _, _)| known == name) {
            markdown.push_str(&format!("| {name} | (compiled) | see crate |\n"));
        }
    }

    for (start_s, excerpt, vectors) in &windows {
        let (rms_db, centroid_hz) = window_stats(excerpt);
        markdown.push_str(&format!(
            "\n## Excerpt at {start_s:.2} s ({:.2} s long, RMS {rms_db:.1} dBFS, spectral centroid {centroid_hz:.0} Hz)\n",
            excerpt.duration_secs()
        ));
        markdown.push_str(&measurements_markdown(vectors));
    }
    if !tone_rows.is_empty() {
        markdown.push_str("\n## Tone battery\n");
        markdown.push_str(
            "\nStatic error is the median F0 deviation from the nominal tone; warble RMS and p95 \
             are the AC part of that deviation after a 0.3 Hz high-pass, in cents. The modulation \
             peak is the strongest component of the deviation between 0.3 and 20 Hz.\n",
        );
        markdown.push_str(&tone_battery_markdown(&tone_rows));
    }

    fs::write(&args.out, markdown).with_context(|| format!("writing {}", args.out))?;
    println!("\nwrote {}", args.out);

    let csv_path = args.out.replace(".md", ".csv");
    let mut csv = String::new();
    csv.push_str("engine,excerpt_start_s,speed,");
    csv.push_str(&MetricVector::to_csv_header());
    csv.push('\n');
    for (start_s, _, vectors) in &windows {
        for vector in vectors {
            csv.push_str(&vector.engine.replace(',', " "));
            csv.push(',');
            csv.push_str(&format!("{start_s:.4},{:.4},", vector.speed));
            csv.push_str(&vector.to_csv_row());
            csv.push('\n');
        }
    }
    fs::write(&csv_path, csv).with_context(|| format!("writing {csv_path}"))?;
    println!("wrote {csv_path}");
    Ok(())
}

/// Coarse description of what a window contains: loudness and spectral centroid.
fn window_stats(clip: &AudioClip) -> (f64, f64) {
    use engine::metrics::stft::{StftConfig, stft};
    let mono = clip.mono();
    let rms_db = 20.0 * (clip.rms().max(1e-9) as f64).log10();
    let spec = stft(&mono, clip.sample_rate, &StftConfig::default());
    let bin_hz = clip.sample_rate as f64 / spec.n_fft as f64;
    let mut weighted = 0.0;
    let mut total = 0.0;
    for frame in &spec.power {
        for (k, power) in frame.iter().enumerate() {
            let p = *power as f64;
            weighted += p * k as f64 * bin_hz;
            total += p;
        }
    }
    (rms_db, if total > 0.0 { weighted / total } else { 0.0 })
}

fn load_source(args: &ReportArgs) -> Result<(AudioClip, String)> {
    match &args.file {
        Some(path) => {
            let clip = decode::decode_file(std::path::Path::new(path))
                .with_context(|| format!("decoding {path}"))?;
            Ok((clip, path.clone()))
        }
        None => {
            println!("no test file found, using a synthetic excerpt");
            Ok((
                synth::synthetic_excerpt(44_100, 30.0),
                "synthetic (click train + 110 Hz tone)".to_string(),
            ))
        }
    }
}
