//! The screenshot matrix: one PNG per candidate, rendered offscreen, no window on screen.
//!
//! The ticket asks for a screenshot per candidate, so the matrix is a loop rather than a hand-run
//! tour of the window. `HeadlessAppContext` + `capture_screenshot` (the path #14's spike proved)
//! gives a real render offscreen: no Xvfb, no GPU session, no focus stolen.
//!
//! Each capture comes back in device pixels (scale factor 2 here) and is halved before it is
//! written, so the committed shot is the logical size the app drew — 1200×420 — and not twice it
//! for no extra reading.
//!
//! ```sh
//! cargo test -p waveform-attacks -- --nocapture
//! ```
//!
//! Files land in `crates/waveform-attacks/shots/`, named after the state they show, so a shot
//! explains itself next to the header the app draws into it.

use std::path::PathBuf;
use std::rc::Rc;

use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{AppContext as _, HeadlessAppContext, Window, WindowHandle, px, size};

use crate::canvas::{BarNumbers, GridMode, Look, Variant};
use crate::features::{self, Features};
use crate::grid::Grid;
use crate::view::{App, Options};

const WIDTH: f32 = 1200.0;
// Four lines, not the window's full stack: the shot is about the signal and the grid that
// crosses it, and the noise of a full-height waveform makes a PNG nobody wants in a repository.
const HEIGHT: f32 = 420.0;

type Handle = WindowHandle<App>;

fn directory() -> PathBuf {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("shots");
    std::fs::create_dir_all(&path).expect("create the shots directory");
    path
}

fn open(
    cx: &mut HeadlessAppContext,
    features: Rc<Features>,
    grid: Grid,
    options: Options,
) -> Handle {
    cx.open_window(size(px(WIDTH), px(HEIGHT)), move |_, cx| {
        cx.new(|cx| App::new(features.clone(), grid, options, cx))
    })
    .expect("open a headless window")
}

fn shoot(cx: &mut HeadlessAppContext, handle: Handle, name: &str) {
    cx.update_window(handle.into(), |_, window: &mut Window, cx| {
        window.render_frame(cx)
    })
    .expect("render a frame");
    let image = cx
        .capture_screenshot(handle.into())
        .expect("offscreen rendering");
    // Device pixels back to logical: the shots are evidence to look at, not print.
    let image = image::imageops::resize(
        &image,
        WIDTH as u32,
        HEIGHT as u32,
        image::imageops::FilterType::Triangle,
    );
    let path = directory().join(format!("{name}.png"));
    // A waveform is high-frequency detail, so the default PNG settings write a megabyte a shot;
    // the best compression setting costs a second and shrinks the evidence by two thirds.
    let file = std::fs::File::create(&path).expect("create the screenshot file");
    let encoder = image::codecs::png::PngEncoder::new_with_quality(
        std::io::BufWriter::new(file),
        image::codecs::png::CompressionType::Best,
        image::codecs::png::FilterType::Sub,
    );
    image
        .write_with_encoder(encoder)
        .expect("write the screenshot");
    println!("shot: {}", path.display());
}

/// The kept drawing: body on, the plain surface, ticks in the margin, numbering on hover.
fn options(variant: Variant, grid_mode: GridMode, look: Look, zoom: f32) -> Options {
    Options {
        variant,
        grid_mode,
        bar_numbers: BarNumbers::Hover,
        look,
        zoom,
        line_height: 96.0,
        scroll: 0.0,
        pointer: None,
    }
}

fn setup() -> (HeadlessAppContext, Rc<Features>, Grid) {
    let path = std::env::var_os("WAVEFORM_ATTACKS_AUDIO")
        .map(PathBuf::from)
        .or_else(|| {
            std::env::var_os("HOME").map(|home| {
                PathBuf::from(home)
                    .join("Music/Transcription")
                    .join("Erroll Garner - Like It Is.m4a")
            })
        })
        .filter(|path| path.is_file())
        .expect("set WAVEFORM_ATTACKS_AUDIO, or keep the default recording in place");
    let features = Rc::new(features::load(&path).expect("decode the recording"));
    let grid = Grid::detect(&features);

    let mut cx = HeadlessAppContext::with_platform(
        gpui_kit::platform::current_platform(true).text_system(),
        std::sync::Arc::new(gpui_kit::assets::Assets),
        gpui_kit::platform::current_headless_renderer,
    );
    cx.update(gpui_kit::init);
    (cx, features, grid)
}

