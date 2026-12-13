//! The window: a header that states what is on screen, and the canvas under it.
//!
//! No commands, no keymap, no palette. The prototype's job is to be flipped through, so every knob
//! is one key and the header says which state a screenshot is in.

use std::rc::Rc;

use gpui_kit::*;

use crate::canvas::{self, BarNumbers, GridMode, Look, Variant, ViewState};
use crate::features::Features;
use crate::grid::Grid;

pub struct App {
    features: Rc<Features>,
    grid: Grid,
    parts: Rc<Vec<canvas::Part>>,
    zoom: f32,
    line_height: f32,
    scroll: f32,
    variant: Variant,
    grid_mode: GridMode,
    bar_numbers: BarNumbers,
    look: Look,
    pointer: Option<(f32, f32)>,
    focus: FocusHandle,
    bounds: Option<Bounds<Pixels>>,
}

pub struct Options {
    pub variant: Variant,
    pub grid_mode: GridMode,
    pub bar_numbers: BarNumbers,
    pub look: Look,
    pub zoom: f32,
    pub line_height: f32,
    pub scroll: f32,
    /// A pointer to draw the hover state with, for a screenshot: no mouse is driven in a shot.
    pub pointer: Option<(f32, f32)>,
}

impl App {
    pub fn new(
        features: Rc<Features>,
        grid: Grid,
        options: Options,
        cx: &mut Context<Self>,
    ) -> Self {
        let parts = Rc::new(canvas::parts(features.duration));
        Self {
            features,
            grid,
            parts,
            zoom: options.zoom,
            line_height: options.line_height,
            scroll: options.scroll,
            variant: options.variant,
            grid_mode: options.grid_mode,
            bar_numbers: options.bar_numbers,
            look: options.look,
            pointer: options.pointer,
            focus: cx.focus_handle(),
            bounds: None,
        }
    }

    fn state(&self) -> ViewState {
        ViewState {
            features: self.features.clone(),
            grid: self.grid,
            parts: self.parts.clone(),
            zoom: self.zoom,
            line_height: self.line_height,
            scroll: self.scroll,
            variant: self.variant,
            grid_mode: self.grid_mode,
            bar_numbers: self.bar_numbers,
            look: self.look,
            pointer: self.pointer,
        }
    }

    fn viewport(&self) -> (f32, f32) {
        let bounds = self.bounds;
        (
            bounds.map(|b| f32::from(b.size.width)).unwrap_or(1400.0),
            bounds.map(|b| f32::from(b.size.height)).unwrap_or(780.0),
        )
    }

    fn fit(&mut self) {
        let (width, height) = self.viewport();
        let rows = (height / self.line_height).floor().max(1.0);
        let span = self.features.duration / rows as f64;
        self.zoom = (width as f64 / span) as f32;
        self.scroll = 0.0;
    }

    fn on_key(&mut self, event: &KeyDownEvent, _window: &mut Window, cx: &mut Context<Self>) {
        match event.keystroke.key.as_str() {
            "1" => self.variant = Variant::Envelope,
            "2" => self.variant = Variant::EnvelopeBody,
            "3" => self.variant = Variant::EnvelopeOnsets,
            "4" => self.variant = Variant::Follower,
            "5" => self.variant = Variant::Bands,
            "g" => self.grid_mode = self.grid_mode.next(),
            "n" => self.bar_numbers = self.bar_numbers.next(),
            "l" => self.look = self.look.next(),
            "f" => self.fit(),
            "]" | "bracketright" | "=" | "plus" => self.zoom = (self.zoom * 1.3).min(40_000.0),
            "[" | "bracketleft" | "-" | "minus" => self.zoom = (self.zoom / 1.3).max(2.0),
            "j" | "down" => self.scroll += self.line_height,
            "k" | "up" => self.scroll = (self.scroll - self.line_height).max(0.0),
            _ => return,
        }
        cx.notify();
    }

    fn on_mouse_move(
        &mut self,
        event: &MouseMoveEvent,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        // Canvas pixels, not window ones: the hover bar is read against the line it is over.
        let Some(bounds) = self.bounds else {
            return;
        };
        let x = f32::from(event.position.x - bounds.origin.x);
        let y = f32::from(event.position.y - bounds.origin.y);
        let next = (x >= 0.0).then_some((x, y));
        if next != self.pointer {
            self.pointer = next;
            cx.notify();
        }
    }

    fn on_wheel(&mut self, event: &ScrollEvent, _window: &mut Window, cx: &mut Context<Self>) {
        let dy: f32 = match event.delta {
            ScrollDelta::Pixels(delta) => f32::from(delta.y),
            ScrollDelta::Lines(delta) => delta.y * 48.0,
        };
        self.scroll = (self.scroll - dy).max(0.0);
        cx.notify();
    }
}

impl Render for App {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.entity();
        let state = self.state();
        let header = canvas::describe(&state);
        let footer = format!(
            "1-2 rendering (envelope, plus body) · 3-5 rejected experiments · g grid: {} · n numbers: {} · l look: {} · [ ] zoom · j k scroll · f fit",
            self.grid_mode.label(),
            self.bar_numbers.label(),
            self.look.label(),
        );

        let canvas = canvas(
            move |bounds, _window, cx| {
                let width = f32::from(bounds.size.width);
                let height = f32::from(bounds.size.height);
                entity.update(cx, |this, _| {
                    this.bounds = Some(bounds);
                    let state = this.state();
                    canvas::build(&state, bounds.origin, width, height)
                })
            },
            |_bounds, scene, window, cx| canvas::paint(&scene, window, cx),
        )
        .size_full();

        div()
            .flex()
            .flex_col()
            .size_full()
            .bg(rgba(0x0104_09ff))
            .track_focus(&self.focus)
            .key_context("waveform-attacks")
            .on_key_down(cx.listener(Self::on_key))
            .on_scroll(cx.listener(Self::on_wheel))
            .on_mouse_move(cx.listener(Self::on_mouse_move))
            .child(
                div()
                    .flex_none()
                    .px(px(12.0))
                    .py(px(6.0))
                    .flex()
                    .flex_col()
                    .child(
                        div()
                            .text_size(px(12.5))
                            .text_color(rgba(0xe6ed_f3ff))
                            .child(header),
                    )
                    .child(
                        div()
                            .text_size(px(10.5))
                            .text_color(rgba(0x8b94_9eff))
                            .child(footer),
                    ),
            )
            .child(div().flex_1().relative().overflow_hidden().child(canvas))
    }
}
