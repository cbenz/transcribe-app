//! The view: state, input and the two canvases. Everything the egui prototype keeps in a `struct`
//! plus a `frame()` method lives here as an `Entity` with `Render` and listeners, which is the
//! part of GPUI a reader has to feel to compare the two.

use std::rc::Rc;
use std::time::Duration;

use gpui_kit::component::{
    ActiveTheme as _,
    Sizable as _,
    button::Button,
    slider::{Slider, SliderState},
    switch::Switch,
};
use gpui_kit::*;

use crate::canvas::{self, ViewState, MINIMAP_WIDTH};
use crate::layout::{self, Breaker, Line};
use crate::model::{self, Session};
use crate::palette::{rgba, ThemePreset};
use crate::peaks::Peaks;
use crate::scroll::{Scroll, ScrollModel};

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

pub struct Spike {
    peaks: Rc<Peaks>,
    structure: Rc<model::Structure>,
    layers: Rc<Vec<model::Layer>>,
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
    /// The line-index gutter, off by default as in the ticket 08 answer.
    show_numbers: bool,
    /// Sorbet by default: the ticket 08 answer's palette, not the one the demo content hardcodes.
    part_palette: model::PartPalette,
    /// The app opens fitted, like the prototype.
    fitted: bool,
    /// `SPIKE_EMPTY=1`: an empty window, to tell GPUI's own idle cost from this spike's.
    empty: bool,
}

