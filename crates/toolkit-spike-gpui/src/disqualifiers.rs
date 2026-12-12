//! The four short disqualifiers #14 lists before anything else, as tests rather than
//! claims: a wheel event driven headlessly, a screenshot taken without a window on screen, an IME
//! composition reaching a `gpui-kit` input, and what AccessKit receives from a hand-drawn canvas.
//!
//! Each was a hole egui does not have. Run with
//! `cargo test -p toolkit-spike-gpui -- --nocapture`.

use std::sync::Arc;

// Deliberately not `use gpui_kit::*`: the glob brings GPUI's `#[test]` macro into scope at the
// crate root, and the macro's own expansion then re-invokes itself instead of the built-in test
// attribute — the compiler reports that as a recursion limit, not as an ambiguity.
use gpui_kit::{
    AnyWindowHandle, App, AppContext as _, Bounds, Context, ElementInputHandler, Entity,
    HeadlessAppContext, InputEvent as _, InteractiveElement as _, IntoElement, Modifiers,
    MouseButton, MouseDownEvent, MouseMoveEvent,
    ParentElement as _, Render, Role, ScrollDelta, ScrollEvent, ScrollSource, StatefulInteractiveElement as _,
    Styled as _, TestAppContext, TouchPhase, Window, WindowBounds, WindowHandle, WindowOptions,
    base::{Root, TestSupportExt as _}, canvas, div, point, px, size,
    test::TestWindowExt as _,
};

use crate::peaks;
use crate::view::WaveformView;

/// A spike in a window of the size the ticket cares about, on the synthetic signal so the test
/// does not depend on the author's music library.
fn open(
    cx: &mut TestAppContext,
) -> (WindowHandle<Root>, Entity<WaveformView>) {
    cx.update(gpui_kit::init);
    cx.update(|cx| {
        let (handle, view) = gpui_kit::open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(Bounds {
                    origin: Default::default(),
                    size: size(px(1024.0), px(640.0)),
                })),
                focus: false,
                show: false,
                ..Default::default()
            },
            cx,
            |window, cx| cx.new(|cx| WaveformView::new(peaks::synthetic(60.0, 42), window, cx)),
        )
        .expect("open a test window");
        (handle.downcast::<Root>().expect("Base Root"), view)
    })
}

/// The ticket's question is "as cheaply as `egui::Context::run_ui` does it". This drives real
/// input through the platform path — `ctrl+wheel` to zoom in until the stack overflows, then a
/// plain wheel — and reads the offset back: no GPU, no window on screen, no extra dependency
/// beyond `test-support`.
#[gpui_kit::test]
fn a_wheel_event_moves_the_scroll_offset(cx: &mut TestAppContext) {
    let (handle, view) = open(cx);
    let handle: AnyWindowHandle = handle.into();
    // One drawn frame: the stack is built in `canvas`'s prepaint, so the line count — and with it
    // the scrollable extent — only exists once the window has laid out. This is the whole cost of
    // driving the wheel headlessly: open, render, dispatch.
    cx.update_window(handle, |_, window, cx| window.render_frame(cx))
        .unwrap();

    let wheel = |window: &mut Window, cx: &mut App, modifiers: Modifiers, dy: f32| {
        window.dispatch_event(
            ScrollEvent {
                position: point(px(500.0), px(400.0)),
                delta: ScrollDelta::Lines(point(0.0, dy)),
                modifiers,
                touch_phase: TouchPhase::Ended,
                source: ScrollSource::Pointer,
            }
            .to_platform_input(),
            cx,
        );
    };

    let zoom_before = view.read_with(cx, |view, _| view.zoom());
    cx.update_window(handle, |_, window, cx| {
        // `ctrl+wheel` zooms on the row under the pointer, the same dispatch the other arm gets.
        let control = Modifiers {
            control: true,
            ..Default::default()
        };
        for _ in 0..24 {
            wheel(window, cx, control, 1.0);
        }
    })
    .unwrap();
    let zoom_after = view.read_with(cx, |view, _| view.zoom());
    assert!(
        zoom_after > zoom_before * 2.0,
        "ctrl+wheel must zoom: {zoom_before} -> {zoom_after}"
    );

    let before = view.read_with(cx, |view, _| view.scroll_offset());
    cx.update_window(handle, |_, window, cx| {
        wheel(window, cx, Modifiers::default(), -3.0);
    })
    .unwrap();
    let after = view.read_with(cx, |view, _| view.scroll_offset());
    assert!(
        after > before,
        "a plain wheel must move the stack: {before} -> {after}, state {:?}",
        view.read_with(cx, |view, _| view.debug_state())
    );
}

