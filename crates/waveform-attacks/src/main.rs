//! Throwaway prototype for [#16]: what the waveform looks like once a beat grid is drawn over it.
//!
//! The reference is <https://robmorgan.github.io/timestretch-rs/>, which draws two colours over the
//! same columns — an outer envelope and an inner body. This crate draws that next to the #7 look,
//! over real audio, with a grid whose lines can go above the signal, under it, or behind it.
//!
//! ```sh
//! cargo run --release -p waveform-attacks -- piece.m4a
//! cargo run --release -p waveform-attacks -- piece.m4a --zoom 60 --variant 2
//! cargo run --release -p waveform-attacks -- piece.m4a --info
//! ```
//!
//! Nothing here is promoted to `crates/app`.

mod canvas;
mod features;
mod grid;
mod view;

#[cfg(test)]
mod shots;

use std::path::PathBuf;
use std::rc::Rc;

use anyhow::{Context, Result};
use canvas::{BarNumbers, GridMode, Look, Variant};
use gpui_kit::{AppContext as _, WindowBounds, WindowOptions};

struct Args {
    file: PathBuf,
    zoom: f32,
    line_height: f32,
    variant: Variant,
    grid_mode: GridMode,
    bar_numbers: BarNumbers,
    look: Look,
    bpm: Option<f64>,
    offset: Option<f64>,
    info: bool,
}

fn main() -> Result<()> {
    let args = parse()?;
    let features = features::load(&args.file)?;
    let mut grid = grid::Grid::detect(&features);
    if let Some(bpm) = args.bpm {
        grid = grid::Grid::from_bpm(bpm, args.offset.unwrap_or(grid.phase));
    }

    if args.info {
        println!("{}", args.file.display());
        println!(
            "  {:.1} s, {} Hz, {} buckets",
            features.duration,
            features.sample_rate,
            features.buckets()
        );
        println!(
            "  grid {}: {:.2} bpm, phase {:.3} s, bar {:.3} s",
            if grid.given { "typed" } else { "detected" },
            grid.bpm,
            grid.phase,
            grid.bar()
        );
        return Ok(());
    }

    let features = Rc::new(features);
    let options = view::Options {
        variant: args.variant,
        grid_mode: args.grid_mode,
        bar_numbers: args.bar_numbers,
        look: args.look,
        zoom: args.zoom,
        line_height: args.line_height,
        scroll: 0.0,
        pointer: None,
    };
    let window = WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(gpui_kit::Bounds {
            origin: gpui_kit::point(gpui_kit::px(0.0), gpui_kit::px(0.0)),
            size: gpui_kit::size(gpui_kit::px(1400.0), gpui_kit::px(860.0)),
        })),
        ..Default::default()
    };

    gpui_kit::application()
        .with_assets(gpui_kit::assets::Assets)
        .run(move |cx| {
            gpui_kit::init(cx);
            gpui_kit::open_window(window, cx, move |_window, cx| {
                cx.new(|cx| view::App::new(features.clone(), grid, options, cx))
            })
            .expect("failed to open the window");
        });
    Ok(())
}

fn parse() -> Result<Args> {
    let mut args = std::env::args().skip(1);
    let mut file = None;
    let mut parsed = Args {
        file: PathBuf::new(),
        zoom: 60.0,
        line_height: 96.0,
        variant: Variant::EnvelopeBody,
        grid_mode: GridMode::Ticks,
        bar_numbers: BarNumbers::Hover,
        look: Look::Plain,
        bpm: None,
        offset: None,
        info: false,
    };
    while let Some(arg) = args.next() {
        let mut value = |name: &str| args.next().with_context(|| format!("{name} needs a value"));
        match arg.as_str() {
            "--zoom" => parsed.zoom = value("--zoom")?.parse()?,
            "--line-height" => parsed.line_height = value("--line-height")?.parse()?,
            "--variant" => {
                parsed.variant = match value("--variant")?.as_str() {
                    "1" | "envelope" => Variant::Envelope,
                    "2" | "both" => Variant::EnvelopeBody,
                    "3" | "onsets" => Variant::EnvelopeOnsets,
                    "4" | "follower" => Variant::Follower,
                    "5" | "bands" => Variant::Bands,
                    other => anyhow::bail!("unknown variant {other}"),
                }
            }
            "--grid" => {
                parsed.grid_mode = match value("--grid")?.as_str() {
                    "over" => GridMode::Over,
                    "under" => GridMode::Under,
                    "band" => GridMode::Band,
                    "ticks" => GridMode::Ticks,
                    "off" => GridMode::Off,
                    other => anyhow::bail!("unknown grid mode {other}"),
                }
            }
            "--look" => {
                parsed.look = match value("--look")?.as_str() {
                    "blocks" => Look::Blocks,
                    "plain" => Look::Plain,
                    other => anyhow::bail!("unknown look {other}"),
                }
            }
            "--numbers" => {
                parsed.bar_numbers = match value("--numbers")?.as_str() {
                    "always" => BarNumbers::Always,
                    "hover" => BarNumbers::Hover,
                    "never" => BarNumbers::Never,
                    other => anyhow::bail!("unknown bar numbering {other}"),
                }
            }
            "--bpm" => parsed.bpm = Some(value("--bpm")?.parse()?),
            "--offset" => parsed.offset = Some(value("--offset")?.parse()?),
            "--info" => parsed.info = true,
            other if other.starts_with("--") => anyhow::bail!("unknown flag {other}"),
            other => file = Some(PathBuf::from(other)),
        }
    }
    parsed.file = match file {
        Some(file) => file,
        None => default_file().context("no audio file given, and the default is missing")?,
    };
    Ok(parsed)
}

/// The recording both earlier prototypes open: a stride piano piece with a steady pulse.
fn default_file() -> Option<PathBuf> {
    let home = std::env::var_os("HOME")?;
    let path = PathBuf::from(home)
        .join("Music/Transcription")
        .join("Erroll Garner - Like It Is.m4a");
    path.is_file().then_some(path)
}