impl Spike {
    pub fn new(peaks: Peaks, cx: &mut Context<Self>) -> Self {
        let duration = peaks.duration;
        let structure = Rc::new(model::demo_structure(duration, 7));
        let layers = Rc::new(model::demo_layers(&structure, duration, 7));
        let session = Session::default();
        let mut spike = Self {
            peaks: Rc::new(peaks),
            structure,
            layers,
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
        spike.session.loop_range = Some((12.0, 34.0));
        spike.session.selection = Some((12.0, 34.0));
        spike.restructure();
        spike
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
            layers: self.layers.clone(),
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

    /// The demo structure hardcodes the Muted set; the ticket 08 answer opens on Sorbet, so the
    /// palette is applied over the parts rather than baked into the content.
    fn restructure(&mut self) {
        let duration = self.structure.duration();
        let mut structure = model::demo_structure(duration, 7);
        let colours = self.part_palette.colours();
        for (part, colour) in structure.parts.iter_mut().zip(colours) {
            part.color = colour;
        }
        self.structure = Rc::new(structure);
        self.layers = Rc::new(model::demo_layers(&self.structure, duration, 7));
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
        match key {
            "space" => {
                self.playing = !self.playing;
                self.ensure_animating(cx);
            }
            "f" => self.fit_piece(width, height),
            "z" => self.zoom_to_selection(width),
            "1" => self.breaker = Breaker::TimeGrid,
            "2" => self.breaker = Breaker::Parts,
            "t" => self.theme = self.theme.next(),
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
            "i" => {
                self.session.isolate = self.session.selection.or(self.session.loop_range);
                self.rebuild_lines(width);
            }
            "equals" | "plus" => {
                self.zoom *= 1.2;
                self.rebuild_lines(width);
            }
            "minus" => {
                self.zoom /= 1.2;
                self.rebuild_lines(width);
            }
            "left" => self.session.playhead = (self.session.playhead - 1.0).max(0.0),
            "right" => {
                self.session.playhead =
                    (self.session.playhead + 1.0).min(self.structure.duration())
            }
            _ => {}
        }
        cx.notify();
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

impl Render for Spike {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        RENDERS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        if self.empty {
            return div().size_full().into_any_element();
        }
        let entity = cx.entity();

        let main_entity = entity.clone();
        let main_canvas = canvas(
            move |bounds, _window, cx| {
                let width = f32::from(bounds.size.width);
                let height = f32::from(bounds.size.height);
                main_entity.update(cx, |this, _| {
                    this.canvas_bounds = Some(bounds);
                    if !this.fitted {
                        this.fitted = true;
                        this.fit_piece(width, height);
                    }
                    this.rebuild_lines(width);
                    this.scroll.clamp(this.max_scroll());
                    let state = this.snapshot();
                    canvas::build(&state, bounds.origin, width, height)
                })
            },
            |_bounds, scene, window, cx| {
                note_frame();
                canvas::paint(&scene, window, cx)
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
            .flex_col()
            .size_full()
            .bg(cx.theme().colors.background)
            .text_color(cx.theme().colors.foreground)
            .track_focus(&self.focus)
            .on_key_down(cx.listener(Self::on_key))
            .on_scroll(cx.listener(Self::on_wheel))
            .child(self.header(cx))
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
            .child(self.footer(cx))
            .into_any_element()
    }
}

impl Spike {
    fn header(&self, cx: &mut Context<Self>) -> impl IntoElement {
        // The chrome follows the kit's theme, not the canvas palette: the document has its own
        // colours (Blocks is deliberately a black or white surface) and the shell is the app's.
        let theme = cx.theme();
        let muted = theme.colors.muted_foreground;
        div()
            .flex()
            .flex_row()
            .items_center()
            .gap_3()
            .px_3()
            .py_2()
            .flex_none()
            .bg(theme.colors.background)
            .border_b_1()
            .border_color(theme.colors.border)
            .text_color(theme.colors.foreground)
            .text_size(px(12.0))
            .child(
                Button::new("breaker")
                    .small()
                    .label(format!("Line break: {}", self.breaker.label()))
                    .on_click(cx.listener(|this, _, _window, cx| {
                        this.breaker = match this.breaker {
                            Breaker::Parts => Breaker::TimeGrid,
                            Breaker::TimeGrid => Breaker::Parts,
                        };
                        if let Some(bounds) = this.canvas_bounds {
                            this.rebuild_lines(f32::from(bounds.size.width));
                        }
                        cx.notify();
                    })),
            )
            .child(
                Button::new("fit")
                    .small()
                    .label("Fit piece")
                    .on_click(cx.listener(|this, _, _window, cx| {
                        if let Some(bounds) = this.canvas_bounds {
                            this.fit_piece(
                                f32::from(bounds.size.width),
                                f32::from(bounds.size.height),
                            );
                        }
                        cx.notify();
                    })),
            )
            .child(
                Switch::new("play")
                    .small()
                    .checked(self.playing)
                    .label("Playhead")
                    .on_change(cx.listener(|this, checked, _window, cx| {
                        this.playing = *checked;
                        this.ensure_animating(cx);
                        cx.notify();
                    })),
            )
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap_2()
                    .w(px(220.0))
                    .child(
                        div().text_color(muted).child("Line height"),
                    )
                    .child(Slider::new(&self.line_height_slider)),
            )
            .child(div().text_color(muted).child(format!(
                "zoom {:.0} px/s · {} lines · {} marks",
                self.zoom,
                self.lines.len(),
                self.layers.iter().map(|layer| layer.marks.len()).sum::<usize>()
            )))
            .child(div().text_color(muted).child(format!(
                "{} · scroll {} · {} · playhead {}",
                self.part_palette.label(),
                self.scroll.model.label(),
                self.theme.label(),
                layout::timecode(self.session.playhead)
            )))
    }

    fn footer(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let muted = cx.theme().colors.muted_foreground;
        div()
            .flex()
            .flex_row()
            .gap_3()
            .px_3()
            .py_1()
            .flex_none()
            .text_size(px(10.5))
            .text_color(muted)
            .child(layout::timecode(self.structure.duration()))
            .child(format!(
                "{} lines at {:.0} px · {} marks on {} layers",
                self.lines.len(),
                self.line_height,
                self.layers
                    .iter()
                    .map(|layer| layer.marks.len())
                    .sum::<usize>(),
                self.layers.len()
            ))
    }
}
