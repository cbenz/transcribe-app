//! #11's gestures through real input, not through the pure functions alone: a press with `alt`,
//! a press without it under another value of the switch, the delete key, undo, and a drag that
//! moves a mark. `marks.rs` proves the geometry and the undo moments headlessly; this file proves
//! the wiring between the pointer and that geometry, which is the part a screenshot cannot show.

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

use gpui_kit::{
    AnyWindowHandle, App, AppContext as _, Bounds, Entity, HeadlessAppContext, InputEvent as _,
    KeyDownEvent, Keystroke, Modifiers, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent,
    Pixels, Point, TestAppContext, Window, WindowBounds, WindowOptions,
    base::Root,
    base::dock::DockArea,
    component::dock::{DockPlacement, DockSkin},
    point, px, size,
    test::TestWindowExt as _,
};

use crate::marks::Target;
use crate::peaks;
use crate::view::{SwitchRow, Undo, WaveformView};
use crate::workspace::{DocPanel, DocView, WavePanel, register_panels};

/// The two handles a dock has to hand back out of the window builder, because `open_window`
/// returns only the root view.
type DockSlot = Rc<RefCell<Option<(Entity<DockArea>, Entity<WaveformView>)>>>;

fn open(cx: &mut TestAppContext) -> (AnyWindowHandle, Entity<WaveformView>) {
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
            |_, cx| cx.new(|cx| WaveformView::new(peaks::synthetic(60.0, 42), cx)),
        )
        .expect("open a test window");
        (handle.downcast::<Root>().expect("Base Root").into(), view)
    })
}

/// The four events a press can send, on one window.
struct Pointer;

impl Pointer {
    fn down(window: &mut Window, cx: &mut App, at: Point<Pixels>, modifiers: Modifiers) {
        window.dispatch_event(
            MouseDownEvent {
                button: MouseButton::Left,
                position: at,
                modifiers,
                click_count: 1,
                first_mouse: false,
            }
            .to_platform_input(),
            cx,
        );
    }

    fn up(window: &mut Window, cx: &mut App, at: Point<Pixels>) {
        window.dispatch_event(
            MouseUpEvent {
                button: MouseButton::Left,
                position: at,
                modifiers: Modifiers::default(),
                click_count: 1,
            }
            .to_platform_input(),
            cx,
        );
    }

    fn drag(window: &mut Window, cx: &mut App, at: Point<Pixels>) {
        window.dispatch_event(
            MouseMoveEvent {
                position: at,
                pressed_button: Some(MouseButton::Left),
                modifiers: Modifiers::default(),
            }
            .to_platform_input(),
            cx,
        );
    }

    fn key(window: &mut Window, cx: &mut App, key: &'static str) {
        window.dispatch_event(
            KeyDownEvent {
                keystroke: Keystroke::parse(key).expect("a keystroke"),
                is_held: false,
                prefer_character_input: false,
            }
            .to_platform_input(),
            cx,
        );
    }
}

fn alt() -> Modifiers {
    Modifiers {
        alt: true,
        ..Default::default()
    }
}

/// A press on the empty waveform, on the first row, clear of any seeded mark.
fn empty_spot() -> Point<Pixels> {
    // The demo marks sit on the part starts and every 50–120 s after them, so a point inside the
    // first row and clear of x = 0 is empty canvas as far as the hit test is concerned; each test
    // asserts a placement happened instead of a selection, which is what fails if this moves.
    point(px(700.0), px(40.0))
}

#[gpui_kit::test]
fn alt_click_places_a_mark_at_the_pointer(cx: &mut TestAppContext) {
    let (handle, view) = open(cx);
    cx.update_window(handle, |_, window, cx| window.render_frame(cx))
        .unwrap();
    let before = view.read_with(cx, |view, _| view.mark_count());
    let armed = view
        .read_with(cx, |view, _| view.armed_layer())
        .expect("a layer");
    let at = empty_spot();

    cx.update_window(handle, |_, window, cx| {
        Pointer::down(window, cx, at, alt());
        Pointer::up(window, cx, at);
    })
    .unwrap();

    assert_eq!(
        view.read_with(cx, |view, _| view.mark_count()),
        before + 1,
        "alt+click places a mark under the pointer"
    );
    let selected = view
        .read_with(cx, |view, _| view.selected())
        .expect("the placed mark is selected");
    assert_eq!(selected.layer, armed);
}

#[gpui_kit::test]
fn the_place_switch_decides_which_click_places(cx: &mut TestAppContext) {
    let (handle, view) = open(cx);
    cx.update_window(handle, |_, window, cx| window.render_frame(cx))
        .unwrap();
    // Both -> alt+click -> armed click.
    view.update(cx, |view, _| {
        view.cycle_switch(SwitchRow::Place);
        view.cycle_switch(SwitchRow::Place);
    });
    assert_eq!(
        view.read_with(cx, |view, _| view.switch_value(SwitchRow::Place)),
        "armed click"
    );

    let before = view.read_with(cx, |view, _| view.mark_count());
    let at = empty_spot();
    cx.update_window(handle, |_, window, cx| {
        Pointer::down(window, cx, at, alt());
        Pointer::up(window, cx, at);
    })
    .unwrap();
    assert_eq!(
        view.read_with(cx, |view, _| view.mark_count()),
        before,
        "under `armed click` the alt press places nothing"
    );

    cx.update_window(handle, |_, window, cx| {
        Pointer::down(window, cx, at, Modifiers::default());
        Pointer::up(window, cx, at);
    })
    .unwrap();
    assert_eq!(
        view.read_with(cx, |view, _| view.mark_count()),
        before + 1,
        "a plain click on the empty waveform places in the armed layer"
    );
}

