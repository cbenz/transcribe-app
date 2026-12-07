//! The view: state, input and the two canvases. Everything the egui prototype keeps in a `struct`
//! plus a `frame()` method lives here as an `Entity` with `Render` and listeners, which is the
//! part of GPUI a reader has to feel to compare the two.

use std::rc::Rc;
use std::time::Duration;

use gpui_kit::component::{ActiveTheme as _, menu::ContextMenuExt as _, slider::SliderState};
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
        CycleLayer,
        CycleLayerBack,
    ]
);

/// The six rows of the switchboard, as the panel draws them. The value lives in
/// [`marks::Switches`]; this only names which row a click cycled.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SwitchRow {
    Place,
    Snap,
    Delete,
    Layer,
    Label,
    DragUndo,
}

impl SwitchRow {
    pub const ALL: &'static [Self] = &[
        Self::Place,
        Self::Snap,
        Self::Delete,
        Self::Layer,
        Self::Label,
        Self::DragUndo,
    ];

    pub fn title(self) -> &'static str {
        match self {
            Self::Place => "place",
            Self::Snap => "snap",
            Self::Delete => "delete",
            Self::Layer => "layer",
            Self::Label => "label",
            Self::DragUndo => "drag undo",
        }
    }
}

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
    /// A layer shown alone (`only`), which hides the others without touching their switches.
    only: Option<usize>,
    /// The six answers the panel writes and the gestures read.
    switches: marks::Switches,
    history: marks::History,
    /// The drag in progress, if the press landed on a mark.
    drag: Option<marks::Drag>,
    /// Where a press landed on the waveform, so a release that never became a range can place a
    /// mark there under the `armed click` value.
    armed_click: Option<f64>,
    /// Ask the panel to put the caret in its label field on the next render: `prompt on place`,
    /// and the double click on the canvas.
    label_focus: bool,
    /// Whether the current stretch of typing already opened its undo step.
    label_step_open: bool,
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

impl WaveformView {
    pub fn new(peaks: Peaks, cx: &mut Context<Self>) -> Self {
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
            switches: marks::Switches::default(),
            history: marks::History::default(),
            drag: None,
            armed_click: None,
            label_focus: false,
            label_step_open: true,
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
            last_frame_ms: 0.0,
            show_numbers: false,
            selection_anchor: None,
            part_palette: model::PartPalette::Sorbet,
            fitted: false,
            empty: std::env::var("SPIKE_EMPTY").is_ok(),
        };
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

    /// Whether the panel should take the caret into its label field now.
    pub fn take_label_focus(&mut self) -> bool {
        std::mem::take(&mut self.label_focus)
    }

    /// The label of the selected mark, for the panel's field.
    pub fn selected_label(&self) -> String {
        self.selected
            .and_then(|target| self.document.label_of(target))
            .unwrap_or_default()
            .to_owned()
    }

    /// A new stretch of typing: the next character opens a fresh undo step, but only one.
    pub fn begin_label_edit(&mut self) {
        self.label_step_open = false;
    }

