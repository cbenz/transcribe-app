//! Geometry, then paint. This is the whole toolkit question in one file: GPUI has no painter you
//! keep around — a `canvas` gives you the bounds of the element in a `prepaint` step and the
//! window in a `paint` step, so the view's job is to turn state into a list of primitives.
//!
//! Two shapes carry almost everything: a filled `Path` per waveform segment, and rounded quads for
//! the part blocks. The first build drew one quad per waveform column — 36,000 primitives a frame
//! — which is what made scrolling crawl; a silhouette is two points per pixel in a single path.

use std::rc::Rc;

use gpui_kit::*;

use crate::layout::{self, Line};
use crate::marks::{self, Document, Target};
use crate::model::{self, Session};
use crate::palette::{Color32, Palette, rgba};
use crate::peaks::Peaks;

/// Vertical gap between two cards of the stack, and the inset of a block inside its card: the
/// parts read as blocks on a rail rather than as a continuous surface.
const GAP: f32 = 2.0;
const INSET: f32 = 2.0;
/// Block corner radius, from the #7 answer.
const BLOCK_RADIUS: f32 = 3.0;
/// Width of the minimap rail, as in the #7 answer.
pub const MINIMAP_WIDTH: f32 = 52.0;

/// Everything the canvas needs, owned. The `canvas` closures are `'static`, so the entity hands
/// them a snapshot instead of a borrow — the one place where GPUI's ownership shows through.
pub struct ViewState {
    pub peaks: Rc<Peaks>,
    pub structure: Rc<model::Structure>,
    /// The marks, as the user edits them.
    pub document: Rc<Document>,
    /// The mark the pointer last picked, drawn with a ring.
    pub selected: Option<Target>,
    /// A mark to flash, and how far through its flash it is, 0..=1.
    pub flash: Option<(Target, f32)>,
    /// A layer shown alone (`only`): every other layer keeps its own visibility but is not drawn.
    pub only: Option<usize>,
    pub session: Session,
    pub lines: Rc<Vec<Line>>,
    pub zoom: f32,
    pub line_height: f32,
    pub scroll: f32,
    pub palette: Palette,
    pub show_numbers: bool,
}

pub struct Label {
    pub x: f32,
    pub y: f32,
    pub text: String,
    pub colour: Color32,
    pub size: f32,
}

pub struct Scene {
    pub quads: Vec<(Bounds<Pixels>, Corners<Pixels>, Rgba)>,
    /// Real `Path`s: the waveform silhouettes, the playhead's triangle, the minimap's thumb.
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

    fn at(&self, x: f32, y: f32) -> Point<Pixels> {
        point(self.origin.x + px(x), self.origin.y + px(y))
    }

    fn rect(&mut self, x: f32, y: f32, w: f32, h: f32, colour: Color32) {
        self.rounded(x, y, w, h, 0.0, colour);
    }

    fn rounded(&mut self, x: f32, y: f32, w: f32, h: f32, radius: f32, colour: Color32) {
        if w <= 0.0 || h <= 0.0 {
            return;
        }
        self.quads.push((
            Bounds {
                origin: self.at(x, y),
                size: size(px(w), px(h)),
            },
            px(radius).into(),
            rgba(colour),
        ));
    }

    /// A filled triangle, as a `Path`: the playhead's marker.
    fn triangle(&mut self, cx: f32, top: f32, half: f32, height: f32, colour: Color32) {
        let mut builder = PathBuilder::fill();
        builder.move_to(self.at(cx - half, top));
        builder.line_to(self.at(cx + half, top));
        builder.line_to(self.at(cx, top + height));
        builder.close();
        self.push_path(builder, colour);
    }

    /// Half a disc, flat side on the canvas edge: the half of a mark handle that a line break cuts
    /// off. `right` keeps the half that lies after the break.
    fn half_disc(&mut self, cx: f32, cy: f32, radius: f32, right: bool, colour: Color32) {
        let mut builder = PathBuilder::fill();
        let base = if right { -90.0_f32 } else { 90.0 };
        for step in 0..=10 {
            let angle = (base + 18.0 * step as f32).to_radians();
            let x = cx + radius * angle.cos();
            let y = cy + radius * angle.sin();
            if step == 0 {
                builder.move_to(self.at(x, y));
            } else {
                builder.line_to(self.at(x, y));
            }
        }
        builder.close();
        self.push_path(builder, colour);
    }