/// The two renderings the app's setting offers, then the three experiments that lost, all on the
/// same look and grid so only the drawing differs.
#[test]
fn every_variant() {
    let (mut cx, features, grid) = setup();
    for (name, variant) in [
        ("variant-envelope", Variant::Envelope),
        ("variant-both", Variant::EnvelopeBody),
        ("variant-onsets", Variant::EnvelopeOnsets),
        ("variant-follower", Variant::Follower),
        ("variant-bands", Variant::Bands),
    ] {
        let handle = open(
            &mut cx,
            features.clone(),
            grid,
            options(variant, GridMode::Ticks, Look::Plain, 60.0),
        );
        shoot(&mut cx, handle, name);
    }
}

/// Where the grid lines sit. The "over" case is `kept-60`, the config the prototype keeps.
#[test]
fn every_grid_mode() {
    let (mut cx, features, grid) = setup();
    for (name, mode) in [
        ("grid-over", GridMode::Over),
        ("grid-under", GridMode::Under),
        ("grid-band", GridMode::Band),
        ("grid-off", GridMode::Off),
    ] {
        let handle = open(
            &mut cx,
            features.clone(),
            grid,
            options(Variant::EnvelopeBody, mode, Look::Plain, 60.0),
        );
        shoot(&mut cx, handle, name);
    }
}

/// The kept drawing at three zooms, and the #7 look beside it at two: the judgements the ticket
/// wants made by eye, from fit zoom to the fine end where a bucket shows.
#[test]
fn kept_and_compared() {
    let (mut cx, features, grid) = setup();
    // 60 px/s is `variant-body`: the same drawing, so it is not shot twice.
    for zoom in [240.0, 600.0] {
        let handle = open(
            &mut cx,
            features.clone(),
            grid,
            options(Variant::EnvelopeBody, GridMode::Ticks, Look::Plain, zoom),
        );
        shoot(&mut cx, handle, &format!("kept-{zoom:.0}"));
    }
    for zoom in [60.0, 240.0] {
        let handle = open(
            &mut cx,
            features.clone(),
            grid,
            options(Variant::EnvelopeBody, GridMode::Ticks, Look::Blocks, zoom),
        );
        shoot(&mut cx, handle, &format!("blocks-{zoom:.0}"));
    }
    let handle = open(
        &mut cx,
        features.clone(),
        grid,
        options(Variant::EnvelopeBody, GridMode::Ticks, Look::Plain, 240.0),
    );
    shoot(&mut cx, handle, "ticks-240");

    // The numbering, one shot per value. `on hover` needs a pointer, since no mouse is driven.
    for (name, numbers, pointer) in [
        ("numbers-always", BarNumbers::Always, None),
        ("numbers-hover", BarNumbers::Hover, Some((420.0, 140.0))),
        ("numbers-never", BarNumbers::Never, None),
    ] {
        let mut settings = options(Variant::EnvelopeBody, GridMode::Ticks, Look::Plain, 60.0);
        settings.bar_numbers = numbers;
        settings.pointer = pointer;
        let handle = open(&mut cx, features.clone(), grid, settings);
        shoot(&mut cx, handle, name);
    }
    for (name, variant) in [
        ("envelope-240", Variant::Envelope),
        ("follower-240", Variant::Follower),
    ] {
        let handle = open(
            &mut cx,
            features.clone(),
            grid,
            options(variant, GridMode::Ticks, Look::Plain, 240.0),
        );
        shoot(&mut cx, handle, name);
    }
}
