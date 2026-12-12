//! The view: state, input and the two canvases. Everything the egui prototype keeps in a `struct`
//! plus a `frame()` method lives here as an `Entity` with `Render` and listeners, which is the
//! part of GPUI a reader has to feel to compare the two.

use std::rc::Rc;
use std::time::Duration;

use gpui_kit::base::actions::Cancel;
use gpui_kit::component::{
    ActiveTheme as _, Sizable as _,
    input::{Input, InputState},
    menu::ContextMenuExt as _,
    slider::SliderState,
};
use gpui_kit::*;

use crate::canvas::{self, ViewState, MINIMAP_WIDTH};
use crate::layout::{self, Breaker, Line};
use crate::marks::{self, Document, Target};
use crate::model::{self, Session};
use crate::palette::ThemePreset;
use crate::peaks::Peaks;
use crate::scroll::{Scroll, ScrollModel};

// The commands of the screen, as GPUI wants them: a unit struct per command, dispatchable by
// key binding, by the command palette, by a menu item — one table, the way #5 asked.
// Whether #5's settings file survives is the question; the answer starts here, because
// `KeyBinding::new` takes an action value, not a name.
actions!(
    waveform,
    [
        Fit,
        ZoomSelection,
        Isolate,
        TogglePlayhead,
        NextTheme,
        ZoomIn,
        ZoomOut,
        SeekBack,
        SeekForward,
        TogglePalette,
        PanelRight,
        PanelOff,
        DeleteMark,
        Undo,
        Redo,
        /// `m`: place a mark at the playhead, or take away the one it is on.
        MarkToggle,
        /// Put the playhead's line in the middle of the stack, and do the same for a mark the
        /// panel seeks to.
        CenterPlayhead,
        /// Bring the mark into the panel and flash it on the canvas: the context menu's
        /// `Show in panel`, once the author decided `Properties` was the wrong door for a label.
        ShowInPanel,
    ]
);

/// How many frames the canvas has painted, so "idle cost" is a measured number rather than a
/// guess: a reporter task prints the rate once a second when `SPIKE_REPORT=1`.
static FRAMES: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

pub fn note_frame() {
    FRAMES.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
}

static RENDERS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

pub fn render_count() -> u64 {
    RENDERS.load(std::sync::atomic::Ordering::Relaxed)
}

pub fn frame_count() -> u64 {
    FRAMES.load(std::sync::atomic::Ordering::Relaxed)
}

/// Wall time of the last frame's geometry build (prepaint) and its paint, in microseconds. Two
/// numbers rather than one, because the comparison in the report is about where the cost sits:
/// this spike rebuilds the whole stack into a path every frame, so the build half is the cost.
static LAST_BUILD_US: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
static LAST_PAINT_US: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
static BUILD_SUM_US: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
static BUILD_SAMPLES: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

pub fn note_build(elapsed: std::time::Duration) {
    let us = elapsed.as_micros() as u64;
    LAST_BUILD_US.store(us, std::sync::atomic::Ordering::Relaxed);
    BUILD_SUM_US.fetch_add(us, std::sync::atomic::Ordering::Relaxed);
    BUILD_SAMPLES.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
}

pub fn note_paint(elapsed: std::time::Duration) {
    LAST_PAINT_US.store(
        elapsed.as_micros() as u64,
        std::sync::atomic::Ordering::Relaxed,
    );
}

/// `(last build ms, last paint ms, mean build ms)`, for the footer and the report.
pub fn frame_times() -> (f32, f32, f32) {
    use std::sync::atomic::Ordering::Relaxed;
    let samples = BUILD_SAMPLES.load(Relaxed).max(1) as f32;
    (
        LAST_BUILD_US.load(Relaxed) as f32 / 1000.0,
        LAST_PAINT_US.load(Relaxed) as f32 / 1000.0,
        BUILD_SUM_US.load(Relaxed) as f32 / 1000.0 / samples,
    )
}

