//! Geometry, then paint. This is the whole toolkit question in one file: GPUI has no painter you
//! keep around — a `canvas` gives you the bounds of the element in a `prepaint` step and the
//! window in a `paint` step, so the view's job is to turn state into a list of primitives.
//!
//! The egui prototype does the same thing differently: it calls `painter.rect_filled` straight
//! from the frame function. Here the two steps are separated on purpose by the toolkit, and the
//! spike keeps them separate too rather than doing the work in `paint`: a `Scene` can be
//! inspected, counted and tested, which a closure that paints cannot.

use std::rc::Rc;

use gpui_kit::*;

use crate::layout::{self, Line};
use crate::model::{self, Session};
use crate::palette::{Color32, Palette, rgba};
use crate::peaks::Peaks;

/// Vertical gap between two cards of the stack, and the inset of a block inside its card: the
/// parts read as beads on a rail rather than as a continuous surface.
const GAP: f32 = 2.0;
const INSET: f32 = 2.0;
/// Width of the minimap rail, as in the ticket 08 answer.
pub const MINIMAP_WIDTH: f32 = 52.0;

/// Everything the canvas needs, owned. The `canvas` closures are `'static`, so the entity hands
/// them a snapshot instead of a borrow — the one place where GPUI's ownership shows through.
pub struct ViewState {
    pub peaks: Rc<Peaks>,
    pub structure: Rc<model::Structure>,
    pub layers: Rc<Vec<model::Layer>>,
    pub session: Session,
    pub lines: Rc<Vec<Line>>,
    pub zoom: f32,
    pub line_height: f32,
    pub scroll: f32,
    pub palette: Palette,
}

pub struct Label {
    pub x: f32,
    pub y: f32,
    pub text: String,
    pub colour: Color32,
    pub size: f32,
}

pub struct Scene {
    pub quads: Vec<(Bounds<Pixels>, Rgba)>,
    /// Real `Path`s, to exercise the stroke API the ticket 02 note said did not exist.
    pub paths: Vec<(Path, Rgba)>,
    pub labels: Vec<Label>,
    /// Window coordinates: `paint_quad` paints in the window, not in the element, so the origin of
    /// the canvas has to be added here. The egui painter is already positioned.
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

    /// A filled triangle, as a `Path`: the playhead's marker.
    fn triangle(&mut self, cx: f32, top: f32, half: f32, height: f32, colour: Color32) {
        let mut builder = PathBuilder::fill();
        let origin = self.origin;
        let at = |x: f32, y: f32| point(origin.x + px(x), origin.y + px(y));
        builder.move_to(at(cx - half, top));
        builder.line_to(at(cx + half, top));
        builder.line_to(at(cx, top + height));
        builder.close();
        if let Ok(path) = builder.build() {
            self.paths.push((path, rgba(colour)));
        }
    }

    /// A stroked rectangle: the minimap's thumb outline.
    fn stroke_rect(&mut self, x: f32, y: f32, w: f32, h: f32, colour: Color32) {
        let mut builder = PathBuilder::stroke(px(1.0));
        let origin = self.origin;
        let at = |x: f32, y: f32| point(origin.x + px(x), origin.y + px(y));
        builder.move_to(at(x, y));
        builder.line_to(at(x + w, y));
        builder.line_to(at(x + w, y + h));
        builder.line_to(at(x, y + h));
        builder.close();
        if let Ok(path) = builder.build() {
            self.paths.push((path, rgba(colour)));
        }
    }

    fn rect(&mut self, x: f32, y: f32, w: f32, h: f32, colour: Color32) {
        if w <= 0.0 || h <= 0.0 {
            return;
        }
        self.quads.push((
            Bounds {
                origin: point(
                    self.origin.x + px(x),
                    self.origin.y + px(y),
                ),
                size: size(px(w), px(h)),
            },
            rgba(colour),
        ));
    }
}

pub fn paint(scene: &Scene, window: &mut Window, cx: &mut App) {
    for (bounds, colour) in &scene.quads {
        window.paint_quad(fill(*bounds, *colour));
    }
    for (path, colour) in &scene.paths {
        window.paint_path(path.clone(), *colour);
    }
    // Text is not a paint primitive: it is shaped by the text system and then painted per line.
    for label in &scene.labels {
        let line = window.text_system().shape_line(
            label.text.clone().into(),
            px(label.size),
            &[TextRun {
                len: label.text.len(),
                font: font(".SystemUIFont"),
                color: rgba(label.colour).into(),
                ..TextRun::default()
            }],
            None,
        );
        let origin = point(
            scene.origin.x + px(label.x),
            scene.origin.y + px(label.y),
        );
        let _ = line.paint(
            origin,
            px(label.size * 1.35),
            TextAlign::Left,
            None,
            window,
            cx,
        );
    }
}

