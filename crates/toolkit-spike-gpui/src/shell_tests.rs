//! The shell's own tests, in their own module because `workspace.rs` glob-imports `gpui_kit` and
//! that puts GPUI's `#[test]` macro in scope — the same trap `disqualifiers.rs` documents.
//!
//! Why these exist at all: the evidence that the dock is *tryable* was first taken under `Xvfb`
//! with `xdotool`, which exercises GPUI's **X11** backend and nothing of the Wayland path this app
//! would ship on. A layout is a value, though, and a value survives a round trip or it does not —
//! so the claims that matter are asserted here, with no display server of any kind.

use std::cell::RefCell;
use std::rc::Rc;

use gpui_kit::{
    AnyWindowHandle, AppContext as _, Bounds, Entity, TestAppContext, Window, WindowBounds,
    WindowOptions, base::Root,
    base::dock::{DockArea, DockAreaState},
    component::dock::DockSkin,
    px, size,
};

use crate::peaks;
use crate::view::WaveformView;
use crate::workspace::{default_arrangement, register_panels};

fn open_dock(
    cx: &mut TestAppContext,
) -> (AnyWindowHandle, Entity<DockArea>, Entity<WaveformView>) {
    cx.update(gpui_kit::init);
    cx.update(|cx| {
        let slot: Rc<RefCell<Option<(Entity<DockArea>, Entity<WaveformView>)>>> =
            Rc::new(RefCell::new(None));
        let slot_in_window = slot.clone();
        let (handle, _root) = gpui_kit::open_window(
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
            |window: &mut Window, cx: &mut gpui_kit::App| {
                let spike = cx.new(|cx| WaveformView::new(peaks::synthetic(60.0, 42), window, cx));
                register_panels(&spike, cx);
                let (dock, _skin) = DockSkin::dock_area("test", Some(1), window, cx);
                let for_dock = spike.clone();
                dock.update(cx, |dock, cx| {
                    default_arrangement(dock, &for_dock, window, cx)
                });
                // `open_window` wants one root view; the dock is it, and the handles we need are
                // handed back through the slot.
                *slot_in_window.borrow_mut() = Some((dock.clone(), spike));
                dock
            },
        )
        .expect("open a test window");
        let handle = handle.downcast::<Root>().expect("Base Root");
        let handle: AnyWindowHandle = handle.into();
        let (dock, spike) = slot.borrow_mut().take().expect("built in the window");
        (handle, dock, spike)
    })
}

/// `dump` produces pixels for the split sizes rather than the ratio that was asked for, so the
/// check is on the tree's shape and on a second dump matching the first — which is what a relaunch
/// actually does: write, read, write again.
#[gpui_kit::test]
fn a_docked_layout_survives_a_relaunch(cx: &mut TestAppContext) {
    let (handle, dock, _spike) = open_dock(cx);

    let first = dock.read_with(cx, |dock, cx| dock.dump(cx));
    let json = serde_json::to_string(&first).expect("the layout is serialisable");
    let reread: DockAreaState = serde_json::from_str(&json).expect("and readable again");
    assert_eq!(reread, first, "a layout must round-trip through JSON");

    let names = panel_names(&json);
    for expected in ["Waveform", "Structure", "Marks"] {
        assert!(
            names.iter().any(|name| name == expected),
            "{expected} missing from {names:?}"
        );
    }

    // Load it back the way a relaunch would: every panel has to be rebuilt from its name alone
    // through the registry installed by `register_panels`.
    let dock_for_load = dock.clone();
    let state = reread.clone();
    cx.update_window(handle, move |_, window, cx| {
        dock_for_load.update(cx, |dock, cx| {
            dock.load(state.clone(), window, cx).expect("load the layout");
        });
    })
    .unwrap();

    let second = dock.read_with(cx, |dock, cx| dock.dump(cx));
    assert_eq!(
        serde_json::to_value(&second).unwrap(),
        serde_json::to_value(&first).unwrap(),
        "loading a dumped layout must reproduce it"
    );
}

fn panel_names(json: &str) -> Vec<String> {
    let value: serde_json::Value = serde_json::from_str(json).unwrap();
    fn walk(value: &serde_json::Value, out: &mut Vec<String>) {
        match value {
            serde_json::Value::Object(map) => {
                if let Some(name) = map.get("panel_name").and_then(|name| name.as_str()) {
                    out.push(name.to_owned());
                }
                for child in map.values() {
                    walk(child, out);
                }
            }
            serde_json::Value::Array(items) => {
                for item in items {
                    walk(item, out);
                }
            }
            _ => {}
        }
    }
    let mut names = Vec::new();
    walk(&value, &mut names);
    names
}