/// The waveform view: the #7 stack, its session state and the two canvases.
///
/// Everything the egui prototype keeps in a `Frame` struct plus a `frame()` method lives here as
/// an `Entity` with `Render` and listeners, which is the part of GPUI a reader has to feel to
/// compare the two. The window around it — dock, header, footer — is `workspace.rs`.
pub struct WaveformView {
    peaks: Rc<Peaks>,
    structure: Rc<model::Structure>,
    /// The marks, and the only undoable state this prototype has.
    document: Rc<Document>,
    /// The mark the pointer last picked; the canvas draws a ring around it.
    selected: Option<Target>,
    /// A layer shown alone (`only`): the panel's layer tab sets it, the `All` tab clears it.
    only: Option<usize>,
    /// The layer `m` places into, chosen by the panel's layer tab.
    armed: Option<usize>,
    /// The mark whose label is being edited, and where the field was opened.
    editing: Option<Target>,
    edit_surface: Option<EditSurface>,
    /// The mark the canvas field last loaded, so a new one reloads the text and a re-render does
    /// not overwrite what is being typed.
    shown_edit: Option<Target>,
    /// The canvas's own field. The panel keeps one too: the same mark can be renamed from either
    /// place, and the author asked for both.
    label: Entity<InputState>,
    /// A mark to flash for a moment, so the eye finds it after a seek. Hand-drawn canvases have no
    /// highlight primitive, so the view animates the ring itself.
    spotlight: Option<(Target, std::time::Instant)>,
    /// The mark the last right press landed on. The menu hangs off the canvas, so without this it
    /// opened wherever the pointer was, naming a mark somewhere else (#11).
    menu_target: Option<Target>,
    history: marks::History,
    /// The drag in progress, if the press landed on a mark.
    drag: Option<marks::Drag>,
    /// Where the dragged mark started, so the snap does not pull it back to the playhead it was
    /// grabbed on: a one-pixel move used to jump the mark onto the playhead.
    drag_origin: Option<f64>,
    /// What the line stack was last built from. Rebuilding it every frame was most of the cost of
    /// scrolling.
    lines_key: Option<(u32, u32, u32, u64, u64)>,
    /// Ask the panel to put the caret in the row editor on the next render: a double click on the
    /// canvas, `Properties`, and `m` when it places a mark that then wants a name.
    edit_prompt: bool,
    session: Session,
    breaker: Breaker,
    /// Pixels per second, one scale for every line.
    zoom: f32,
    /// Pixels per line; the other zoom factor, independent of the first.
    line_height: f32,
    scroll: Scroll,
    theme: ThemePreset,
    lines: Rc<Vec<Line>>,
    canvas_bounds: Option<Bounds<Pixels>>,
    focus: FocusHandle,
    playing: bool,
    task: Option<Task<()>>,
    /// The kit's slider owns its own drag state; the view keeps a subscription to hear about it.
    line_height_slider: Entity<SliderState>,
    _slider_subscription: Option<Subscription>,
    _label_subscription: Option<Subscription>,
    /// The last measured frame time, so the report can quote a number instead of a feeling.
    pub last_frame_ms: f32,
    /// The line-index gutter, off by default as in the #7 answer.
    show_numbers: bool,
    /// Where a drag on the canvas started, in seconds. The stack has no horizontal scroll, so a
    /// drag across a line break spans real time on two rows rather than a rectangle: the range is
    /// kept in time, and each line paints its own part of it.
    selection_anchor: Option<f64>,
    /// Sorbet by default: the #7 answer's palette, not the one the demo content hardcodes.
    part_palette: model::PartPalette,
    /// The app opens fitted, like the prototype.
    fitted: bool,
    /// `SPIKE_EMPTY=1`: an empty window, to tell GPUI's own idle cost from this spike's.
    empty: bool,
}

/// Where a label is being typed. The canvas opens a field over the mark handle, the panel opens one in
/// its row; the same mark can be renamed from either, so the view records which one asked.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum EditSurface {
    Canvas,
    Panel,
}

impl WaveformView {
    pub fn new(peaks: Peaks, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let duration = peaks.duration;
        let structure = Rc::new(model::demo_structure(duration, 7));
        let layers = model::demo_layers(&structure, duration, 7);
        let document = Rc::new(Document::demo(&layers));
        let session = Session::default();
        let mut spike = Self {
            peaks: Rc::new(peaks),
            structure,
            document,
            selected: None,
            only: None,
            armed: Some(0),
            editing: None,
            edit_surface: None,
            shown_edit: None,
            label: cx.new(|cx| InputState::new(window, cx).placeholder("label")),
            spotlight: None,
            menu_target: None,
            history: marks::History::default(),
            drag: None,
            drag_origin: None,
            lines_key: None,
            edit_prompt: false,
            session,
            breaker: Breaker::Parts,
            zoom: 900.0,
            line_height: 64.0,
            scroll: Scroll::new(ScrollModel::Inertia),
            theme: ThemePreset::GitHubDark,
            lines: Rc::new(Vec::new()),
            canvas_bounds: None,
            focus: cx.focus_handle(),
            playing: false,
            task: None,
            line_height_slider: cx.new(|_| {
                SliderState::new()
                    .min(18.0)
                    .max(200.0)
                    .default_value(64.0)
                    .step(1.0)
            }),
            _slider_subscription: None,
            _label_subscription: None,
            last_frame_ms: 0.0,
            show_numbers: false,
            selection_anchor: None,
            part_palette: model::PartPalette::Sorbet,
            fitted: false,
            empty: std::env::var("SPIKE_EMPTY").is_ok(),
        };
        let label = spike.label.clone();
        spike
            ._label_subscription
            .replace(cx.subscribe(&label, |this, _, event, cx| {
                if !matches!(event, gpui_kit::base::input::InputEvent::PressEnter { .. } | gpui_kit::base::input::InputEvent::Blur) {
                    return;
                }
                let Some(target) = this.editing else {
                    return;
                };
                let text = this.label.read(cx).value().to_string();
                this.commit_label(target, text);
                cx.notify();
            }));
        let slider = spike.line_height_slider.clone();
        spike._slider_subscription = Some(cx.subscribe(&slider, |this, _, event, cx| {
            if let gpui_kit::component::slider::SliderEvent::Change(value) = event {
                this.line_height = value.start();
                cx.notify();
            }
        }));
        // The loop range is a fixture: the demo piece loops bars 12 to 34. The selection used to be
        // one too, hardcoded so the band would show; now that a drag draws it, the view opens with
        // none and the band is what the pointer made.
        spike.session.loop_range = Some((12.0, 34.0));
        spike.restructure();
        spike
    }

    /// The canvas focus handle, for the tests that dispatch a command at the view.
    pub fn focus_handle(&self) -> FocusHandle {
        self.focus.clone()
    }

    /// The vertical scroll offset, for the headless wheel test.
    pub fn scroll_offset(&self) -> f32 {
        self.scroll.offset
    }

    /// The line break in use, for the header button.
    pub fn breaker(&self) -> Breaker {
        self.breaker
    }

    /// Toggle the line break, for the header button.
    pub fn cycle_breaker(&mut self) {
        self.breaker = match self.breaker {
            Breaker::Parts => Breaker::TimeGrid,
            Breaker::TimeGrid => Breaker::Parts,
        };
        if let Some(bounds) = self.canvas_bounds {
            self.rebuild_lines(f32::from(bounds.size.width));
        }
    }

    /// Fit the piece, for the header button and the `Fit` action.
    pub fn fit(&mut self) {
        let (width, height) = self.viewport();
        self.fit_piece(width, height);
    }