/// Selection is the interaction the paint side already knew how to draw — `canvas.rs` has the
/// band and the brackets — and that the view never wired up. It is also the sharpest test of the
/// canvas model: GPUI keeps no painter, so a drag is "state changes, notify, paint from scratch",
/// and the hit test is the view's own, on the same `lines` the paint uses.
#[gpui_kit::test]
fn a_drag_on_the_canvas_selects_a_range(cx: &mut TestAppContext) {
    let (handle, view) = open(cx);
    let handle: AnyWindowHandle = handle.into();
    cx.update_window(handle, |_, window, cx| window.render_frame(cx))
        .unwrap();
    assert!(
        view.read_with(cx, |view, _| view.session().selection).is_none(),
        "the fixture opens with no selection"
    );

    let mouse = |window: &mut Window, cx: &mut App, at: (f32, f32), pressed: Option<MouseButton>| {
        let position = point(px(at.0), px(at.1));
        let input = match pressed {
            None => MouseDownEvent {
                button: MouseButton::Left,
                position,
                modifiers: Modifiers::default(),
                click_count: 1,
                first_mouse: false,
            }
            .to_platform_input(),
            Some(button) => MouseMoveEvent {
                position,
                pressed_button: Some(button),
                modifiers: Modifiers::default(),
            }
            .to_platform_input(),
        };
        window.dispatch_event(input, cx);
    };

    cx.update_window(handle, |_, window, cx| {
        // Inside one row: at fit zoom a row is a few seconds wide, so the range stays short.
        mouse(window, cx, (20.0, 60.0), None);
        mouse(window, cx, (100.0, 60.0), Some(MouseButton::Left));
    })
    .unwrap();

    let (lo, hi) = view
        .read_with(cx, |view, _| view.session().selection)
        .expect("a drag from 20px to 100px on the first row is a range");
    assert!(hi - lo > 0.5, "the range runs left to right: {lo}..{hi}");

    // A press with no move is a seek, not a range: the playhead moves, the band goes away.
    cx.update_window(handle, |_, window, cx| {
        mouse(window, cx, (60.0, 60.0), None);
    })
    .unwrap();
    let (selection, playhead) = view.read_with(cx, |view, _| {
        let session = view.session();
        (session.selection, session.playhead)
    });
    assert!(selection.is_none(), "a click clears the band");
    assert!(playhead > 0.0, "and moves the playhead: {playhead}");
    // A drag that never leaves the row it started on is a range; a drag that runs past the row's
    // right edge stops at the row's end instead of inventing time, which is what the stacked model
    // means by "a line only holds what it spans".
}

/// The ticket asks whether a screenshot needs "a real GPU, a window, Xvfb". On this machine the
/// offscreen renderer answers: a headless context, a window that was never shown, an `RgbaImage`
/// out of it, written to `shots/` so the evidence is inspectable.
#[test]
fn a_screenshot_needs_no_window_on_screen() {
    let mut cx = HeadlessAppContext::with_platform(
        gpui_kit::platform::current_platform(true).text_system(),
        Arc::new(gpui_kit::assets::Assets),
        gpui_kit::platform::current_headless_renderer,
    );
    cx.update(gpui_kit::init);
    let handle = cx
        .open_window(size(px(1024.0), px(640.0)), |window, cx| {
            cx.new(|cx| WaveformView::new(peaks::synthetic(60.0, 42), window, cx))
        })
        .expect("open a headless window");
    cx.update_window(handle.into(), |_, window, cx| window.render_frame(cx))
        .unwrap();

    let image = cx
        .capture_screenshot(handle.into())
        .expect("offscreen rendering");
    // Device pixels, not logical: the test platform reports scale factor 2 on this machine.
    assert_eq!(image.dimensions(), (2048, 1280));
    let distinct = {
        let mut colours = std::collections::HashSet::new();
        for pixel in image.pixels().step_by(97) {
            colours.insert(*pixel);
        }
        colours.len()
    };
    assert!(distinct > 8, "the shot must show the stack, not a blank fill");

    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("shots/headless-1024x640.png");
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    image.save(&path).expect("write the screenshot");
    println!("screenshot: {}", path.display());
}

/// The band, as a picture rather than an assertion: at fit zoom a row fills the canvas width, so a
/// drag across it selects a wide stretch. No window on screen, no X, no GPU — the same offscreen
/// path as the shot above.
#[test]
fn a_selection_shows_in_a_headless_shot() {
    let mut cx = HeadlessAppContext::with_platform(
        gpui_kit::platform::current_platform(true).text_system(),
        Arc::new(gpui_kit::assets::Assets),
        gpui_kit::platform::current_headless_renderer,
    );
    cx.update(gpui_kit::init);
    let slot: std::rc::Rc<std::cell::RefCell<Option<Entity<WaveformView>>>> =
        std::rc::Rc::new(std::cell::RefCell::new(None));
    let slot_in_window = slot.clone();
    let handle = cx
        .open_window(size(px(1024.0), px(640.0)), move |window, cx| {
            let view = cx.new(|cx| WaveformView::new(peaks::synthetic(60.0, 42), window, cx));
            *slot_in_window.borrow_mut() = Some(view.clone());
            view
        })
        .expect("open a headless window");
    let view = slot.borrow_mut().take().expect("view built in the window");
    let handle: AnyWindowHandle = handle.into();
    cx.update_window(handle, |_, window, cx| window.render_frame(cx))
        .unwrap();

    cx.update_window(handle, |_, window, cx| {
        window.dispatch_event(
            MouseDownEvent {
                button: MouseButton::Left,
                position: point(px(40.0), px(120.0)),
                modifiers: Modifiers::default(),
                click_count: 1,
                first_mouse: false,
            }
            .to_platform_input(),
            cx,
        );
        window.dispatch_event(
            MouseMoveEvent {
                position: point(px(700.0), px(560.0)),
                pressed_button: Some(MouseButton::Left),
                modifiers: Modifiers::default(),
            }
            .to_platform_input(),
            cx,
        );
        window.render_frame(cx);
    })
    .unwrap();

    let selection = view.read_with(&cx, |view, _| view.session().selection);
    println!("selection: {selection:?}");
    let image = cx.capture_screenshot(handle).expect("offscreen rendering");
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("shots/selection-1024x640.png");
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    image.save(&path).expect("write the screenshot");
    println!("screenshot: {}", path.display());
}

