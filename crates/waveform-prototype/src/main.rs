//! Throwaway prototype for issue 08: what the multi-line waveform looks like, and how it behaves.
//!
//! ```sh
//! cargo run --release -p waveform-prototype                    # a real piece from ~/Music
//! cargo run --release -p waveform-prototype -- /path/song.mp3  # mp3, ogg, opus, flac, m4a, wav
//! cargo run --release -p waveform-prototype -- --synthetic     # six minutes of fake signal
//! cargo run --release -p waveform-prototype -- --info song.ogg # duration and sample rate, no GUI
//! ```
//!
//! There is no audio output: the playhead runs on a fake clock. The question is where lines break
//! and how the session marks behave across them, not what playback sounds like.

mod app;
mod layout;
mod model;
mod peaks;

use std::path::PathBuf;

use anyhow::{Context, Result, bail};

fn main() -> Result<()> {
    let mut file: Option<PathBuf> = None;
    let mut shots: Option<PathBuf> = None;
    let mut use_default_file = true;
    let mut info = false;
    let mut scene_bench = false;
    let mut duration = 360.0;

    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--shots" => {
                let dir = args.next().context("--shots needs a directory")?;
                std::fs::create_dir_all(&dir).with_context(|| format!("creating {dir}"))?;
                shots = Some(PathBuf::from(dir));
            }
            "--duration" => {
                duration = args
                    .next()
                    .context("--duration needs seconds")?
                    .parse()
                    .context("--duration takes seconds")?;
            }
            "--synthetic" => use_default_file = false,
            "--info" => info = true,
            "--scene-bench" => scene_bench = true,
            "--help" | "-h" => {
                println!(
                    "waveform-prototype [AUDIO] [--shots DIR] [--duration SECS] [--synthetic] [--info]\n\
                     \n\
                     AUDIO       any file symphonia reads (mp3, ogg, opus, flac, m4a, wav)\n\
                     --shots     write scripted screenshots (PPM) into DIR and exit\n\
                     --duration  length of the synthetic fallback, in seconds (default 360)\n\
                     --synthetic never touch the audio files, always use the synthetic signal\n\
                     --info      load the audio, print its duration, and exit\n\
                     --scene-bench  time a headless frame at five zoom levels and exit"
                );
                return Ok(());
            }
            other if other.starts_with("--") => bail!("unknown option {other}"),
            other => file = Some(PathBuf::from(other)),
        }
    }

    let path = match file.or_else(|| use_default_file.then(default_file).flatten()) {
        Some(path) => path,
        None => {
            let peaks = peaks::synthetic(duration, 42);
            if info {
                print_info(&peaks);
                return Ok(());
            }
            if scene_bench {
                app::scene_bench(peaks);
                return Ok(());
            }
            return run(app::Prototype::new(peaks), shots);
        }
    };
    let peaks = peaks::load(&path)?;
    if peaks.duration < 1.0 {
        bail!("the audio is shorter than a second");
    }
    if info {
        println!("{}", path.display());
        print_info(&peaks);
        return Ok(());
    }
    if scene_bench {
        app::scene_bench(peaks);
        return Ok(());
    }
    run(app::Prototype::new(peaks), shots)
}

fn print_info(peaks: &peaks::Peaks) {
    println!(
        "  {} · {} Hz · {:.2} s · {} peak buckets",
        peaks.source,
        if peaks.sample_rate == 0 {
            "synthetic".to_owned()
        } else {
            format!("{}", peaks.sample_rate)
        },
        peaks.duration,
        peaks.min.len()
    );
}

fn run(prototype: app::Prototype, shots: Option<PathBuf>) -> Result<()> {
    let prototype = match shots {
        Some(dir) => prototype.with_capture(dir),
        None => prototype,
    };
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1440.0, 900.0])
            .with_min_inner_size([900.0, 560.0])
            .with_title("waveform prototype — throwaway"),
        ..Default::default()
    };
    eframe::run_native(
        "waveform prototype",
        options,
        Box::new(|cc| {
            cc.egui_ctx.set_theme(egui::ThemePreference::System);
            Ok(Box::new(prototype))
        }),
    )
    .map_err(|error| anyhow::anyhow!("eframe: {error}"))?;
    Ok(())
}

/// Where a real piece might be: the bench's reference recording if it is there, otherwise the
/// largest supported file next to it. The prototype should be judged on real material.
fn default_file() -> Option<PathBuf> {
    let home = std::env::var_os("HOME")?;
    let dir = PathBuf::from(home).join("Music/Transcription");
    let reference = dir.join("Erroll Garner - Like It Is.m4a");
    if reference.is_file() {
        return Some(reference);
    }
    let mut candidates: Vec<(u64, PathBuf)> = std::fs::read_dir(&dir)
        .ok()?
        .filter_map(|entry| {
            let path = entry.ok()?.path();
            let ext = path.extension()?.to_string_lossy().to_lowercase();
            if !matches!(
                ext.as_str(),
                "wav" | "m4a" | "mp3" | "ogg" | "opus" | "flac" | "aiff"
            ) {
                return None;
            }
            let size = std::fs::metadata(&path).ok()?.len();
            Some((size, path))
        })
        .collect();
    candidates.sort_by_key(|(size, _)| std::cmp::Reverse(*size));
    candidates.into_iter().next().map(|(_, path)| path)
}

impl eframe::App for app::Prototype {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.frame(ui);
    }
}