    /// Run the fake playhead, for the header switch.
    pub fn set_playing(&mut self, playing: bool, cx: &mut Context<Self>) {
        self.playing = playing;
        self.ensure_animating(cx);
    }

    pub fn playing(&self) -> bool {
        self.playing
    }

    pub fn line_height_slider(&self) -> Entity<SliderState> {
        self.line_height_slider.clone()
    }

    pub fn zoom(&self) -> f32 {
        self.zoom
    }

    pub fn line_height(&self) -> f32 {
        self.line_height
    }

    pub fn line_count(&self) -> usize {
        self.lines.len()
    }

    pub fn mark_count(&self) -> usize {
        self.document.count()
    }

    pub fn part_palette_label(&self) -> &'static str {
        self.part_palette.label()
    }

    pub fn scroll_model_label(&self) -> &'static str {
        self.scroll.model.label()
    }

    pub fn theme_label(&self) -> &'static str {
        self.theme.label()
    }

    pub fn playhead_timecode(&self) -> String {
        layout::timecode(self.session.playhead)
    }

    pub fn duration_timecode(&self) -> String {
        layout::timecode(self.structure.duration())
    }

    /// The structure, for the document panel.
    pub fn structure(&self) -> Rc<model::Structure> {
        self.structure.clone()
    }

    /// The mark layers, as the user edits them, for the document panel.
    pub fn document(&self) -> Rc<Document> {
        self.document.clone()
    }

    pub fn selected(&self) -> Option<Target> {
        self.selected
    }

    pub fn only(&self) -> Option<usize> {
        self.only
    }

    /// How many steps the undo stack holds, for the panel's readout.
    pub fn undo_depth(&self) -> usize {
        self.history.depth()
    }

    pub fn armed_layer(&self) -> Option<usize> {
        self.armed
    }

    /// Make a layer the one `m` places into, and the only one the canvas shows: the panel's layer
    /// tab does both, which is how `only` survives without a switch of its own.
    pub fn arm(&mut self, layer: usize) {
        self.armed = Some(layer);
        self.only = Some(layer);
    }

    /// Show every layer again, keeping the last armed one for placement: the `All` tab.
    pub fn show_all_layers(&mut self) {
        self.only = None;
    }

    /// The mark whose label is being edited.
    pub fn editing(&self) -> Option<Target> {
        self.editing
    }

    /// Whether the canvas, rather than the panel, owns the open field.
    pub fn edit_on_canvas(&self) -> bool {
        self.edit_surface == Some(EditSurface::Canvas)
    }

    /// The text the open field should show.
    pub fn editing_label(&self) -> String {
        self.editing
            .and_then(|target| self.document.label_of(target))
            .unwrap_or_default()
            .to_owned()
    }

    /// Open a field on a mark. Double clicking the mark handle asks for the canvas's, the panel's pencil
    /// for the panel's.
    pub fn begin_edit(&mut self, target: Target, surface: EditSurface) {
        self.selected = Some(target);
        self.editing = Some(target);
        self.edit_surface = Some(surface);
        self.edit_prompt = true;
    }

    /// Whether that surface should take the caret now, once.
    pub fn take_edit_prompt(&mut self, surface: EditSurface) -> bool {
        if self.edit_prompt && self.edit_surface == Some(surface) {
            self.edit_prompt = false;
            true
        } else {
            false
        }
    }

    pub fn end_edit(&mut self) {
        self.editing = None;
        self.edit_surface = None;
    }

    /// Where the mark handle of a mark is, in the canvas's own coordinates: the field the canvas opens
    /// sits above it.
    fn mark_handle_position(&self, target: Target) -> Option<(f32, f32)> {
        let time = self.document.time_of(target)?;
        let index = layout::line_index_at(&self.lines, time)?;
        let line = self.lines.get(index)?;
        let gutter = if self.show_numbers { 34.0 } else { 0.0 };
        let x = gutter + layout::time_to_x(time, line, self.zoom);
        let y = index as f32 * self.line_height - self.scroll.offset;
        Some((x, y))
    }

    /// Flash a mark for a moment. A hand-drawn canvas has no highlight primitive, so the view keeps
    /// the target and the clock and the canvas draws a ring that pulses and fades.
    pub fn spotlight(&mut self, target: Target) {
        self.selected = Some(target);
        self.spotlight = Some((target, std::time::Instant::now()));
    }

    /// The mark to flash, and how far through the flash it is, in 0..=1 for the canvas.
    fn flash(&self) -> Option<(Target, f32)> {
        const FLASH: std::time::Duration = std::time::Duration::from_millis(1400);
        let (target, started) = self.spotlight?;
        let elapsed = started.elapsed();
        if elapsed > FLASH {
            return None;
        }
        Some((target, elapsed.as_secs_f32() / FLASH.as_secs_f32()))
    }

    /// Show a mark in the panel and flash it on the canvas: what the right button's `Show in panel`
    /// does, so a mark clicked on the canvas can be found in a list of thirty.
    pub fn show_in_panel(&mut self, target: Target) {
        self.spotlight(target);
    }

    pub fn set_layer_visible(&mut self, layer: usize, visible: bool) {
        if let Some(target) = Rc::make_mut(&mut self.document).layers.get_mut(layer) {
            target.visible = visible;
        }
    }

    /// Show one layer alone without touching the others' switches. Hiding the marks of the other
    /// layers would lose that state, which is why `only` is an override rather than a write.
    pub fn set_only(&mut self, layer: Option<usize>) {
        self.only = layer;
    }

    /// Seek the playhead to a time, and centre it: the structure panel's rows.
    pub fn seek_to_time(&mut self, time: f64) {
        self.session.playhead = time.clamp(0.0, self.structure.duration());
        self.centre_playhead();
    }

    pub fn seek_to(&mut self, target: Target) {
        if let Some(time) = self.document.time_of(target) {
            self.session.playhead = time;
            self.centre_playhead();
            // A seek that lands on a mark nobody can find on screen is the complaint this answers.
            self.spotlight(target);
        }
    }

    /// Scroll the stack so the line the playhead is on sits in the middle of the canvas. The stack
    /// has no horizontal scroll, so "centre the playhead" is a vertical move: the row that holds
    /// the time you just seeked to comes back into view. Bound to `c`, and used by every seek a
    /// list makes — a mark clicked in the panel was otherwise playing somewhere off screen.
    pub fn centre_playhead(&mut self) {
        let scroll = self.playhead_scroll();
        self.scroll.jump_to(scroll);
    }

    /// The offset that puts the playhead's line in the middle, between the current bounds and
    /// none. Kept separate from [`Self::centre_playhead`] so a test can ask for the number.
    pub fn playhead_scroll(&self) -> f32 {
        let viewport = self
            .canvas_bounds
            .map(|bounds| f32::from(bounds.size.height))
            .unwrap_or(0.0);
        let index = self.playhead_line().unwrap_or(0) as f32;
        let centre = (index + 0.5) * self.line_height - viewport / 2.0;
        centre.clamp(0.0, self.max_scroll())
    }

    /// The index of the line that holds the playhead.
    pub fn playhead_line(&self) -> Option<usize> {
        let time = self.session.playhead;
        let last = self.lines.len().saturating_sub(1);
        self.lines
            .iter()
            .position(|line| marks::on_line(line.start, line.end, false, time))
            .or(Some(last))
            .filter(|_| !self.lines.is_empty())
    }

    /// The panel's `+`: place a mark at the playhead in that layer and open its editor.
    pub fn place_at_playhead(&mut self, layer: usize) {
        let time = self.snapped(self.session.playhead);
        self.history.open(&self.document.layers);
        if let Some(target) = Rc::make_mut(&mut self.document).place(layer, time, String::new()) {
            self.begin_edit(target, EditSurface::Panel);
        }
    }

    /// `m`: place a mark at the playhead, or take away the mark the playhead is on.
    ///
    /// The tolerance is `HIT_PX` at the current zoom, the same one a click uses, so what `m`
    /// reaches is what the canvas shows under the playhead.
    pub fn toggle_at_playhead(&mut self) {
        let Some(layer) = self.armed else {
            return;
        };
        let time = self.snapped(self.session.playhead);
        let tolerance = marks::HIT_PX as f64 / self.zoom.max(1.0) as f64;
        self.history.open(&self.document.layers);
        let outcome = marks::toggle(Rc::make_mut(&mut self.document), time, tolerance, layer);
        let placed = matches!(outcome, Some(marks::Toggle::Placed(_)));
        match outcome {
            Some(marks::Toggle::Placed(target)) => {
                // Mute: a mark is placed and selected, and nothing takes the caret. The name is
                // given later, by a double click on the mark handle or from the panel.
                self.selected = Some(target);
                self.spotlight(target);
            }
            Some(marks::Toggle::Deleted(target)) => {
                if self.selected == Some(target) {
                    self.selected = None;
                }
                self.spotlight = None;
            }
            None => {}
        }
        let _ = placed;
    }

    /// Commit the row editor's text as one undo step, and close the editor. Enter, and losing the
    /// focus, both land here; a stretch of typing is one step, not one per character.
    pub fn commit_label(&mut self, target: Target, label: String) {
        self.editing = None;
        let Some(current) = self.document.label_of(target) else {
            return;
        };
        if current == label {
            return;
        }
        self.history.open(&self.document.layers);
        Rc::make_mut(&mut self.document).rename(target, label);
    }

    /// The mark a right press named, if it named one.
    pub fn menu_target(&self) -> Option<Target> {
        self.menu_target
    }

    pub fn delete_target(&mut self, target: Target, cx: &mut Context<Self>) {
        self.delete_mark(target, cx);
    }

    /// The session, for the document panel's readouts.
    pub fn session(&self) -> &Session {
        &self.session
    }

    /// What the headless wheel test needs to tell "the event never arrived" from "there was
    /// nothing to scroll".
    pub fn debug_state(&self) -> (usize, f32, Option<(f32, f32)>, f32) {
        (
            self.lines.len(),
            self.max_scroll(),
            self.canvas_bounds
                .map(|b| (f32::from(b.size.width), f32::from(b.size.height))),
            self.line_height,
        )
    }

    fn palette(&self) -> crate::palette::Palette {
        self.theme.palette()
    }

    /// The line stack, rebuilt whenever the width, the zoom or the breaker changes.
    /// The line stack, rebuilt only when what it is built from changes. The prepaint step asks for
    /// it every frame, and rebuilding twenty thousand lines there was most of the cost of a scroll.
    fn rebuild_lines(&mut self, width: f32) {
        let region = self.session.region(self.structure.duration());
        let key = (
            width.to_bits(),
            self.zoom.to_bits(),
            self.breaker as u32,
            region.0.to_bits(),
            region.1.to_bits(),
        );
        if self.lines_key == Some(key) {
            return;
        }
        self.lines_key = Some(key);
        let max_span = (width as f64 / self.zoom as f64).max(0.05);
        self.lines = Rc::new(layout::build_lines(region, self.breaker, max_span, &self.structure));
    }

    fn snapshot(&self) -> ViewState {
        ViewState {
            peaks: self.peaks.clone(),
            structure: self.structure.clone(),
            document: self.document.clone(),
            selected: self.selected,
            only: self.only,
            session: Session {
                playhead: self.session.playhead,
                selection: self.session.selection,
                loop_range: self.session.loop_range,
                loop_on: self.session.loop_on,
                isolate: self.session.isolate,
            },
            lines: self.lines.clone(),
            zoom: self.zoom,
            line_height: self.line_height,
            scroll: self.scroll.offset,
            palette: self.palette(),
            show_numbers: self.show_numbers,
            flash: self.flash(),
        }
    }

    /// The demo structure hardcodes the Muted set; the #7 answer opens on Sorbet, so the
    /// palette is applied over the parts rather than baked into the content.
    ///
    /// The marks are not rebuilt: they are the user's, and a palette only repaints parts.
    fn restructure(&mut self) {
        let duration = self.structure.duration();
        let mut structure = model::demo_structure(duration, 7);
        let colours = self.part_palette.colours();
        for (part, colour) in structure.parts.iter_mut().zip(colours) {
            part.color = colour;
        }
        self.structure = Rc::new(structure);
    }

    fn fit_piece(&mut self, width: f32, height: f32) {
        let (start, end) = self.session.region(self.structure.duration());
        let span = (end - start).max(0.05);
        self.zoom = (width as f64 / span) as f32;
        self.rebuild_lines(width);
        let count = self.lines.len().max(1) as f32;
        let gap = 4.0;
        self.line_height = ((height / count) - gap).max(24.0);
        self.scroll.jump_to(0.0);
    }

    fn zoom_to_selection(&mut self, width: f32) {
        if let Some((start, end)) = self.session.selection.or(self.session.loop_range) {
            let span = (end - start).max(0.02);
            self.zoom = (width as f64 / span) as f32;
            self.rebuild_lines(width);
            self.scroll.jump_to(0.0);
        }
    }

    fn max_scroll(&self) -> f32 {
        let total = self.lines.len() as f32 * self.line_height;
        let viewport = self
            .canvas_bounds
            .map(|bounds| f32::from(bounds.size.height))
            .unwrap_or(0.0);
        (total - viewport).max(0.0)
    }

    /// The time under a window position. The y axis picks the line, the x axis picks the instant
    /// inside it — the canvas draws the stack, but the hit test is the view's, on top of the same
    /// `lines` the paint uses.
    ///
    /// A line holds only as much time as it spans at the current zoom, so a pointer past its right
    /// edge clamps to the line's end rather than running on into nothing: at fit zoom, rows are a
    /// few seconds wide and the rest of the window width is empty. Selecting across a line break
    /// means dragging down into the next row, which is what the stacked model asks for.
    fn time_at(&self, position: Point<Pixels>) -> Option<f64> {
        let bounds = self.canvas_bounds?;
        let x = f32::from(position.x) - f32::from(bounds.origin.x);
        let y = f32::from(position.y) - f32::from(bounds.origin.y) + self.scroll.offset;
        if x < 0.0 {
            return None;
        }
        let index = (y / self.line_height).floor().max(0.0) as usize;
        let line = self.lines.get(index).or_else(|| self.lines.last())?;
        Some(layout::x_to_time(x, line, self.zoom))
    }

    /// Everything the ticketing question calls "what a click hits first", in one place: the marks
    /// of the visible layers are tested before the waveform, the range selection and the edges
    /// keep their priority over the plain waveform.
    fn hit_test(&self, time: f64) -> Option<Target> {
        let tolerance = marks::HIT_PX as f64 / self.zoom.max(1.0) as f64;
        marks::target_at(&self.document, time, tolerance)
    }

    /// The times a placed or moved mark may snap to, per the switch.
    fn snap_candidates(&self) -> Vec<f64> {
        let edges: Vec<f64> = self
            .structure
            .occurrences
            .iter()
            .map(|occurrence| occurrence.start)
            .collect();
        marks::snap_candidates(self.session.playhead, &edges)
    }

    fn snapped(&self, time: f64) -> f64 {
        let candidates = self.snap_candidates();
        marks::snap(time, &candidates, self.zoom).clamp(0.0, self.structure.duration())
    }

    /// Snapping while a mark is dragged, minus the candidate it was grabbed on.
    ///
    /// A mark handle often sits on the playhead; without this the snap threshold pulled it straight back,
    /// so a one-pixel drag refused to happen. The playhead a mark started on is not a target, the
    /// part edges still are.
    fn snapped_drag(&self, time: f64) -> f64 {
        let Some(origin) = self.drag_origin else {
            return self.snapped(time);
        };
        let threshold = marks::SNAP_PX as f64 / self.zoom.max(1.0) as f64;
        let candidates: Vec<f64> = self
            .snap_candidates()
            .into_iter()
            .filter(|candidate| (candidate - origin).abs() > threshold)
            .collect();
        marks::snap(time, &candidates, self.zoom).clamp(0.0, self.structure.duration())
    }

    fn delete_mark(&mut self, target: Target, cx: &mut Context<Self>) {
        self.history.open(&self.document.layers);
        if Rc::make_mut(&mut self.document).delete(target) && self.selected == Some(target) {
            self.selected = None;
        }
        cx.notify();
    }

    /// Drop a selection that names a mark the document no longer has — after an undo, a delete.
    fn reconcile_selection(&mut self) {
        if let Some(target) = self.selected
            && self.document.time_of(target).is_none()
        {
            self.selected = None;
        }
    }

    /// Press: a mark under the pointer wins and starts a drag; the empty waveform seeks, draws the
    /// range, and drops the mark selection — a click outside a mark has to be able to deselect it,
    /// which it could not before (#11).
    ///
    /// The right button names the mark it lands on, and only that mark: the context menu belongs
    /// to the canvas, so without the hit test it opened wherever the pointer was.
    fn on_selection_down(
        &mut self,
        event: &MouseDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(time) = self.time_at(event.position) else {
            return;
        };
        window.focus(&self.focus, cx);

        if event.button == MouseButton::Right {
            self.menu_target = self.hit_test(time);
            if let Some(hit) = self.menu_target {
                self.selected = Some(hit);
            }
            cx.notify();
            return;
        }
        if event.button != MouseButton::Left {
            return;
        }

        // A press on the canvas closes whatever the panel was editing, unless the press landed on
        // the mark being edited.
        self.editing = None;
        self.menu_target = None;

        if let Some(hit) = self.hit_test(time) {
            // A press anywhere ends the previous range: the mark wins the pointer, the band was
            // the waveform's gesture, and one press should not leave two selections live.
            self.session.selection = None;
            self.selected = Some(hit);
            self.drag = Some(marks::Drag::press(hit, &self.document, &mut self.history));
            self.drag_origin = self.document.time_of(hit);
            if event.click_count >= 2 {
                self.begin_edit(hit, EditSurface::Canvas);
            }
            cx.notify();
            return;
        }

        self.selection_anchor = Some(time);
        self.session.selection = None;
        self.session.playhead = time;
        // The empty waveform deselects. The canvas is one element, so this is the only place a
        // click outside a mark can reach.
        self.selected = None;
        cx.notify();
    }

    /// Drag: a grabbed mark moves and its undo step opens at the first real move; a press on the
    /// waveform draws the range as before.
    fn on_selection_drag(
        &mut self,
        event: &MouseMoveEvent,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if event.pressed_button != Some(MouseButton::Left) {
            return;
        }
        let Some(time) = self.time_at(event.position) else {
            return;
        };
        if let Some(mut drag) = self.drag.take() {
            let time = self.snapped_drag(time);
            let target = drag.target;
            if Rc::make_mut(&mut self.document).move_to(target, time) {
                drag.moved(&mut self.history);
                self.drag = Some(drag);
                cx.notify();
            } else {
                // The mark vanished under the drag (an undo while dragging): drop the gesture.
                self.reconcile_selection();
            }
            return;
        }
        let Some(anchor) = self.selection_anchor else {
            return;
        };
        let (lo, hi) = (anchor.min(time), anchor.max(time));
        // A few milliseconds is a click with a shaky hand, not a range: hide it rather than draw a
        // sliver the brackets would overlap.
        self.session.selection = (hi - lo > 0.002).then_some((lo, hi));
        cx.notify();
    }

    /// Release ends the drag. The range stays, because the next command (`z` to zoom, `i` to
    /// isolate) reads it.
    fn on_selection_up(
        &mut self,
        _: &MouseUpEvent,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some(drag) = self.drag.take() {
            drag.release();
            self.drag_origin = None;
            self.selection_anchor = None;
            cx.notify();
            return;
        }
        self.selection_anchor = None;
        cx.notify();
    }

    fn on_wheel(&mut self, event: &ScrollEvent, window: &mut Window, cx: &mut Context<Self>) {
        let dy: f32 = match event.delta {
            ScrollDelta::Pixels(delta) => f32::from(delta.y),
            ScrollDelta::Lines(delta) => delta.y * 48.0,
        };
        let modifiers = window.modifiers();
        if modifiers.control || modifiers.platform {
            self.zoom_around(event.position.y, dy, cx);
        } else if modifiers.alt {
            self.line_height = (self.line_height + dy * 0.2).clamp(18.0, 400.0);
            cx.notify();
        } else {
            self.scroll.wheel(-dy);
            let max = self.max_scroll();
            self.scroll.clamp(max);
            cx.notify();
        }
        self.ensure_animating(cx);
    }

    /// `ctrl+wheel` keeps the row under the pointer where it is: the anchor of the stacked model,
    /// which has no horizontal offset to anchor.
    fn zoom_around(&mut self, pointer_y: Pixels, dy: f32, cx: &mut Context<Self>) {
        let Some(bounds) = self.canvas_bounds else {
            return;
        };
        let y = f32::from(pointer_y) - f32::from(bounds.origin.y) + self.scroll.offset;
        let row = (y / self.line_height).max(0.0);
        let factor = if dy > 0.0 { 1.12 } else { 1.0 / 1.12 };
        let width = f32::from(bounds.size.width);
        self.zoom = (self.zoom * factor).clamp(0.5, 40_000.0);
        self.rebuild_lines(width);
        let new_row_top = row * self.line_height;
        self.scroll
            .jump_to((new_row_top - (y - self.scroll.offset)).max(0.0));
        cx.notify();
    }

    fn on_key(&mut self, event: &KeyDownEvent, _window: &mut Window, cx: &mut Context<Self>) {
        let key = event.keystroke.key.as_str();
        let width = self
            .canvas_bounds
            .map(|bounds| f32::from(bounds.size.width))
            .unwrap_or(1400.0);
        let height = self
            .canvas_bounds
            .map(|bounds| f32::from(bounds.size.height))
            .unwrap_or(800.0);
        let _ = (width, height);
        match key {
            "1" => self.breaker = Breaker::TimeGrid,
            "2" => self.breaker = Breaker::Parts,
            "n" => self.show_numbers = !self.show_numbers,
            "p" => {
                self.part_palette = match self.part_palette {
                    model::PartPalette::Sorbet => model::PartPalette::Muted,
                    model::PartPalette::Muted => model::PartPalette::Mineral,
                    model::PartPalette::Mineral => model::PartPalette::Signal,
                    model::PartPalette::Signal => model::PartPalette::Sorbet,
                };
                self.restructure();
            }
            // The wheel's model is a prototype variable, not an app command; `m` now places, so
            // the model moved to `w`.
            "w" => self.scroll.set_model(self.scroll.model.next()),
            // `suppr` and nothing else: `backspace` was on the same arm in the egui pass and the
            // author did not want it.
            "delete" => {
                if let Some(target) = self.selected {
                    self.delete_mark(target, cx);
                    return;
                }
            }
            // Drops the selection and any open row editor. The keyboard's way out of a mark.
            "escape" => {
                self.selected = None;
                self.editing = None;
                self.menu_target = None;
            }
            _ => {}
        }
        cx.notify();
    }

    // The commands themselves, one method per `Action`. The palette and the keymap below both
    // land here, which is the whole point of the exercise.

    fn act_fit(&mut self, _: &Fit, _: &mut Window, cx: &mut Context<Self>) {
        let (width, height) = self.viewport();
        self.fit_piece(width, height);
        cx.notify();
    }

    fn act_zoom_selection(&mut self, _: &ZoomSelection, _: &mut Window, cx: &mut Context<Self>) {
        let (width, _) = self.viewport();
        self.zoom_to_selection(width);
        cx.notify();
    }

    fn act_isolate(&mut self, _: &Isolate, _: &mut Window, cx: &mut Context<Self>) {
        let (width, _) = self.viewport();
        self.session.isolate = self.session.selection.or(self.session.loop_range);
        self.rebuild_lines(width);
        cx.notify();
    }

    fn act_toggle_playhead(&mut self, _: &TogglePlayhead, _: &mut Window, cx: &mut Context<Self>) {
        self.playing = !self.playing;
        self.ensure_animating(cx);
        cx.notify();
    }

    fn act_next_theme(&mut self, _: &NextTheme, _: &mut Window, cx: &mut Context<Self>) {
        self.theme = self.theme.next();
        cx.notify();
    }

    fn act_zoom_in(&mut self, _: &ZoomIn, _: &mut Window, cx: &mut Context<Self>) {
        let (width, _) = self.viewport();
        self.zoom *= 1.2;
        self.rebuild_lines(width);
        cx.notify();
    }

    fn act_zoom_out(&mut self, _: &ZoomOut, _: &mut Window, cx: &mut Context<Self>) {
        let (width, _) = self.viewport();
        self.zoom /= 1.2;
        self.rebuild_lines(width);
        cx.notify();
    }

    fn act_seek_back(&mut self, _: &SeekBack, _: &mut Window, cx: &mut Context<Self>) {
        self.session.playhead = (self.session.playhead - 1.0).max(0.0);
        cx.notify();
    }

    fn act_seek_forward(&mut self, _: &SeekForward, _: &mut Window, cx: &mut Context<Self>) {
        self.session.playhead =
            (self.session.playhead + 1.0).min(self.structure.duration());
        cx.notify();
    }

    fn act_mark_toggle(&mut self, _: &MarkToggle, _: &mut Window, cx: &mut Context<Self>) {
        self.toggle_at_playhead();
        cx.notify();
    }

    fn act_center_playhead(
        &mut self,
        _: &CenterPlayhead,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.centre_playhead();
        cx.notify();
    }

    /// The context menu's `Show in panel`: select the mark and flash it, so it can be found in the
    /// list. No field: a right click should not start typing.
    fn act_show_in_panel(&mut self, _: &ShowInPanel, _: &mut Window, cx: &mut Context<Self>) {
        if let Some(target) = self.menu_target {
            self.show_in_panel(target);
            self.ensure_animating(cx);
            cx.notify();
        }
    }

    fn act_delete_mark(&mut self, _: &DeleteMark, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(target) = self.selected {
            self.delete_mark(target, cx);
            // The menu that offered the same command is still open, and its `Cancel` dismisses it:
            // deleting a mark from a menu that hangs around afterwards reads as a failure.
            window.dispatch_action(Box::new(Cancel), cx);
        }
    }

    fn act_undo(&mut self, _: &Undo, _: &mut Window, cx: &mut Context<Self>) {
        let current = self.document.layers.clone();
        if let Some(previous) = self.history.undo(&current) {
            Rc::make_mut(&mut self.document).layers = previous;
            self.reconcile_selection();
            cx.notify();
        }
    }

    fn act_redo(&mut self, _: &Redo, _: &mut Window, cx: &mut Context<Self>) {
        let current = self.document.layers.clone();
        if let Some(next) = self.history.redo(&current) {
            Rc::make_mut(&mut self.document).layers = next;
            self.reconcile_selection();
            cx.notify();
        }
    }

    fn viewport(&self) -> (f32, f32) {
        (
            self.canvas_bounds
                .map(|bounds| f32::from(bounds.size.width))
                .unwrap_or(1400.0),
            self.canvas_bounds
                .map(|bounds| f32::from(bounds.size.height))
                .unwrap_or(800.0),
        )
    }

    /// One timer does both jobs — a gliding wheel and a running playhead — and stops as soon as
    /// neither needs a frame.
    fn ensure_animating(&mut self, cx: &mut Context<Self>) {
        if self.task.is_some() {
            return;
        }
        self.task = Some(cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(Duration::from_millis(16)).await;
                let again = this
                    .update(cx, |this, cx| {
                        let mut again = this.scroll.tick();
                        if this.playing {
                            this.session.playhead += 1.0 / 60.0;
                            if this.session.playhead >= this.structure.duration() {
                                this.playing = false;
                            }
                            again = true;
                        }
                        this.scroll.clamp(this.max_scroll());
                        if this.flash().is_some() {
                            again = true;
                        } else {
                            this.spotlight = None;
                        }
                        if again {
                            cx.notify();
                        } else {
                            this.task = None;
                        }
                        again
                    })
                    .unwrap_or(false);
                if !again {
                    break;
                }
            }
        }));
    }
}