/// Zoom in until a row holds a few seconds on screen, so a drag of a hundred pixels is a real
/// move rather than a clamp at the row's end.
fn zoom_in(cx: &mut TestAppContext, handle: AnyWindowHandle, view: &Entity<WaveformView>) {
    let focus = view.read_with(cx, |view, _| view.focus_handle());
    cx.update_window(handle, |_, window, cx| {
        window.focus(&focus, cx);
        for _ in 0..30 {
            window.dispatch_action(Box::new(crate::view::ZoomIn), cx);
        }
        window.render_frame(cx);
    })
    .unwrap();
}

#[gpui_kit::test]
fn a_drag_moves_a_mark_and_undo_puts_it_back(cx: &mut TestAppContext) {
    let (handle, view) = open(cx);
    zoom_in(cx, handle, &view);
    let at = empty_spot();
    cx.update_window(handle, |_, window, cx| {
        Pointer::down(window, cx, at, alt());
        Pointer::up(window, cx, at);
    })
    .unwrap();

    let target: Target = view
        .read_with(cx, |view, _| view.selected())
        .expect("the placed mark is selected");
    let placed_at = view
        .read_with(cx, |view, _| view.document().time_of(target))
        .expect("a time");
    let x = f32::from(at.x) + 40.0;
    let moved_to = point(px(x), at.y);
    let _ = &view;

    // Grab the mark where it is and drag it: the press has to land on the bead, which it does
    // because the mark is exactly where it was just placed.
    cx.update_window(handle, |_, window, cx| {
        Pointer::down(window, cx, at, Modifiers::default());
        Pointer::drag(window, cx, moved_to);
        Pointer::up(window, cx, moved_to);
    })
    .unwrap();

    let after = view
        .read_with(cx, |view, _| view.document().time_of(target))
        .expect("the mark survived the drag");
    assert!(
        after > placed_at,
        "the drag moved the mark right: {placed_at} -> {after}"
    );

    let undo = Undo;
    cx.update_window(handle, |_, window, cx| {
        window.dispatch_action(Box::new(undo), cx);
    })
    .unwrap();
    assert_eq!(
        view.read_with(cx, |view, _| view.document().time_of(target)),
        Some(placed_at),
        "undo restores the pre-drag time"
    );
}

#[gpui_kit::test]
fn the_delete_key_removes_the_selected_mark_and_undo_restores_it(cx: &mut TestAppContext) {
    let (handle, view) = open(cx);
    cx.update_window(handle, |_, window, cx| window.render_frame(cx))
        .unwrap();
    let before = view.read_with(cx, |view, _| view.mark_count());
    let at = empty_spot();
    cx.update_window(handle, |_, window, cx| {
        Pointer::down(window, cx, at, alt());
        Pointer::up(window, cx, at);
    })
    .unwrap();

    cx.update_window(handle, |_, window, cx| {
        Pointer::key(window, cx, "delete");
    })
    .unwrap();
    assert_eq!(
        view.read_with(cx, |view, _| view.mark_count()),
        before,
        "the delete key removes the mark the placement selected"
    );

    cx.update_window(handle, |_, window, cx| {
        window.dispatch_action(Box::new(Undo), cx);
    })
    .unwrap();
    assert_eq!(
        view.read_with(cx, |view, _| view.mark_count()),
        before + 1,
        "undo brings the mark back"
    );
}

/// The layer cycle under the third value of its switch, and the finding that shaped it: plain
/// `tab` never reaches a canvas listener on gpui-kit 0.11, because the Root binds it to its focus
/// traversal. A binding can claim the cycle — `secondary-tab` — and a listener cannot.
#[gpui_kit::test]
fn the_cycle_key_moves_the_armed_layer_but_tab_never_arrives(cx: &mut TestAppContext) {
    let (handle, view) = open(cx);
    let focus = view.read_with(cx, |view, _| view.focus_handle());
    cx.update_window(handle, |_, window, cx| {
        window.focus(&focus, cx);
        window.render_frame(cx);
    })
    .unwrap();

    // click name -> key cycles.
    view.update(cx, |view, _| view.cycle_switch(SwitchRow::Layer));
    assert_eq!(
        view.read_with(cx, |view, _| view.switch_value(SwitchRow::Layer)),
        "key cycles"
    );
    let first = view
        .read_with(cx, |view, _| view.armed_layer())
        .expect("a layer");

    // Plain `tab` is the Root's: the armed layer does not move.
    cx.update_window(handle, |_, window, cx| Pointer::key(window, cx, "tab"))
        .unwrap();
    assert_eq!(
        view.read_with(cx, |view, _| view.armed_layer()),
        Some(first),
        "plain tab is focus traversal, not this prototype's"
    );

    // The same intent on a key the Root has not claimed, through the keymap's action.
    cx.update_window(handle, |_, window, cx| {
        window.dispatch_action(Box::new(crate::view::CycleLayer), cx);
    })
    .unwrap();
    let second = view
        .read_with(cx, |view, _| view.armed_layer())
        .expect("a layer");
    assert_ne!(first, second, "the cycle action moves the armed layer");

    cx.update_window(handle, |_, window, cx| {
        window.dispatch_action(Box::new(crate::view::CycleLayerBack), cx);
    })
    .unwrap();
    assert_eq!(
        view.read_with(cx, |view, _| view.armed_layer()),
        Some(first),
        "and back again"
    );
}

