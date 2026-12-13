//! Geometry, then paint: the same split the toolkit spike uses, because GPUI has no painter.
//!
//! Paint order is the whole argument of the crate, so it is explicit here: blocks and background
//! bands are quads, the waveform is a filled path per segment, the attack ink is a path after them,
//! and grid lines are a path last (or first, when the grid goes under).

use std::rc::Rc;

use gpui_kit::*;

use crate::features::Features;
use crate::grid::Grid;

const GAP: f32 = 2.0;
const INSET: f32 = 3.0;
const BLOCK_RADIUS: f32 = 3.0;
/// A beat line closer than this reads as texture, not as a beat.
pub const BEAT_MIN_PX: f32 = 26.0;
/// A bar line survives longer, since it is the coarser unit.
pub const BAR_MIN_PX: f32 = 10.0;
/// Tick heights in the top margin, when the grid is drawn there rather than across the signal.
const TICK_TOP: f32 = 2.0;
const BAR_TICK: f32 = 9.0;
const BEAT_TICK: f32 = 4.0;
/// A bar number needs this much room beside its neighbours, or every other bar is numbered, and
/// so on by halves.
const NUMBER_MIN_PX: f32 = 34.0;
const NUMBER_SIZE: f32 = 9.0;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Variant {
    /// The archive prototype's drawing: one silhouette, one colour.
    Envelope,
    /// Outer peak envelope, inner loudness body, two colours.
    EnvelopeBody,
    /// Peak envelope, plus a full-height mark wherever an onset is detected.
    EnvelopeOnsets,
    /// A fast-attack, slow-release follower as the silhouette.
    Follower,
    /// High-band energy outside, low-band energy inside.
    Bands,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum GridMode {
    Over,
    Under,
    Band,
    /// Short marks in the top margin of each card, so no line crosses the signal.
    Ticks,
    Off,
}

impl GridMode {
    pub fn next(self) -> Self {
        match self {
            GridMode::Over => GridMode::Under,
            GridMode::Under => GridMode::Band,
            GridMode::Band => GridMode::Ticks,
            GridMode::Ticks => GridMode::Off,
            GridMode::Off => GridMode::Over,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            GridMode::Over => "over the signal",
            GridMode::Under => "under the signal",
            GridMode::Band => "as a background band",
            GridMode::Ticks => "as ticks in the top margin",
            GridMode::Off => "off",
        }
    }
}

/// Whether the bar number is written beside its tick, and when.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum BarNumbers {
    /// Every bar that has room for a label.
    Always,
    /// Only the bar under the pointer, so the margin stays quiet until it is asked.
    Hover,
    Never,
}