impl Render for WaveformView {
    // `AnyElement` unifies the early returns below; the trait declares `impl IntoElement`, so the
    // signature refines it and the frame root is boxed. Accepted here, and worth knowing.
    #[allow(refining_impl_trait)]
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        RENDERS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        if self.empty {
            return div().size_full().into_any_element();
        }
        // The canvas's label field: load the mark's text when a new one opens, and take the caret
        // when the double click asked for it.
        if self.editing != self.shown_edit {
            self.shown_edit = self.editing;
            let text = self.editing_label();
            self.label
                .update(cx, |state, cx| state.set_value(text, window, cx));
        }
        if self.take_edit_prompt(EditSurface::Canvas) {
            self.label.update(cx, |state, cx| state.focus(window, cx));
        }
        let field = self.editing.filter(|_| self.edit_on_canvas()).and_then(|target| {
            let (x, y) = self.mark_handle_position(target)?;
            // Above the mark handle when there is room, below it otherwise, and never off the canvas:
            // a mark at the very start of the piece put the field half outside the window.
            let width = self
                .canvas_bounds
                .map(|bounds| f32::from(bounds.size.width))
                .unwrap_or(600.0);
            let left = (x - 70.0).clamp(4.0, (width - 160.0).max(4.0));
            let top = if y > 44.0 { y - 34.0 } else { y + 18.0 };
            Some(
                div()
                    .absolute()
                    .left(px(left))
                    .top(px(top))
                    .w(px(150.0))
                    .child(Input::new(&self.label).small().cleanable(false)),
            )
        });