/// The stack. Coordinates are relative to the canvas origin.
pub fn build(state: &ViewState, origin: Point<Pixels>, width: f32, height: f32) -> Scene {
    let mut scene = Scene::new(origin);
    let palette = state.palette;
    let line_height = state.line_height;
    let zoom = state.zoom;

    scene.rect(0.0, 0.0, width, height, palette.surface);

    if line_height <= 0.0 || zoom <= 0.0 {
        return scene;
    }

    let first = ((state.scroll / line_height).floor() as isize).max(0) as usize;
    let last = (((state.scroll + height) / line_height).ceil() as usize).min(state.lines.len());

    let playhead_line = layout::line_index_at(&state.lines, state.session.playhead);

    for index in first..last {
        let line = &state.lines[index];
        let top = index as f32 * line_height - state.scroll;
        let card_top = top + 1.0;
        let card_bottom = top + line_height - GAP;

        // The row the playhead sits on is highlighted from edge to edge, under everything else.
        if playhead_line == Some(index) {
            scene.rect(
                0.0,
                top,
                width,
                line_height - GAP,
                palette.playhead.with_alpha(18),
            );
        }

        let segments = segments_of(state, line, width);

        // 1. The part blocks.
        for &(occurrence, lo, hi) in &segments {
            let colour = part_colour(state, occurrence);
            let x1 = layout::time_to_x(lo, line, zoom) + INSET;
            let x2 = (layout::time_to_x(hi, line, zoom) - INSET).max(x1 + 1.0);
            let ignored = state.structure.is_ignored(occurrence);
            scene.rect(
                x1,
                card_top,
                x2 - x1,
                card_bottom - card_top,
                if ignored { colour.with_alpha(120) } else { colour },
            );
            if x2 - x1 > 26.0 {
                scene.labels.push(Label {
                    x: x1 + 9.0,
                    y: card_top + 4.0,
                    text: state.structure.parts[state.structure.occurrences[occurrence].part]
                        .name
                        .clone(),
                    colour: contrasting_text(colour),
                    size: 10.5,
                });
            }
        }

        // 2. The waveform, two columns per pixel, clipped to its block.
        let wave_colour = palette.wave_on_block();
        for &(_, lo, hi) in &segments {
            let x1 = layout::time_to_x(lo, line, zoom) + INSET;
            let x2 = (layout::time_to_x(hi, line, zoom) - INSET).max(x1 + 1.0);
            let columns = (((x2 - x1) * 2.0).ceil() as usize).clamp(2, 4000);
            let step = (x2 - x1) / columns as f32;
            let mid = (card_top + card_bottom) * 0.5;
            let amplitude = (card_bottom - card_top) * 0.46;
            for column in 0..columns {
                let x = x1 + column as f32 * step;
                let t = layout::x_to_time(x, line, zoom);
                let (low, high) = state.peaks.at(t);
                let y_top = mid - high.clamp(-1.0, 1.0) * amplitude;
                let y_bottom = mid - low.clamp(-1.0, 1.0) * amplitude;
                scene.rect(
                    x,
                    y_top,
                    step.max(0.5),
                    (y_bottom - y_top).max(0.5),
                    wave_colour,
                );
            }
        }

        // 3. The marks: a bead on the line with a hairline under it, clipped to the card.
        for layer in state.layers.iter().filter(|layer| layer.visible) {
            for &t in &layer.marks {
                if t < line.start || t >= line.end {
                    continue;
                }
                let x = layout::time_to_x(t, line, zoom);
                scene.rect(x - 0.75, card_top + 3.0, 1.5, card_bottom - card_top - 3.0, layer.color);
                scene.rect(x - 3.0, card_top + 1.0, 6.0, 6.0, layer.color);
            }
        }

        // 4. The range: one band per line, brackets on the real boundaries only.
        if let Some((start, end)) = state.session.selection.or(state.session.loop_range) {
            let lo = start.max(line.start);
            let hi = end.min(line.end);
            if hi > lo {
                let x1 = layout::time_to_x(lo, line, zoom);
                let x2 = layout::time_to_x(hi, line, zoom);
                let colour = palette.loop_colour;
                scene.rect(x1, card_top, x2 - x1, card_bottom - card_top, colour.with_alpha(26));
                // Brackets: a post at the real boundary and a short cap top and bottom, never a
                // rule across the band, which would invent a boundary at every line break.
                if start >= line.start && start < line.end {
                    scene.rect(x1, card_top, 2.0, card_bottom - card_top, colour);
                    scene.rect(x1, card_top, 8.0, 2.0, colour);
                    scene.rect(x1, card_bottom - 2.0, 8.0, 2.0, colour);
                }
                if end > line.start && end <= line.end {
                    scene.rect(x2 - 2.0, card_top, 2.0, card_bottom - card_top, colour);
                    scene.rect(x2 - 8.0, card_top, 8.0, 2.0, colour);
                    scene.rect(x2 - 8.0, card_bottom - 2.0, 8.0, 2.0, colour);
                }
            }
        }

        // 5. The playhead: a white line and a triangle, overhanging the card gap.
        if playhead_line == Some(index) {
            let x = layout::time_to_x(state.session.playhead, line, zoom);
            scene.rect(x - 0.75, top, 1.5, line_height, palette.playhead);
            scene.triangle(x, top, 4.5, 5.0, palette.playhead);
        }
    }

    scene
}