impl BarNumbers {
    pub fn next(self) -> Self {
        match self {
            BarNumbers::Always => BarNumbers::Hover,
            BarNumbers::Hover => BarNumbers::Never,
            BarNumbers::Never => BarNumbers::Always,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            BarNumbers::Always => "always",
            BarNumbers::Hover => "on hover",
            BarNumbers::Never => "never",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Look {
    /// The #7 look: saturated part blocks strung on a rail, a dark waveform on them.
    Blocks,
    /// The reference look: a dark surface, the waveform in two colours.
    Plain,
}

impl Look {
    pub fn next(self) -> Self {
        match self {
            Look::Blocks => Look::Plain,
            Look::Plain => Look::Blocks,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Look::Blocks => "Blocks",
            Look::Plain => "Plain",
        }
    }
}

pub struct Part {
    pub start: f64,
    pub end: f64,
    pub colour: u32,
}

pub struct ViewState {
    pub features: Rc<Features>,
    pub grid: Grid,
    pub parts: Rc<Vec<Part>>,
    pub zoom: f32,
    pub line_height: f32,
    pub scroll: f32,
    pub variant: Variant,
    pub grid_mode: GridMode,
    pub bar_numbers: BarNumbers,
    pub look: Look,
    /// The pointer in canvas pixels, when it is over the canvas: the bar-number hover reads it.
    pub pointer: Option<(f32, f32)>,
}

/// A string placed in the scene. Text is not a paint primitive: it is shaped at paint time.
pub struct Label {
    pub x: f32,
    pub y: f32,
    pub size: f32,
    pub text: String,
    pub colour: Rgba,
}

pub struct Scene {
    pub quads: Vec<(Bounds<Pixels>, Corners<Pixels>, Rgba)>,
    pub paths: Vec<(Path, Rgba)>,
    pub labels: Vec<Label>,
    origin: Point<Pixels>,
}

impl Scene {
    pub fn new(origin: Point<Pixels>) -> Self {
        Self {
            quads: Vec::new(),
            paths: Vec::new(),
            labels: Vec::new(),
            origin,
        }
    }

    fn at(&self, x: f32, y: f32) -> Point<Pixels> {
        point(self.origin.x + px(x), self.origin.y + px(y))
    }

    fn rect(&mut self, x: f32, y: f32, w: f32, h: f32, colour: Rgba) {
        self.rounded(x, y, w, h, 0.0, colour);
    }

    fn rounded(&mut self, x: f32, y: f32, w: f32, h: f32, radius: f32, colour: Rgba) {
        if w <= 0.0 || h <= 0.0 {
            return;
        }
        self.quads.push((
            Bounds {
                origin: self.at(x, y),
                size: size(px(w), px(h)),
            },
            px(radius).into(),
            colour,
        ));
    }

    fn push(&mut self, builder: PathBuilder, colour: Rgba) {
        if let Ok(path) = builder.build() {
            self.paths.push((path, colour));
        }
    }
}

pub fn paint(scene: &Scene, window: &mut Window, cx: &mut App) {
    for (bounds, corners, colour) in &scene.quads {
        window.paint_quad(fill(*bounds, *colour).corner_radii(*corners));
    }
    for (path, colour) in &scene.paths {
        window.paint_path(path.clone(), *colour);
    }
    for label in &scene.labels {
        let line = window.text_system().shape_line(
            label.text.clone().into(),
            px(label.size),
            &[TextRun {
                len: label.text.len(),
                font: font(".SystemUIFont"),
                color: label.colour.into(),
                ..TextRun::default()
            }],
            None,
        );
        let _ = line.paint(
            point(scene.origin.x + px(label.x), scene.origin.y + px(label.y)),
            px(label.size * 1.35),
            TextAlign::Left,
            None,
            window,
            cx,
        );
    }
}

/// Colours, per look. In Blocks the signal is dark ink on a pastel block, so "two colours" can only
/// mean two weights of the same ink; Plain is where hue can be spent on the signal.
struct Ink {
    surface: Rgba,
    outer: Rgba,
    inner: Rgba,
    attack: Rgba,
    beat: Rgba,
    bar: Rgba,
    band: Rgba,
    number: Rgba,
}

fn ink(look: Look) -> Ink {
    match look {
        Look::Blocks => Ink {
            surface: hex(0x0104_09ff),
            outer: hex(0x0000_0066),
            inner: hex(0x0000_00bb),
            attack: hex(0xffff_ffaa),
            beat: hex(0x0000_0022),
            bar: hex(0x0000_0044),
            band: hex(0xffff_ff22),
            number: hex(0x0000_00a6),
        },
        Look::Plain => Ink {
            surface: hex(0x0d11_17ff),
            outer: hex(0xf088_3eff),
            inner: hex(0x79c0_ffff),
            attack: hex(0xffff_ffcc),
            beat: hex(0xffff_ff2e),
            bar: hex(0xffff_ff5c),
            band: hex(0xffff_ff1a),
            number: hex(0xffff_ff8c),
        },
    }
}

fn hex(value: u32) -> Rgba {
    rgba(value)
}

/// Sorbet part colours, the #7 default.
const SORBET: [u32; 5] = [
    0x8e8f_98ff,
    0x86b4_e0ff,
    0x8fd0_b4ff,
    0xd3a8_c4ff,
    0xd8cf_8aff,
];

pub fn parts(duration: f64) -> Vec<Part> {
    // A plausible form, not this recording's: the drawing is the question, and part boundaries
    // only matter here as block edges.
    let cuts = [0.0, 0.16, 0.37, 0.58, 0.78, 1.0];
    (0..5)
        .map(|index| Part {
            start: cuts[index] * duration,
            end: cuts[index + 1] * duration,
            colour: SORBET[index],
        })
        .collect()
}

pub fn build(state: &ViewState, origin: Point<Pixels>, width: f32, height: f32) -> Scene {
    let mut scene = Scene::new(origin);
    let ink = ink(state.look);
    scene.rect(0.0, 0.0, width, height, ink.surface);

    if state.zoom <= 0.0 || state.line_height <= 0.0 || width <= 0.0 {
        return scene;
    }
    let line_span = width as f64 / state.zoom as f64;
    let lines = (state.features.duration / line_span).ceil().max(1.0) as usize;
    let first = ((state.scroll / state.line_height).floor() as usize).min(lines);
    let visible = (height / state.line_height).ceil() as usize + 1;
    let beat_px = (state.grid.beat() * state.zoom as f64) as f32;
    let bar_px = beat_px * state.grid.meter as f32;

    for index in first..(first + visible).min(lines) {
        let start = index as f64 * line_span;
        let end = (start + line_span).min(state.features.duration);
        if end <= start {
            break;
        }
        let top = index as f32 * state.line_height - state.scroll;
        let card_top = top + 1.0;
        let card_bottom = top + state.line_height - GAP;
        if card_bottom <= 0.0 || card_top >= height {
            continue;
        }
        let mid = (card_top + card_bottom) * 0.5;
        let amplitude = (card_bottom - card_top) * 0.46;
        let x_of = |t: f64| ((t - start) * state.zoom as f64) as f32;

        let segments: Vec<(&Part, f64, f64)> = state
            .parts
            .iter()
            .filter_map(|part| {
                let lo = part.start.max(start);
                let hi = part.end.min(end);
                (hi > lo).then_some((part, lo, hi))
            })
            .collect();

        // 1. Blocks, inset from each other, or nothing at all in Plain.
        if state.look == Look::Blocks {
            for (part, lo, hi) in &segments {
                let x1 = x_of(*lo) + 2.0;
                let x2 = (x_of(*hi) - 2.0).max(x1 + 1.0);
                scene.rounded(
                    x1,
                    card_top,
                    x2 - x1,
                    card_bottom - card_top,
                    BLOCK_RADIUS,
                    hex(part.colour),
                );
            }
        }

        // 2. The grid, when it goes under or becomes the background.
        if state.grid_mode == GridMode::Band {
            for bar in state.grid.bar_starts(start, end) {
                let x = x_of(bar);
                let w = (state.grid.bar() * state.zoom as f64) as f32;
                scene.rect(
                    x,
                    card_top,
                    w.min(width - x),
                    card_bottom - card_top,
                    ink.band,
                );
            }
        } else if state.grid_mode == GridMode::Under {
            grid_lines(
                &mut scene,
                state,
                &ink,
                start,
                end,
                card_top,
                card_bottom,
                beat_px,
                bar_px,
                x_of,
            );
        }

        // 3. The signal, per segment so it never runs onto the gap between blocks.
        for (_part, lo, hi) in &segments {
            let x1 = x_of(*lo) + INSET + 2.0;
            let x2 = (x_of(*hi) - INSET - 2.0).max(x1 + 1.0);
            if x2 - x1 < 1.0 {
                continue;
            }
            draw_signal(&mut scene, state, &ink, start, x1, x2, mid, amplitude);
        }

        if state.variant == Variant::EnvelopeOnsets {
            attack_ink(
                &mut scene,
                state,
                &ink,
                start,
                &segments,
                card_top,
                card_bottom,
                x_of,
            );
        }

        // 4. The bar numbers, in the margin, whenever there is a grid to number.
        if state.grid_mode != GridMode::Off && state.bar_numbers != BarNumbers::Never {
            bar_numbers(
                &mut scene,
                state,
                &ink,
                start,
                end,
                card_top,
                card_bottom,
                bar_px,
                x_of,
            );
        }

        // 5. The grid, when it goes over, or into the margin above the signal.
        if state.grid_mode == GridMode::Ticks {
            grid_ticks(
                &mut scene, state, &ink, start, end, card_top, beat_px, bar_px, x_of,
            );
        } else if state.grid_mode == GridMode::Over {
            grid_lines(
                &mut scene,
                state,
                &ink,
                start,
                end,
                card_top,
                card_bottom,
                beat_px,
                bar_px,
                x_of,
            );
        }
    }

    scene
}

#[allow(clippy::too_many_arguments)]
fn grid_lines(
    scene: &mut Scene,
    state: &ViewState,
    ink: &Ink,
    start: f64,
    end: f64,
    top: f32,
    bottom: f32,
    beat_px: f32,
    bar_px: f32,
    x_of: impl Fn(f64) -> f32,
) {
    if bar_px < BAR_MIN_PX {
        return;
    }
    let mut bars = PathBuilder::stroke(px(1.0));
    let mut beats = PathBuilder::stroke(px(1.0));
    let show_beats = beat_px >= BEAT_MIN_PX;
    for (time, is_bar) in state.grid.lines(start, end) {
        let x = x_of(time).round();
        let builder = if is_bar {
            &mut bars
        } else if show_beats {
            &mut beats
        } else {
            continue;
        };
        builder.move_to(scene.at(x, top));
        builder.line_to(scene.at(x, bottom));
    }
    if show_beats {
        scene.push(beats, ink.beat);
    }
    scene.push(bars, ink.bar);
}

/// Bar numbers in the top margin, beside their tick. `Always` writes as many as fit, `Hover` only
/// the bar the pointer is over, and the step doubles until labels stop colliding.
#[allow(clippy::too_many_arguments)]
fn bar_numbers(
    scene: &mut Scene,
    state: &ViewState,
    ink: &Ink,
    start: f64,
    end: f64,
    top: f32,
    bottom: f32,
    bar_px: f32,
    x_of: impl Fn(f64) -> f32,
) {
    if bar_px < BAR_MIN_PX {
        return;
    }
    let mut step = 1i64;
    while bar_px * (step as f32) < NUMBER_MIN_PX {
        step *= 2;
    }

    let mut write = |bar: i64, time: f64| {
        let x = x_of(time).round();
        if x < 0.0 {
            return;
        }
        scene.labels.push(Label {
            x: x + 3.0,
            y: top + TICK_TOP,
            size: NUMBER_SIZE,
            text: format!("{}", bar + 1),
            colour: ink.number,
        });
    };

    match state.bar_numbers {
        BarNumbers::Never => {}
        BarNumbers::Always => {
            for (time, is_bar) in state.grid.lines(start, end) {
                if is_bar {
                    let bar = state.grid.bar_of_line(time);
                    if bar.rem_euclid(step) == 0 {
                        write(bar, time);
                    }
                }
            }
        }
        BarNumbers::Hover => {
            let Some((pointer_x, pointer_y)) = state.pointer else {
                return;
            };
            if pointer_y < top || pointer_y >= bottom {
                return;
            }
            let time = start + pointer_x as f64 / state.zoom as f64;
            let bar = state.grid.bar_index(time);
            let bar_start = state.grid.phase + bar as f64 * state.grid.bar();
            if bar_start >= start && bar_start <= end {
                write(bar, bar_start);
            }
        }
    }
}

/// The grid in the top margin: a bar keeps a longer mark than a beat, and neither crosses the
/// signal, so the only vertical lines over the waveform are the attacks themselves.
#[allow(clippy::too_many_arguments)]
fn grid_ticks(
    scene: &mut Scene,
    state: &ViewState,
    ink: &Ink,
    start: f64,
    end: f64,
    top: f32,
    beat_px: f32,
    bar_px: f32,
    x_of: impl Fn(f64) -> f32,
) {
    if bar_px < BAR_MIN_PX {
        return;
    }
    let show_beats = beat_px >= BEAT_MIN_PX;
    for (time, is_bar) in state.grid.lines(start, end) {
        let x = x_of(time).round();
        if is_bar {
            scene.rect(x, top + TICK_TOP, 1.0, BAR_TICK, ink.bar);
        } else if show_beats {
            scene.rect(x, top + TICK_TOP, 1.0, BEAT_TICK, ink.beat);
        }
    }
}

/// One silhouette per shape: the outer edge left to right, then the lower edge back. Two shapes at
/// most, painted in order, so the inner body reads as sitting inside the outer one.
#[allow(clippy::too_many_arguments)]
fn draw_signal(
    scene: &mut Scene,
    state: &ViewState,
    ink: &Ink,
    line_start: f64,
    x1: f32,
    x2: f32,
    mid: f32,
    amplitude: f32,
) {
    let features = &state.features;
    let zoom = state.zoom as f64;
    let steps = (x2 - x1).ceil().max(2.0) as usize;
    let step = (x2 - x1) / steps as f32;

    let mut outer: Vec<(f32, f32)> = Vec::with_capacity(steps + 1);
    let mut inner: Vec<(f32, f32)> = Vec::with_capacity(steps + 1);

    for column in 0..=steps {
        let x = x1 + column as f32 * step;
        let t0 = line_start + x as f64 / zoom;
        let t1 = t0 + step as f64 / zoom;
        let peaks = features.range(t0, t1);
        match state.variant {
            Variant::Envelope | Variant::EnvelopeOnsets => {
                let scale = 1.0 / features.peak_norm;
                outer.push((peaks.1 * scale, peaks.0 * scale));
            }
            Variant::EnvelopeBody => {
                let scale = 1.0 / features.peak_norm;
                outer.push((peaks.1 * scale, peaks.0 * scale));
                // Shared normaliser, deliberately: each series scaled by its own percentile
                // stretches the body until it fills the envelope and the outer band is a fringe.
                // On one scale the body sits inside, which is the whole point of two colours.
                let body = features.max_in(&features.rms, t0, t1) * scale;
                inner.push((body, -body));
            }
            Variant::Follower => {
                let value = features.max_in(&features.follower, t0, t1) / features.peak_norm;
                outer.push((value, -value));
            }
            Variant::Bands => {
                // One scale for both bands, for the same reason: the drawing answers which band
                // carries the attack, so it may not be stretched to look equal.
                let scale = 1.0 / features.peak_norm;
                let high = features.max_in(&features.high, t0, t1) * scale;
                let low = features.max_in(&features.low, t0, t1) * scale;
                outer.push((high, -high));
                inner.push((low, -low));
            }
        }
    }

    scene.push(
        silhouette(scene.origin, x1, step, mid, amplitude, &outer),
        ink.outer,
    );
    if !inner.is_empty() {
        scene.push(
            silhouette(scene.origin, x1, step, mid, amplitude, &inner),
            ink.inner,
        );
    }
}

fn silhouette(
    origin: Point<Pixels>,
    x1: f32,
    step: f32,
    mid: f32,
    amplitude: f32,
    values: &[(f32, f32)],
) -> PathBuilder {
    let at = |x: f32, value: f32| {
        point(
            origin.x + px(x),
            origin.y + px(mid - value.clamp(-1.0, 1.0) * amplitude),
        )
    };
    let mut builder = PathBuilder::fill();
    for (column, (high, _)) in values.iter().enumerate() {
        let x = x1 + column as f32 * step;
        if column == 0 {
            builder.move_to(at(x, *high));
        } else {
            builder.line_to(at(x, *high));
        }
    }
    for (column, (_, low)) in values.iter().enumerate().rev() {
        let x = x1 + column as f32 * step;
        builder.line_to(at(x, *low));
    }
    builder.close();
    builder
}

/// Full-height ink wherever the onset strength clears a threshold: the answer to "can a grid line
/// and an attack be told apart when they coincide".
#[allow(clippy::too_many_arguments)]
fn attack_ink(
    scene: &mut Scene,
    state: &ViewState,
    ink: &Ink,
    line_start: f64,
    segments: &[(&Part, f64, f64)],
    top: f32,
    bottom: f32,
    x_of: impl Fn(f64) -> f32,
) {
    let features = &state.features;
    let zoom = state.zoom as f64;
    let threshold = features.onset_norm * 0.6;
    // A refractory span in time, not pixels: an onset every other sample is not a reading of the
    // attack, it is the texture of the estimator, and it buries the grid it is meant to be
    // compared against.
    let refractory = (0.09 * zoom) as f32;
    let mut ink_path = PathBuilder::fill();
    let half_height = (bottom - top) * 0.5;
    let mid = (top + bottom) * 0.5;
    let mut any = false;
    for (_, lo, hi) in segments {
        let x1 = x_of(*lo) + INSET + 2.0;
        let x2 = (x_of(*hi) - INSET - 2.0).max(x1 + 1.0);
        if x2 - x1 < 1.0 {
            continue;
        }
        let mut x = x1.ceil();
        let mut previous = f32::MIN;
        while x < x2 {
            let t0 = line_start + (x - x1) as f64 / zoom;
            let t1 = t0 + 1.0 / zoom;
            let strength = features.max_in(&features.onset, t0, t1);
            if strength >= threshold && x - previous > refractory {
                previous = x;
                any = true;
                ink_path.move_to(scene.at(x, mid - half_height));
                ink_path.line_to(scene.at(x + 1.0, mid - half_height));
                ink_path.line_to(scene.at(x + 1.0, mid + half_height));
                ink_path.line_to(scene.at(x, mid + half_height));
                ink_path.close();
            }
            x += 1.0;
        }
    }
    if any {
        scene.push(ink_path, ink.attack);
    }
}

/// The estimate the header states, so a screenshot explains itself.
pub fn describe(state: &ViewState) -> String {
    let beat_px = state.grid.beat() * state.zoom as f64;
    let source = if state.grid.given {
        "typed"
    } else {
        "detected"
    };
    format!(
        "{} · {:.1} bpm ({source}, {:.3} s phase, 4/4) · {:.0} px/s · beat {:.0} px · bar {:.0} px",
        match state.variant {
            Variant::Envelope => "envelope",
            Variant::EnvelopeBody => "envelope + body",
            Variant::EnvelopeOnsets => "envelope + attack ink",
            Variant::Follower => "follower",
            Variant::Bands => "bands",
        },
        state.grid.bpm,
        state.grid.phase,
        state.zoom,
        beat_px,
        beat_px * state.grid.meter as f64,
    )
}
