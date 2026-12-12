//! #11's gestures through real input, not through the pure functions alone: `m` placing and
//! toggling at the playhead, a click outside a mark deselecting, a right press naming only the
//! mark under it, `suppr`, undo, `c` centring the playhead, and a drag that moves a mark.
//! `marks.rs` proves the geometry and the undo moments headlessly; this file proves the wiring
//! between the pointer and that geometry, which is the part a screenshot cannot show.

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
use crate::view::{
    CenterPlayhead, MarkToggle, SeekForward, Undo, WaveformView,
};
use crate::workspace::{DocPanel, DocTab, WavePanel, register_panels};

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
            |window, cx| cx.new(|cx| WaveformView::new(peaks::synthetic(60.0, 42), window, cx)),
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

    fn double_down(window: &mut Window, cx: &mut App, at: Point<Pixels>) {
        window.dispatch_event(
            MouseDownEvent {
                button: MouseButton::Left,
                position: at,
                modifiers: Modifiers::default(),
                click_count: 2,
                first_mouse: false,
            }
            .to_platform_input(),
            cx,
        );
    }

    fn right_down(window: &mut Window, cx: &mut App, at: Point<Pixels>) {
        window.dispatch_event(
            MouseDownEvent {
                button: MouseButton::Right,
                position: at,
                modifiers: Modifiers::default(),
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

/// A point on the first row with no mark within twice the hit tolerance. Found by asking the view,
/// not by hardcoding one: a pointer past a line's right edge clamps to the line's end, and part
/// starts carry seeded marks, so a fixed pixel was empty in one fixture and on a mark handle in the next.
/// The press that finds it also seeks there and deselects, which the tests below lean on.
fn empty_spot(
    cx: &mut TestAppContext,
    handle: AnyWindowHandle,
    view: &Entity<WaveformView>,
) -> Point<Pixels> {
    let zoom = view.read_with(cx, |view, _| view.zoom());
    let tolerance = crate::marks::HIT_PX as f64 / zoom.max(1.0) as f64;
    // A row is only as wide as its slice of time at this zoom, and a pointer past its right edge
    // clamps to the line's end, which is often a part start carrying a mark. So the probe walks
    // several rows as well as several columns.
    for row in 0..6 {
        for step in 0..8 {
            let at = point(px(30.0 + step as f32 * 37.0), px(30.0 + row as f32 * 100.0));
            cx.update_window(handle, |_, window, cx| {
                Pointer::down(window, cx, at, Modifiers::default());
                Pointer::up(window, cx, at);
            })
            .unwrap();
            let clear = view.read_with(cx, |view, _| {
                if view.selected().is_some() {
                    return false;
                }
                let time = view.session().playhead;
                let document = view.document();
                let mut nearest = f64::INFINITY;
                for layer in &document.layers {
                    for mark in &layer.marks {
                        nearest = nearest.min((mark.time - time).abs());
                    }
                }
                nearest > tolerance * 2.0
            });
            if clear {
                return at;
            }
        }
    }
    panic!("no empty spot on the first row");
}

/// Seek with a click, then place with `m`: the mark lands on the playhead, which is where the
/// click put it, so pressing the same point again lands on the mark handle.
fn place_at_playhead(cx: &mut TestAppContext, handle: AnyWindowHandle, at: Point<Pixels>) {
    cx.update_window(handle, |_, window, cx| {
        Pointer::down(window, cx, at, Modifiers::default());
        Pointer::up(window, cx, at);
        window.dispatch_action(Box::new(MarkToggle), cx);
        window.render_frame(cx);
    })
    .unwrap();
}

#[gpui_kit::test]
fn m_places_at_the_playhead_and_takes_it_away(cx: &mut TestAppContext) {
    let (handle, view) = open(cx);
    cx.update_window(handle, |_, window, cx| window.render_frame(cx))
        .unwrap();
    let before = view.read_with(cx, |view, _| view.mark_count());
    let armed = view
        .read_with(cx, |view, _| view.armed_layer())
        .expect("a layer");
    // The probe also focuses the view and puts the playhead somewhere clear.
    empty_spot(cx, handle, &view);

    cx.update_window(handle, |_, window, cx| {
        window.dispatch_action(Box::new(MarkToggle), cx);
    })
    .unwrap();

    assert_eq!(
        view.read_with(cx, |view, _| view.mark_count()),
        before + 1,
        "`m` places a mark at the playhead"
    );
    let placed = view
        .read_with(cx, |view, _| view.selected())
        .expect("the placed mark is selected");
    assert_eq!(placed.layer, armed);
    let time = view.read_with(cx, |view, _| view.document().time_of(placed));
    assert_eq!(
        view.read_with(cx, |view, _| view.session().playhead),
        time.expect("a time"),
        "the mark sits exactly on the playhead, with no click to re-aim"
    );

    // The same press again, with the playhead still on the mark: `m` toggles it away.
    cx.update_window(handle, |_, window, cx| {
        window.dispatch_action(Box::new(MarkToggle), cx);
    })
    .unwrap();
    assert_eq!(
        view.read_with(cx, |view, _| view.mark_count()),
        before,
        "`m` within the tolerance removes the mark instead of stacking a second one"
    );
    assert_eq!(view.read_with(cx, |view, _| view.selected()), None);
}

#[gpui_kit::test]
fn a_click_outside_a_mark_deselects_it(cx: &mut TestAppContext) {
    let (handle, view) = open(cx);
    cx.update_window(handle, |_, window, cx| window.render_frame(cx))
        .unwrap();
    // The probe also focuses the view and puts the playhead somewhere clear.
    let at = empty_spot(cx, handle, &view);
    place_at_playhead(cx, handle, at);
    assert!(view.read_with(cx, |view, _| view.selected()).is_some());

    let away = point(px(300.0), px(400.0));
    cx.update_window(handle, |_, window, cx| {
        Pointer::down(window, cx, away, Modifiers::default());
        Pointer::up(window, cx, away);
    })
    .unwrap();
    assert_eq!(
        view.read_with(cx, |view, _| view.selected()),
        None,
        "a press on the empty waveform drops the selection"
    );
}

#[gpui_kit::test]
fn the_right_button_names_only_the_mark_under_it(cx: &mut TestAppContext) {
    let (handle, view) = open(cx);
    cx.update_window(handle, |_, window, cx| window.render_frame(cx))
        .unwrap();
    // The probe also focuses the view and puts the playhead somewhere clear.
    let at = empty_spot(cx, handle, &view);

    // Nothing under the pointer: no target, so the context menu produces no items and never opens.
    cx.update_window(handle, |_, window, cx| Pointer::right_down(window, cx, at))
        .unwrap();
    assert_eq!(
        view.read_with(cx, |view, _| view.menu_target()),
        None,
        "an empty spot names no mark"
    );

    place_at_playhead(cx, handle, at);
    cx.update_window(handle, |_, window, cx| Pointer::right_down(window, cx, at))
        .unwrap();
    assert!(
        view.read_with(cx, |view, _| view.menu_target()).is_some(),
        "the mark handle under the pointer names its mark"
    );

    // Far from the mark the pointer is, again, over nothing.
    let away = point(px(100.0), px(400.0));
    cx.update_window(handle, |_, window, cx| Pointer::right_down(window, cx, away))
        .unwrap();
    assert_eq!(view.read_with(cx, |view, _| view.menu_target()), None);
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
    // The probe also focuses the view and puts the playhead somewhere clear.
    let at = empty_spot(cx, handle, &view);
    place_at_playhead(cx, handle, at);

    let target: Target = view
        .read_with(cx, |view, _| view.selected())
        .expect("the placed mark is selected");
    let placed_at = view
        .read_with(cx, |view, _| view.document().time_of(target))
        .expect("a time");
    let moved_to = point(px(f32::from(at.x) + 40.0), at.y);

    // Grab the mark where it is and drag it: the press has to land on the mark handle, which it does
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

    cx.update_window(handle, |_, window, cx| {
        window.dispatch_action(Box::new(Undo), cx);
    })
    .unwrap();
    assert_eq!(
        view.read_with(cx, |view, _| view.document().time_of(target)),
        Some(placed_at),
        "one undo step, opened at the first move, restores the pre-drag time"
    );
}

#[gpui_kit::test]
fn the_delete_key_removes_the_selected_mark_and_undo_restores_it(cx: &mut TestAppContext) {
    let (handle, view) = open(cx);
    cx.update_window(handle, |_, window, cx| window.render_frame(cx))
        .unwrap();
    let before = view.read_with(cx, |view, _| view.mark_count());
    // The probe also focuses the view and puts the playhead somewhere clear.
    let at = empty_spot(cx, handle, &view);
    place_at_playhead(cx, handle, at);

    cx.update_window(handle, |_, window, cx| Pointer::key(window, cx, "delete"))
        .unwrap();
    assert_eq!(
        view.read_with(cx, |view, _| view.mark_count()),
        before,
        "`suppr` removes the mark the placement selected"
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

/// `c`: the playhead's line comes back into the middle of the stack. Without it, seeking to a mark
/// from the panel moved the head somewhere off screen, which is what the author reported.
#[gpui_kit::test]
fn c_centres_the_playhead(cx: &mut TestAppContext) {
    let (handle, view) = open(cx);
    // Zoomed in, the stack is taller than the window, so there is somewhere to scroll to. At fit
    // zoom every line is on screen and centring is a no-op, which is not what this checks.
    zoom_in(cx, handle, &view);
    let focus = view.read_with(cx, |view, _| view.focus_handle());
    cx.update_window(handle, |_, window, cx| {
        window.focus(&focus, cx);
        window.render_frame(cx);
        for _ in 0..40 {
            window.dispatch_action(Box::new(SeekForward), cx);
        }
    })
    .unwrap();

    let line = view.read_with(cx, |view, _| view.playhead_line()).expect("a line");
    let (_, _, bounds, line_height) = view.read_with(cx, |view, _| view.debug_state());
    let (_, height) = bounds.expect("the canvas was laid out");
    let before = view.read_with(cx, |view, _| view.scroll_offset());

    cx.update_window(handle, |_, window, cx| {
        window.dispatch_action(Box::new(CenterPlayhead), cx);
    })
    .unwrap();

    let scroll = view.read_with(cx, |view, _| view.scroll_offset());
    let top = line as f32 * line_height;
    assert_ne!(scroll, before, "centring moved the stack");
    assert!(
        scroll <= top && top < scroll + height,
        "the playhead's line {line} is in view: {top} not in [{scroll}, {})",
        scroll + height
    );
}

/// A double click on the mark handle opens the field over it, on the canvas, and `enter` commits: the
/// author wanted the editor where the action happened, not in the far panel.
#[gpui_kit::test]
fn a_double_click_on_the_mark_handle_opens_the_field_over_it(cx: &mut TestAppContext) {
    let (handle, view) = open(cx);
    cx.update_window(handle, |_, window, cx| window.render_frame(cx))
        .unwrap();
    let at = empty_spot(cx, handle, &view);
    place_at_playhead(cx, handle, at);
    let target = view.read_with(cx, |view, _| view.selected()).expect("selected");

    cx.update_window(handle, |_, window, cx| {
        Pointer::double_down(window, cx, at);
        Pointer::up(window, cx, at);
        window.render_frame(cx);
    })
    .unwrap();
    assert!(view.read_with(cx, |view, _| view.edit_on_canvas()), "the canvas owns the field");

    view.update(cx, |view, _| view.commit_label(target, "the lick".to_owned()));
    assert_eq!(view.read_with(cx, |view, _| view.editing()), None);
    assert_eq!(
        view.read_with(cx, |view, _| view.document().label_of(target).map(str::to_owned)),
        Some("the lick".to_owned())
    );
}

/// The panel's `+` and the row editor, without a window: the panel is the editor the ticket asked
/// for, and its two edits go through the same document the canvas draws.
#[gpui_kit::test]
fn the_panel_places_at_the_playhead_and_renames(cx: &mut TestAppContext) {
    let (handle, view) = open(cx);
    cx.update_window(handle, |_, window, cx| window.render_frame(cx))
        .unwrap();

    let before = view.read_with(cx, |view, _| view.mark_count());
    let focus = view.read_with(cx, |view, _| view.focus_handle());
    cx.update_window(handle, |_, window, cx| window.focus(&focus, cx))
        .unwrap();
    view.update(cx, |view, cx| {
        view.place_at_playhead(0);
        cx.notify();
    });
    assert_eq!(view.read_with(cx, |view, _| view.mark_count()), before + 1);

    let target: Target = view
        .read_with(cx, |view, _| view.editing())
        .expect("the panel opens the editor on the mark it just placed");
    view.update(cx, |view, _| view.commit_label(target, "turnaround".to_owned()));
    assert_eq!(
        view.read_with(cx, |view, _| view
            .document()
            .label_of(target)
            .map(str::to_owned)),
        Some("turnaround".to_owned())
    );
    assert_eq!(
        view.read_with(cx, |view, _| view.editing()),
        None,
        "committing closes the editor"
    );

    cx.update_window(handle, |_, window, cx| {
        window.dispatch_action(Box::new(Undo), cx);
    })
    .unwrap();
    assert_eq!(
        view.read_with(cx, |view, _| view
            .document()
            .label_of(target)
            .map(str::to_owned)),
        Some(String::new()),
        "one commit is one undo step, not one per character"
    );
}

/// The marks panel as a picture, offscreen: the tabs, the layer header and the rows with their
/// pencil, next to the canvas. The canvas, the dock and the panel all paint, so this is the shot to
/// look at when judging whether the panel reads as an editor.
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
            let spike = cx.new(|cx| WaveformView::new(peaks::synthetic(60.0, 42), window, cx));
            register_panels(&spike, cx);
            let (dock, _skin) = DockSkin::dock_area("marks-shot", Some(1), window, cx);
            let for_dock = spike.clone();
            dock.update(cx, |dock, cx| {
                let wave = cx.new(|cx| WavePanel::new(for_dock.clone(), cx));
                dock.add_panel(wave, DockPlacement::Center, None, window, cx);
                let marks = cx.new(|cx| DocPanel::new(DocTab::All, for_dock.clone(), window, cx));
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

    // Place a mark at the playhead and open its row editor, so the ring on the canvas, the
    // selected row and the field in the panel all show.
    cx.update_window(handle, |_, window, cx| {
        Pointer::down(window, cx, point(px(160.0), px(40.0)), Modifiers::default());
        Pointer::up(window, cx, point(px(160.0), px(40.0)));
        window.dispatch_action(Box::new(MarkToggle), cx);
        Pointer::double_down(window, cx, point(px(160.0), px(40.0)));
        Pointer::up(window, cx, point(px(160.0), px(40.0)));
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