    /// A hollow circle, as a ring of short strokes: the flash that says "this is the one".
    fn ring(&mut self, cx: f32, cy: f32, radius: f32, colour: Color32) {
        let mut builder = PathBuilder::stroke(px(1.5));
        for step in 0..=28 {
            let angle = (5.0 * step as f32).to_radians();
            let x = cx + radius * angle.cos();
            let y = cy + radius * angle.sin();
            if step == 0 {
                builder.move_to(self.at(x, y));
            } else {
                builder.line_to(self.at(x, y));
            }
        }
        builder.close();
        self.push_path(builder, colour);
    }

    /// A stroked rectangle: the minimap's thumb outline.
    fn stroke_rect(&mut self, x: f32, y: f32, w: f32, h: f32, colour: Color32) {
        let mut builder = PathBuilder::stroke(px(1.0));
        builder.move_to(self.at(x, y));
        builder.line_to(self.at(x + w, y));
        builder.line_to(self.at(x + w, y + h));
        builder.line_to(self.at(x, y + h));
        builder.close();
        self.push_path(builder, colour);
    }

    fn push_path(&mut self, builder: PathBuilder, colour: Color32) {
        if let Ok(path) = builder.build() {
            self.paths.push((path, rgba(colour)));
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
    let gutter = if state.show_numbers { 34.0 } else { 0.0 };
    // Every waveform segment in the stack is a disjoint sub-path of one fill: one tessellation a
    // frame instead of one per line, which is what the scroll cost was made of.
    let mut wave = PathBuilder::fill();

    for index in first..last {
        let line = &state.lines[index];
        // The row above, when it is on screen: only then is the time they share a break the mark
        // belongs to the earlier one.
        let previous_end = if index > first {
            Some(state.lines[index - 1].end)
        } else {
            None
        };
        let joins_previous = previous_end == Some(line.start);
        // Only a row that is followed by a continuation shows the other half of a break mark.
        let joins_next = state
            .lines
            .get(index + 1)
            .is_some_and(|next| next.start == line.end);
        let top = index as f32 * line_height - state.scroll;
        let card_top = top + 1.0;
        let card_bottom = top + line_height - GAP;

        if playhead_line == Some(index) {
            scene.rect(
                0.0,
                top,
                width,
                line_height - GAP,
                palette.playhead.with_alpha(18),
            );
        }

        let segments = segments_of(state, line);

        // 1. The part blocks, rounded, inset from each other.
        for &(occurrence, lo, hi) in &segments {
            let colour = part_colour(state, occurrence);
            let x1 = gutter + layout::time_to_x(lo, line, zoom) + INSET;
            let x2 = (gutter + layout::time_to_x(hi, line, zoom) - INSET).max(x1 + 1.0);
            let ignored = state.structure.is_ignored(occurrence);
            scene.rounded(
                x1,
                card_top,
                x2 - x1,
                card_bottom - card_top,
                BLOCK_RADIUS,
                if ignored { colour.with_alpha(120) } else { colour },
            );
        }

        // 2. The waveform: one filled silhouette per block, clipped to it, so it never runs past
        //    the colour onto the surface.
        let wave_colour = palette.wave_on_block();
        let mid = (card_top + card_bottom) * 0.5;
        let amplitude = (card_bottom - card_top) * 0.46;
        for &(occurrence, lo, hi) in &segments {
            let x1 = gutter + layout::time_to_x(lo, line, zoom) + INSET + 1.0;
            let x2 = (gutter + layout::time_to_x(hi, line, zoom) - INSET - 1.0).max(x1 + 1.0);
            let ignored = state.structure.is_ignored(occurrence);
            let colour = if ignored {
                wave_colour.with_alpha(90)
            } else {
                wave_colour
            };
            scene.waveform(
                &mut wave,
                x1,
                x2,
                line,
                zoom,
                &state.peaks,
                mid,
                amplitude,
                colour,
            );
        }

        // 2b. A part that does not count recedes: a veil of the surface colour over its block and
        //     its waveform, because one path cannot carry a second colour.
        for &(occurrence, lo, hi) in &segments {
            if !state.structure.is_ignored(occurrence) {
                continue;
            }
            let x1 = gutter + layout::time_to_x(lo, line, zoom) + INSET;
            let x2 = (gutter + layout::time_to_x(hi, line, zoom) - INSET).max(x1 + 1.0);
            scene.rounded(
                x1,
                card_top,
                x2 - x1,
                card_bottom - card_top,
                BLOCK_RADIUS,
                palette.surface.with_alpha(190),
            );
        }

        // 3. Part names, at the top of their band; the band colour runs behind them.
        for &(occurrence, lo, hi) in &segments {
            let x1 = gutter + layout::time_to_x(lo, line, zoom) + INSET;
            let x2 = gutter + layout::time_to_x(hi, line, zoom) - INSET;
            if x2 - x1 < 26.0 {
                continue;
            }
            let colour = part_colour(state, occurrence);
            scene.labels.push(Label {
                x: x1 + 9.0,
                y: card_top + 3.0,
                text: state.structure.parts[state.structure.occurrences[occurrence].part]
                    .name
                    .clone(),
                colour: contrasting_text(colour),
                size: 10.5,
            });
        }

        // 4. The marks: a mark handle on the line with a hairline under it, cased so it reads on
        //    a saturated block. The selected one carries a thicker ring in the layer's own colour,
        //    not a white square around it: the author rejected the square, and a ring that keeps
        //    the hue still reads on a part colour (#11).
        for (layer_index, layer) in state.document.layers.iter().enumerate() {
            if !layer.visible || state.only.is_some_and(|only| only != layer_index) {
                continue;
            }
            for mark in &layer.marks {
                let target = Target {
                    layer: layer_index,
                    mark: mark.id,
                };
                // A mark on a break is drawn as two half discs, one on each row: the left half at
                // the end of the row that stops there, the right half at the start of the one that
                // picks up. The author asked for both sides, so a mark dragged onto a break stays
                // visible instead of appearing to jump into the neighbouring part.
                let on_break_left = joins_previous && mark.time == line.start;
                let on_break_right = joins_next && mark.time == line.end;
                let full = !on_break_left
                    && !on_break_right
                    && marks::on_line(line.start, line.end, joins_previous, mark.time);
                if !full && !on_break_left && !on_break_right {
                    continue;
                }
                let selected = state.selected == Some(target);
                let flashing = state.flash.and_then(|(flashed, progress)| {
                    (flashed == target).then_some(progress)
                });
                let x = gutter + layout::time_to_x(mark.time, line, zoom);
                let centre = card_top + 5.0;
                let casing = alpha_mix(layer.color, palette.surface, 0.55);
                scene.rect(
                    x - 0.75,
                    card_top + 4.0,
                    1.5,
                    card_bottom - card_top - 3.0,
                    alpha_mix(layer.color, palette.surface, 0.45),
                );
                if selected {
                    // Two discs, drawn before the mark handle: the outer one is the mark's colour and the
                    // inner one the casing, which leaves a thick coloured stroke around the mark handle
                    // without changing its fill.
                    scene.rounded(x - 7.0, card_top - 2.0, 14.0, 14.0, 7.0, layer.color);
                    scene.rounded(x - 5.0, card_top, 10.0, 10.0, 5.0, casing);
                }
                if let Some(progress) = flashing {
                    // Three pulses that grow and fade: a hand-drawn canvas has no other way to say
                    // "this one", and a mark is 7 px wide.
                    let phase = (progress * 3.0) % 1.0;
                    let radius = 9.0 + 16.0 * phase;
                    let alpha = (1.0 - phase).clamp(0.0, 1.0);
                    scene.ring(
                        x,
                        centre,
                        radius,
                        casing.with_alpha((alpha * 190.0) as u8),
                    );
                }
                if on_break_left {
                    scene.half_disc(x, centre, 3.5, false, casing);
                    scene.half_disc(x, centre, 2.5, false, layer.color);
                } else if on_break_right {
                    scene.half_disc(x, centre, 3.5, true, casing);
                    scene.half_disc(x, centre, 2.5, true, layer.color);
                } else {
                    scene.rounded(x - 3.5, card_top + 1.5, 7.0, 7.0, 3.5, casing);
                    scene.rounded(x - 2.5, card_top + 2.5, 5.0, 5.0, 2.5, layer.color);
                }
            }
        }

        // 5. The range: one band per line, brackets on the real boundaries only.
        if let Some((start, end)) = state.session.selection.or(state.session.loop_range) {
            let lo = start.max(line.start);
            let hi = end.min(line.end);
            if hi > lo {
                let x1 = gutter + layout::time_to_x(lo, line, zoom);
                let x2 = gutter + layout::time_to_x(hi, line, zoom);
                let colour = palette.loop_colour;
                scene.rect(
                    x1,
                    card_top,
                    x2 - x1,
                    card_bottom - card_top,
                    colour.with_alpha(26),
                );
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

        // 6. The playhead: a white line and a triangle, overhanging the card gap.
        if playhead_line == Some(index) {
            let x = gutter + layout::time_to_x(state.session.playhead, line, zoom);
            scene.rect(x - 0.75, top, 1.5, line_height, palette.playhead);
            scene.triangle(x, top, 4.5, 5.0, palette.playhead);
        }

        // 7. The gutter, when it is on: only the line index, never a timecode.
        if state.show_numbers {
            scene.labels.push(Label {
                x: 10.0,
                y: (card_top + card_bottom) * 0.5 - 6.0,
                text: format!("{}", index + 1),
                colour: palette.text_dim,
                size: 9.0,
            });
        }
    }

    scene.push_path(wave, palette.wave_on_block());
    scene
}

impl Scene {
    /// The envelope as a filled sub-path: the upper edge left to right, the lower edge back.: the upper edge left to right, the lower edge back.
    /// Two columns per pixel, one colour, so it reads as a solid shape rather than drawn lines.
    #[allow(clippy::too_many_arguments)]
    #[allow(clippy::too_many_arguments)]
    fn waveform(
        &mut self,
        builder: &mut PathBuilder,
        x1: f32,
        x2: f32,
        line: &Line,
        zoom: f32,
        peaks: &Peaks,
        mid: f32,
        amplitude: f32,
        _colour: Color32,
    ) {
        if x2 - x1 < 1.0 {
            return;
        }
        // One sample per pixel: two per pixel doubles the points and the tessellation for a
        // difference no one can see at 1x.
        let steps = (x2 - x1).ceil().max(2.0) as usize;
        let step = (x2 - x1) / steps as f32;
        // A column spans a slice of time, and at fit zoom that slice holds many peak buckets:
        // sampling one instant aliases into a zigzag, so the column asks for the range it covers.
        // A column narrower than one peak bucket has no range to scan; it asks for its instant.
        let bucket = 1.0 / 120.0;
        let envelope = |column: usize| {
            let x = x1 + column as f32 * step;
            let t0 = layout::x_to_time(x, line, zoom);
            let t1 = layout::x_to_time(x + step, line, zoom);
            let peaks = if t1 - t0 < bucket {
                peaks.at(t0)
            } else {
                peaks.range(t0, t1)
            };
            (x, peaks)
        };
        for column in 0..=steps {
            let (x, (_, high)) = envelope(column);
            let y = mid - high.clamp(-1.0, 1.0) * amplitude;
            let at = self.at(x, y);
            if column == 0 {
                builder.move_to(at);
            } else {
                builder.line_to(at);
            }
        }
        for column in (0..=steps).rev() {
            let (x, (low, _)) = envelope(column);
            let y = mid - low.clamp(-1.0, 1.0) * amplitude;
            builder.line_to(self.at(x, y));
        }
        builder.close();
    }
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

    for (index, occurrence) in state.structure.occurrences.iter().enumerate() {
        let y1 = y_of(occurrence.start);
        let y2 = y_of(state.structure.end_of(index));
        let colour = part_colour(state, index);
        scene.rect(0.0, y1, width, (y2 - y1).max(1.0), colour.with_alpha(150));
    }

    // A continuous silhouette, one path over the whole piece.
    let rows = (height as usize).clamp(2, 2000);
    let mut builder = PathBuilder::fill();
    let span = duration / rows as f64;
    for row in 0..=rows {
        let t = row as f64 * span;
        let (_, high) = state.peaks.range(t, t + span);
        let y = row as f32 - high.clamp(-1.0, 1.0) * 7.0;
        let at = scene.at(width * 0.5, y);
        if row == 0 {
            builder.move_to(at);
        } else {
            builder.line_to(at);
        }
    }
    for row in (0..=rows).rev() {
        let t = row as f64 * span;
        let (low, _) = state.peaks.range(t, t + span);
        let y = row as f32 - low.clamp(-1.0, 1.0) * 7.0;
        builder.line_to(scene.at(width * 0.5, y));
    }
    builder.close();
    scene.push_path(builder, palette.wave.with_alpha(110));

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
fn segments_of(state: &ViewState, line: &Line) -> Vec<(usize, f64, f64)> {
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
    segments
}

fn part_colour(state: &ViewState, occurrence: usize) -> Color32 {
    state.structure.color_of(occurrence)
}

/// Between a colour and the surface: the casing of a mark handle, the veil over an ignored part.
fn alpha_mix(colour: Color32, surface: Color32, towards_surface: f32) -> Color32 {
    let mix = |a: u8, b: u8| (a as f32 * (1.0 - towards_surface) + b as f32 * towards_surface) as u8;
    Color32::from_rgb(
        mix(colour.r, surface.r),
        mix(colour.g, surface.g),
        mix(colour.b, surface.b),
    )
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