        let entity = cx.entity();
        let menu_entity = entity.clone();

        let main_entity = entity.clone();
        let main_canvas = canvas(
            move |bounds, _window, cx| {
                let width = f32::from(bounds.size.width);
                let height = f32::from(bounds.size.height);
                let started = std::time::Instant::now();
                let scene = main_entity.update(cx, |this, _| {
                    this.canvas_bounds = Some(bounds);
                    if !this.fitted {
                        this.fitted = true;
                        this.fit_piece(width, height);
                    }
                    this.rebuild_lines(width);
                    this.scroll.clamp(this.max_scroll());
                    let state = this.snapshot();
                    canvas::build(&state, bounds.origin, width, height)
                });
                note_build(started.elapsed());
                scene
            },
            |_bounds, scene, window, cx| {
                note_frame();
                let started = std::time::Instant::now();
                canvas::paint(&scene, window, cx);
                note_paint(started.elapsed());
            },
        )
        .size_full();

        let minimap_entity = entity.clone();
        let minimap_canvas = canvas(
            move |bounds, _window, cx| {
                let width = f32::from(bounds.size.width);
                let height = f32::from(bounds.size.height);
                minimap_entity.update(cx, |this, _| {
                    let state = this.snapshot();
                    canvas::build_minimap(&state, bounds.origin, width, height)
                })
            },
            |_bounds, scene, window, cx| canvas::paint(&scene, window, cx),
        )
        .size_full();