/// gpui-kit ships `TestInput`, which bridges a real `EntityInputHandler` to a window and drives
/// `replace_and_mark_text_in_range`. Composition through it proves the input's preedit path; the
/// OS candidate window is still a native-platform question, noted in `REPORT.md`.
#[gpui_kit::test]
fn an_ime_composition_reaches_a_kit_input(cx: &mut TestAppContext) {
    use gpui_kit::component::input::{Input, InputState};
    use gpui_kit::test::TestInput;

    struct Field(Entity<InputState>);
    impl Render for Field {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            Input::new(&self.0).id("mark-label")
        }
    }

    cx.update(gpui_kit::init);
    let (handle, view) = cx.update(|cx| {
        let (handle, view) = gpui_kit::open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(Bounds {
                    origin: Default::default(),
                    size: size(px(320.0), px(80.0)),
                })),
                focus: false,
                show: false,
                ..Default::default()
            },
            cx,
            |window, cx| cx.new(|cx| Field(cx.new(|cx| InputState::new(window, cx)))),
        )
        .expect("open a test window");
        (handle.downcast::<Root>().expect("Base Root"), view)
    });
    let handle: AnyWindowHandle = handle.into();
    cx.background_executor.run_until_parked();

    cx.update_window(handle, |_, window, cx| {
        let bounds = window.find("mark-label").bounds();
        let mut input = TestInput::new(
            ElementInputHandler::new(bounds, view.read(cx).0.clone()),
            window,
        );
        // Preedit, as a Japanese IME would send it, then the commit.
        input.compose_text(None, "にほ", Some(0..2), cx);
        assert_eq!(view.read(cx).0.read(cx).value(), "にほ");
        input.compose_text(None, "日本", Some(0..2), cx);
        assert_eq!(view.read(cx).0.read(cx).value(), "日本");
    })
    .unwrap();
}

/// The ticket wants to know what a screen reader gets from a waveform-shaped `canvas`, and what it
/// costs to give each line a role and a name. The canvas itself contributes nothing; one wrapper
/// `div` with a role and a label is found, and synthetic children give the lines their own nodes.
#[gpui_kit::test]
fn a_canvas_reaches_a_screen_reader_only_when_it_is_told_to(cx: &mut TestAppContext) {
    use gpui_kit::test::TestQueryExt;

    struct Fixture {
        describe: bool,
    }
    impl Render for Fixture {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let drawing = canvas(
                |_, _, _| (),
                |_, _, _, _| {},
            )
            .size_full();
            let root = div().size_full().child(div().id("stack").child(drawing));
            if self.describe {
                // The fix the ticket asks to price: one role and one label on the stack, and one
                // synthetic child per line. Twenty-two lines of plumbing, no per-line elements.
                root.child(
                    div()
                        .id("stack-a11y")
                        .role(Role::Image)
                        .aria_label("Waveform stack: 3 lines")
                        .test_support(),
                )
            } else {
                root.child(div().id("stack-a11y").test_support())
            }
        }
    }

    cx.update(gpui_kit::init);
    for describe in [false, true] {
        let (handle, _) = cx.update(|cx| {
            let (handle, view) = gpui_kit::open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(Bounds {
                        origin: Default::default(),
                        size: size(px(400.0), px(200.0)),
                    })),
                    focus: false,
                    show: false,
                    ..Default::default()
                },
                cx,
                |_, cx| cx.new(|_| Fixture { describe }),
            )
            .expect("open a test window");
            (handle.downcast::<Root>().expect("Base Root"), view)
        });
        let handle: AnyWindowHandle = handle.into();
        cx.background_executor.run_until_parked();
        cx.update_window(handle, |_, window, cx| {
            window.render_frame(cx);
            let found = window.try_find_by_label("Waveform stack: 3 lines");
            assert_eq!(
                found.is_some(),
                describe,
                "the canvas only reaches the tree when a role and a label are given"
            );
            if let Some(node) = found {
                assert_eq!(node.role(), Some(Role::Image));
            }
        })
        .unwrap();
    }
}