/// The minimap behaves like a scrollbar: whole part bands, a sparse waveform, the range, the
/// playhead, and a full-width thumb for the window on screen.
pub fn build_minimap(state: &ViewState, origin: Point<Pixels>, width: f32, height: f32) -> Scene {
    let mut scene = Scene::new(origin);
    let palette = state.palette;
    let duration = state.structure.duration();
    if duration <= 0.0 || height <= 0.0 {
        return scene;
    }
    let y_of = |t: f64| ((t / duration) as f32 * height).clamp(0.0, height);

    let (region_start, _) = state.session.region(duration);
    let _ = region_start;

    for (index, occurrence) in state.structure.occurrences.iter().enumerate() {
        let start = occurrence.start;
        let end = state.structure.end_of(index);
        let y1 = y_of(start);
        let y2 = y_of(end);
        let colour = part_colour(state, index);
        scene.rect(0.0, y1, width, (y2 - y1).max(1.0), colour.with_alpha(150));
    }

    // A sparse silhouette, one row per pixel.
    let rows = (height as usize).clamp(1, 2000);
    for row in 0..rows {
        let t = row as f64 / rows as f64 * duration;
        let (low, high) = state.peaks.at(t);
        let mid = row as f32;
        let amplitude = (high - low).abs() * 6.0;
        scene.rect(
            width * 0.25,
            mid - amplitude * 0.5,
            width * 0.5,
            amplitude.max(1.0),
            palette.wave.with_alpha(70),
        );
    }

    if let Some((start, end)) = state.session.selection.or(state.session.loop_range) {
        scene.rect(
            0.0,
            y_of(start),
            width,
            (y_of(end) - y_of(start)).max(1.0),
            palette.loop_colour.with_alpha(90),
        );
    }

    // The window on screen: from the first visible line to the last.
    let first = ((state.scroll / state.line_height).floor() as usize).min(state.lines.len());
    let visible = (state.scroll + state.viewport_height()) / state.line_height;
    let last = (visible.ceil() as usize).min(state.lines.len());
    if first < state.lines.len() && last > first {
        let top = y_of(state.lines[first].start);
        let bottom = y_of(state.lines[last - 1].end);
        let thumb = palette.playhead;
        scene.rect(0.0, top, width, 1.0, thumb);
        scene.rect(0.0, bottom - 1.0, width, 1.0, thumb);
        scene.stroke_rect(0.5, top, width - 1.0, (bottom - top).max(1.0), thumb);
    }

    scene.rect(
        0.0,
        y_of(state.session.playhead) - 0.5,
        width,
        1.0,
        palette.playhead,
    );

    scene
}

impl ViewState {
    fn viewport_height(&self) -> f32 {
        self.lines.len() as f32 * self.line_height
    }
}

/// The occurrences a line shows, clipped to it.
fn segments_of(state: &ViewState, line: &Line, width: f32) -> Vec<(usize, f64, f64)> {
    let mut segments = Vec::new();
    let first = state
        .structure
        .occurrences
        .partition_point(|occurrence| occurrence.start <= line.start)
        .saturating_sub(1);
    for index in first..state.structure.occurrences.len() {
        let start = state.structure.occurrences[index].start;
        if start >= line.end {
            break;
        }
        let end = state.structure.end_of(index);
        let lo = start.max(line.start);
        let hi = end.min(line.end);
        if hi > lo {
            segments.push((index, lo, hi));
        }
    }
    let _ = width;
    segments
}

fn part_colour(state: &ViewState, occurrence: usize) -> Color32 {
    state.structure.color_of(occurrence)
}

/// Black or white, whichever reads on the part colour.
fn contrasting_text(colour: Color32) -> Color32 {
    let luma = 0.299 * colour.r as f32 + 0.587 * colour.g as f32 + 0.114 * colour.b as f32;
    if luma > 150.0 {
        Color32::from_rgb(24, 26, 27)
    } else {
        Color32::from_rgb(240, 246, 252)
    }
}