        // `SPIKE_BARE=1`: the two canvases and nothing else, no header, no listeners. It isolates
        // which part of the tree keeps the event loop awake.
        let bare = std::env::var("SPIKE_BARE").is_ok();
        let root = div()
            .flex()
            .flex_col()
            .size_full();
        if bare {
            return root
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .flex_1()
                        .overflow_hidden()
                        .child(div().flex_1().relative().overflow_hidden().child(main_canvas))
                        .child(
                            div()
                                .w(px(MINIMAP_WIDTH))
                                .flex_none()
                                .relative()
                                .overflow_hidden()
                                .child(minimap_canvas),
                        ),
                )
                .into_any_element();
        }
        div()
            .flex()
            .flex_row()
            .size_full()
            .bg(cx.theme().colors.background)
            .text_color(cx.theme().colors.foreground)
            .track_focus(&self.focus)
            .key_context("waveform")
            .on_key_down(cx.listener(Self::on_key))
            .on_scroll(cx.listener(Self::on_wheel))
            .on_action(cx.listener(Self::act_fit))
            .on_action(cx.listener(Self::act_zoom_selection))
            .on_action(cx.listener(Self::act_isolate))
            .on_action(cx.listener(Self::act_toggle_playhead))
            .on_action(cx.listener(Self::act_next_theme))
            .on_action(cx.listener(Self::act_zoom_in))
            .on_action(cx.listener(Self::act_zoom_out))
            .on_action(cx.listener(Self::act_seek_back))
            .on_action(cx.listener(Self::act_seek_forward))
            .on_action(cx.listener(Self::act_delete_mark))
            .on_action(cx.listener(Self::act_mark_toggle))
            .on_action(cx.listener(Self::act_center_playhead))
            .on_action(cx.listener(Self::act_show_in_panel))
            .on_action(cx.listener(Self::act_undo))
            .on_action(cx.listener(Self::act_redo))
            .child(
                div()
                    .flex_1()
                    .relative()
                    .overflow_hidden()
                    .on_mouse_down(MouseButton::Left, cx.listener(Self::on_selection_down))
                    // The right button only picks the mark under the pointer, so the menu below
                    // names the thing it acts on; with no mark hit, it produces no items and the
                    // menu does not open at all.
                    .on_mouse_down(MouseButton::Right, cx.listener(Self::on_selection_down))
                    .on_mouse_move(cx.listener(Self::on_selection_drag))
                    .on_mouse_up(MouseButton::Left, cx.listener(Self::on_selection_up))
                    .context_menu(move |menu, _window, cx| {
                        if menu_entity.read(cx).menu_target().is_some() {
                            menu.menu("Show in panel", Box::new(ShowInPanel))
                                .separator()
                                .menu("Delete mark", Box::new(DeleteMark))
                        } else {
                            menu
                        }
                    })
                    .child(main_canvas)
                    .children(field),
            )
            .child(
                div()
                    .w(px(MINIMAP_WIDTH))
                    .flex_none()
                    .relative()
                    .overflow_hidden()
                    .child(minimap_canvas),
            )
            .into_any_element()
    }
}