    /// The line the switchboard draws for one row.
    pub fn switch_value(&self, row: SwitchRow) -> &'static str {
        match row {
            SwitchRow::Place => self.switches.place.label(),
            SwitchRow::Snap => self.switches.snap.label(),
            SwitchRow::Delete => self.switches.delete.label(),
            SwitchRow::Layer => self.switches.layer.label(),
            SwitchRow::Label => self.switches.label.label(),
            SwitchRow::DragUndo => self.switches.drag_undo.label(),
        }
    }

    /// Cycle one answer of the switchboard. A prototype is a comparison, so every value has to be
    /// reachable without a rebuild.
    pub fn cycle_switch(&mut self, row: SwitchRow) {
        match row {
            SwitchRow::Place => self.switches.place = self.switches.place.next(),
            SwitchRow::Snap => self.switches.snap = self.switches.snap.next(),
            SwitchRow::Delete => self.switches.delete = self.switches.delete.next(),
            SwitchRow::Layer => self.switches.layer = self.switches.layer.next(),
            SwitchRow::Label => self.switches.label = self.switches.label.next(),
            SwitchRow::DragUndo => self.switches.drag_undo = self.switches.drag_undo.next(),
        }
    }

    pub fn armed_layer(&self) -> Option<usize> {
        self.switches.armed
    }

    /// Make a layer the one a plain click places into.
    pub fn arm(&mut self, layer: usize) {
        self.switches.armed = Some(layer);
    }

    /// Move the armed layer, either way round, skipping hidden ones so a cycle lands on something
    /// the pointer can reach.
    pub fn cycle_layer(&mut self, backwards: bool) {
        let count = self.document.layers.len();
        if count == 0 {
            return;
        }
        let start = self.switches.armed.unwrap_or(0);
        let step = if backwards { count - 1 } else { 1 };
        for offset in 1..=count {
            let candidate = (start + offset * step) % count;
            if self.document.layers[candidate].visible {
                self.switches.armed = Some(candidate);
                return;
            }
        }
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

    pub fn seek_to(&mut self, target: Target) {
        if let Some(time) = self.document.time_of(target) {
            self.session.playhead = time;
            self.selected = Some(target);
            self.label_step_open = false;
        }
    }

    /// The panel's `+`: place a mark at the playhead in that layer.
    pub fn place_at_playhead(&mut self, layer: usize) {
        let time = self.snapped(self.session.playhead);
        self.history.open(&self.document.layers);
        if let Some(target) = Rc::make_mut(&mut self.document).place(layer, time, String::new()) {
            self.selected = Some(target);
            self.label_step_open = false;
        }
    }

    /// Typing in the panel's label field. One undo step per stretch of typing, and none for a
    /// change that leaves the label where it was.
    pub fn set_label(&mut self, label: String) {
        let Some(target) = self.selected else {
            return;
        };
        if self.document.label_of(target) == Some(label.as_str()) {
            return;
        }
        if !self.label_step_open {
            self.history.open(&self.document.layers);
            self.label_step_open = true;
        }
        Rc::make_mut(&mut self.document).rename(target, label);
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
    fn rebuild_lines(&mut self, width: f32) {
        let region = self.session.region(self.structure.duration());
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
    /// of the reachable layers are tested before the waveform, the range selection and the edges
    /// keep their priority over the plain waveform.
    fn hit_test(&self, time: f64) -> Option<Target> {
        let tolerance = marks::HIT_PX as f64 / self.zoom.max(1.0) as f64;
        marks::target_at(
            &self.document,
            time,
            tolerance,
            self.switches.armed,
            self.switches.layer.only_arms(),
        )
    }

    /// The times a placed or moved mark may snap to, per the switch.
    fn snap_candidates(&self) -> Vec<f64> {
        let edges: Vec<f64> = self
            .structure
            .occurrences
            .iter()
            .map(|occurrence| occurrence.start)
            .collect();
        marks::snap_candidates(self.switches.snap, self.session.playhead, &edges)
    }

    fn snapped(&self, time: f64) -> f64 {
        let candidates = self.snap_candidates();
        marks::snap(time, &candidates, self.zoom).clamp(0.0, self.structure.duration())
    }

    fn place_at(&mut self, time: f64, cx: &mut Context<Self>) {
        let Some(layer) = self.switches.armed else {
            return;
        };
        let time = self.snapped(time);
        self.history.open(&self.document.layers);
        let document = Rc::make_mut(&mut self.document);
        if let Some(target) = document.place(layer, time, String::new()) {
            self.selected = Some(target);
            self.label_step_open = false;
            if self.switches.label.prompts_on_place() {
                self.label_focus = true;
            }
        }
        cx.notify();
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

    /// Press: a mark under the pointer wins and starts a drag; `alt`+click places or deletes; the
    /// empty waveform keeps its seek-and-select behaviour and remembers where it landed, so a
    /// release that never became a range can place a mark there under `armed click`.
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
            if let Some(hit) = self.hit_test(time) {
                self.selected = Some(hit);
                self.label_step_open = false;
                cx.notify();
            }
            return;
        }
        if event.button != MouseButton::Left {
            return;
        }

        if event.modifiers.alt {
            if self.switches.delete.accepts_alt_click()
                && let Some(hit) = self.hit_test(time)
            {
                self.delete_mark(hit, cx);
                return;
            }
            if self.switches.place.accepts_alt_click() {
                self.place_at(time, cx);
            }
            // `alt`+click never seeks: it is the placement and deletion gesture.
            return;
        }

        if let Some(hit) = self.hit_test(time) {
            // A press anywhere ends the previous range: the mark wins the pointer, the band was
            // the waveform's gesture, and one press should not leave two selections live.
            self.session.selection = None;
            self.armed_click = None;
            self.selected = Some(hit);
            self.label_step_open = false;
            if event.click_count >= 2 && self.switches.label.edits_on_double_click() {
                self.label_focus = true;
            }
            self.drag = Some(marks::Drag::press(
                hit,
                &self.document,
                self.switches.drag_undo,
                &mut self.history,
            ));
            cx.notify();
            return;
        }

        self.selection_anchor = Some(time);
        self.armed_click = Some(time);
        self.session.selection = None;
        self.session.playhead = time;
        cx.notify();
    }

    /// Drag: a grabbed mark moves, and the undo step opens where the switch says it does; a press
    /// on the waveform draws the range as before.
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
            let time = self.snapped(time);
            let target = drag.target;
            if Rc::make_mut(&mut self.document).move_to(target, time) {
                drag.moved(self.switches.drag_undo, &mut self.history);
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

    /// Release ends the drag and, under `armed click`, places the mark a click on the empty
    /// waveform asked for. The range stays, because the next command (`z` to zoom, `i` to isolate)
    /// reads it.
    fn on_selection_up(
        &mut self,
        _: &MouseUpEvent,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some(drag) = self.drag.take() {
            drag.release(self.switches.drag_undo, &mut self.history);
            self.armed_click = None;
            self.selection_anchor = None;
            cx.notify();
            return;
        }
        let placed = self.armed_click.take();
        let was_click = self.session.selection.is_none() && self.selection_anchor.take().is_some();
        if let Some(time) = placed
            && was_click
            && self.switches.place.accepts_armed_click()
        {
            self.place_at(time, cx);
            return;
        }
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
            "m" => self.scroll.set_model(self.scroll.model.next()),
            // The delete key always works, whatever the `delete` switch says: a value that can
            // leave the user with no way to remove a mark would answer nothing.
            "delete" | "backspace" => {
                if let Some(target) = self.selected {
                    self.delete_mark(target, cx);
                    return;
                }
            }
            // Plain `tab` never reaches this listener on gpui-kit 0.11: the Root binds it to its
            // focus traversal. The cycle is a bound action instead, on `secondary-tab`.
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

    fn act_cycle_layer(&mut self, _: &CycleLayer, _: &mut Window, cx: &mut Context<Self>) {
        if self.switches.layer.accepts_cycle_key() {
            self.cycle_layer(false);
            cx.notify();
        }
    }

    fn act_cycle_layer_back(
        &mut self,
        _: &CycleLayerBack,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.switches.layer.accepts_cycle_key() {
            self.cycle_layer(true);
            cx.notify();
        }
    }

    fn act_delete_mark(&mut self, _: &DeleteMark, _: &mut Window, cx: &mut Context<Self>) {
        if let Some(target) = self.selected {
            self.delete_mark(target, cx);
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
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        RENDERS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        if self.empty {
            return div().size_full().into_any_element();
        }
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
            .on_action(cx.listener(Self::act_cycle_layer))
            .on_action(cx.listener(Self::act_cycle_layer_back))
            .on_action(cx.listener(Self::act_undo))
            .on_action(cx.listener(Self::act_redo))
            .child(
                div()
                    .flex_1()
                    .relative()
                    .overflow_hidden()
                    .on_mouse_down(MouseButton::Left, cx.listener(Self::on_selection_down))
                    // The right button only picks the mark under the pointer, so a context menu
                    // always names the thing it acts on.
                    .on_mouse_down(MouseButton::Right, cx.listener(Self::on_selection_down))
                    .on_mouse_move(cx.listener(Self::on_selection_drag))
                    .on_mouse_up(MouseButton::Left, cx.listener(Self::on_selection_up))
                    .context_menu(move |menu, _window, cx| {
                        if menu_entity.read(cx).selected().is_some() {
                            menu.menu("Delete mark", Box::new(DeleteMark))
                        } else {
                            menu
                        }
                    })
                    .child(main_canvas),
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