/// The panel's `+` and the label field, without a window: the panel is the editor the ticket
/// asked for, and its two edits go through the same document the canvas draws.
#[gpui_kit::test]
fn the_panel_places_at_the_playhead_and_renames(cx: &mut TestAppContext) {
    let (handle, view) = open(cx);
    cx.update_window(handle, |_, window, cx| window.render_frame(cx))
        .unwrap();

    let before = view.read_with(cx, |view, _| view.mark_count());
    let focus = view.read_with(cx, |view, _| view.focus_handle());
    cx.update_window(handle, |_, window, cx| {
        window.focus(&focus, cx);
    })
    .unwrap();
    view.update(cx, |view, cx| {
        view.place_at_playhead(0);
        cx.notify();
    });
    assert_eq!(view.read_with(cx, |view, _| view.mark_count()), before + 1);

    let target: Target = view
        .read_with(cx, |view, _| view.selected())
        .expect("selected");
    view.update(cx, |view, _| {
        view.begin_label_edit();
        view.set_label("turnaround".to_owned());
    });
    assert_eq!(
        view.read_with(cx, |view, _| view.selected_label()),
        "turnaround",
        "the field writes the mark's label"
    );
    assert_eq!(
        view.read_with(cx, |view, _| view
            .document()
            .label_of(target)
            .map(str::to_owned)),
        Some("turnaround".to_owned())
    );

    let undo = Undo;
    cx.update_window(handle, |_, window, cx| {
        window.dispatch_action(Box::new(undo), cx);
    })
    .unwrap();
    assert_eq!(
        view.read_with(cx, |view, _| view
            .document()
            .label_of(target)
            .map(str::to_owned)),
        Some(String::new()),
        "one undo step per stretch of typing, not per character"
    );
}

/// The marks panel as a picture, offscreen: the switchboard, the label field and the layer list,
/// next to the canvas. The canvas, the dock and the panel all paint, so this is the shot to look at
/// when judging whether the panel reads as an editor.
#[test]
fn the_marks_panel_as_a_picture() {
    let mut cx = HeadlessAppContext::with_platform(
        gpui_kit::platform::current_platform(true).text_system(),
        Arc::new(gpui_kit::assets::Assets),
        gpui_kit::platform::current_headless_renderer,
    );
    cx.update(gpui_kit::init);
    let slot: DockSlot = Rc::new(RefCell::new(None));
    let slot_in_window = slot.clone();
    let handle = cx
        .open_window(size(px(1024.0), px(640.0)), move |window, cx| {
            let spike = cx.new(|cx| WaveformView::new(peaks::synthetic(60.0, 42), cx));
            register_panels(&spike, cx);
            let (dock, _skin) = DockSkin::dock_area("marks-shot", Some(1), window, cx);
            let for_dock = spike.clone();
            dock.update(cx, |dock, cx| {
                let wave = cx.new(|cx| WavePanel::new(for_dock.clone(), cx));
                dock.add_panel(wave, DockPlacement::Center, None, window, cx);
                let marks =
                    cx.new(|cx| DocPanel::new(DocView::Marks, for_dock.clone(), window, cx));
                dock.add_panel(marks, DockPlacement::Right, Some(px(320.0)), window, cx);
            });
            *slot_in_window.borrow_mut() = Some((dock.clone(), spike.clone()));
            dock
        })
        .expect("open a headless window");
    let (_, _view) = slot.borrow_mut().take().expect("built in the window");
    let handle: AnyWindowHandle = handle.into();
    cx.update_window(handle, |_, window, cx| window.render_frame(cx))
        .unwrap();

    // Pick a mark, so the ring on the canvas and the selected row in the panel both show.
    cx.update_window(handle, |_, window, cx| {
        Pointer::down(window, cx, point(px(60.0), px(40.0)), alt());
        Pointer::up(window, cx, point(px(60.0), px(40.0)));
        window.render_frame(cx);
    })
    .unwrap();

    let image = cx.capture_screenshot(handle).expect("offscreen rendering");
    let path =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("shots/marks-panel-1024x640.png");
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    image.save(&path).expect("write the screenshot");
    println!("screenshot: {}", path.display());
}
