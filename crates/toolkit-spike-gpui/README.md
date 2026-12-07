# toolkit-spike-gpui

Throwaway code that answers two questions.

[#14](https://github.com/cbenz/transcribe-app/issues/14): what the
[#7](https://github.com/cbenz/transcribe-app/issues/7) waveform stack looks like when it is
written in GPUI with `gpui-kit`, next to the same screen written in egui in
`crates/waveform-prototype`. That verdict is in `REPORT.md`.

[#11](https://github.com/cbenz/transcribe-app/issues/11): how a mark is placed, moved, labelled
and deleted when the left button on that stack already seeks, drags a selection and grabs the loop
and selection edges. The egui pass for this ticket was built and discarded with its crate; what it
found is kept in the issue, and the six questions it raised are the switchboard in the Marks panel
here. See [Mark editing](#mark-editing).

Nothing here is promoted to `crates/app`. The reports are `REPORT.md` and the issue; this file
says how to run it and what the switches do.

## Run

```sh
cargo run --release -p toolkit-spike-gpui                 # six minutes of synthetic signal
cargo run --release -p toolkit-spike-gpui -- piece.flac   # any file symphonia reads
cargo run --release -p toolkit-spike-gpui -- --scene-bench # geometry timing, no window
```

The audio never plays: the playhead runs on a fake clock (`space`), as in the prototype. The
question is the drawing and the input, not the sound.

## Keys

The app commands are GPUI `Action`s bound from a **keymap file**:
`crates/toolkit-spike-gpui/.spike/keymap.json`, written with the defaults on first run. Edit it
and relaunch
— that is the point. `secondary-` follows the host OS (ctrl on Linux, cmd on macOS).

| Key | Action |
|---|---|
| `f` | `waveform::Fit` |
| `z` | `waveform::ZoomSelection` |
| `i` | `waveform::Isolate` |
| `space` | `waveform::TogglePlayhead` |
| `t` | `waveform::NextTheme` |
| `=` `-` | `waveform::ZoomIn`, `waveform::ZoomOut` |
| `←` `→` | `waveform::SeekBack`, `waveform::SeekForward` |
| `secondary-k` | `waveform::TogglePalette` |
| `secondary-2`, `secondary-0` | `waveform::PanelRight`, `waveform::PanelOff` |
| `delete` | `waveform::DeleteMark` |
| `secondary-z`, `secondary-shift-z` | `waveform::Undo`, `waveform::Redo` |
| `secondary-tab`, `secondary-shift-tab` | `waveform::CycleLayer`, `waveform::CycleLayerBack` |

An existing `.spike/keymap.json` is not rewritten: delete it to pick up the bindings added by a
later build.

The prototype variables — the ones that are not app commands — stay on raw keys: `1`/`2` line
break, `m` wheel model, `n` line numbers, `p` part palette.

## Mark editing

The ticket's question is what a click hits first, and each of its six sub-questions is a switch in
the Marks panel, cycled by clicking it. The values are compared without a rebuild; the defaults are
the ones marked below.

| Switch | Values | What it changes |
|---|---|---|
| `place` | `alt+click`, `armed click`, `both` (**both**) | which press creates a mark. `armed click` places on a plain click that never became a range, so drag-select still works |
| `snap` | `off` (**off**), `playhead`, `part edges`, `both` | the times a placed or moved mark lands on, within 8 px at any zoom |
| `delete` | `key` (**key**), `alt+click`, `context menu` | what removes the selected mark. The `delete` key always works; the other two are additional doors |
| `layer` | `click name` (**click name**), `key cycles`, `only arms` | how the layer being edited is chosen, and whether it gates the hit test |
| `label` | `panel optional` (**panel optional**), `prompt on place`, `canvas double click` | where the label is entered |
| `drag undo` | `first move` (**first move**), `on press`, `on release` | when a drag of a mark opens its undo step |

**The panel is the editor.** Each mark is a row: its timecode as a seek button, its label, a `×`
to delete it. Each layer has a `+` that places a mark at the playhead, `only` (show that layer
alone without touching the others' switches) and `shown`. The layer button that names the layer is
also the one that arms it: the armed layer is the one a plain click places into, the one `only
arms` restricts the pointer to, and the one the cycle key moves.

**On the canvas**, a press on a bead wins over the waveform: the bead takes a ring, the mark can be
dragged, and the press ends any live range. `ctrl+z` undoes and `ctrl+shift+z` redoes the marks
only, as document snapshots — the session (playhead, range, loop) is never undone.

## Selecting

Drag on the canvas: the playhead goes where you pressed, the band follows the pointer, and it
stays when you let go, so `z` can zoom to it and `i` can isolate it. A press with no move is a
seek and nothing else.

One rule comes from the stacked model rather than from the toolkit: a line holds only as much
time as it spans at the current zoom, so a pointer past its right edge stops at the line's end
instead of running into empty canvas. Selecting a long stretch means dragging down into the next
row — which is why the band keeps its brackets at real boundaries only, and why `canvas.rs` draws
it a row at a time.

The **Commands** button opens the palette (`gpui-kit`'s `Command`); every entry carries the same
`Action` the keymap binds.

## The dock

The window is a `gpui-kit` `DockArea`: `Waveform` in the centre, `Structure` and `Marks` tabbed in
the right dock. Drag a tab, drop it in another dock, resize the split — the layout is written to
`.spike/dock.json` and restored on the next launch. Delete the file to start
from the default arrangement.

## Where it was measured, and on which backend

Worth knowing before trusting a screenshot:

- The dock evidence was first taken under **`Xvfb` + `xdotool`** — GPUI's **X11** backend, on a
  throwaway display, so nothing steals focus from the session. It proves the toolkit's dock drags,
  redocks and persists; it says nothing about the Wayland path the app would ship on.
- The claims that matter no longer depend on either: `cargo test` asserts the layout round-trip
  headlessly, with no display server at all.
- For the GPU number [#14](https://github.com/cbenz/transcribe-app/issues/14) asks for, run the release build **on the session** — sway has DRI3,
  Xvfb does not:

  ```sh
  cargo run --release -p toolkit-spike-gpui           # opens on the session, real GPU
  SPIKE_REPORT=1 cargo run --release -p toolkit-spike-gpui   # paints/s and renders/s once a second
  ```

  The frame counter is in the footer (build ms, paint ms, mean). To capture the window without
  grabbing the whole screen:

  ```sh
  geometry=$(swaymsg -t get_tree | jq -r '.. | objects | select(.name? | test("toolkit-spike")) | .rect | "\(.x),\(.y) \(.width)x\(.height)"' | head -1)
  grim -g "$geometry" shots/gpu-1024x640.png
  ```

  For synthetic input on Wayland, `wtype` types and `ydotool` drives pointer and keys through
  uinput; both need the compositor to be left alone, which is the point.

## What the gestures found

- **A label belongs to the mark, not to its index.** `marks::Document::demo` seeds the labels once,
  from the layer and the mark's position in the demo generator, and from then on a name travels
  with its point: deleting a neighbour no longer renames anything. The egui pass said the same and
  the finding survived the port unchanged.
- **`tab` is not a canvas key on gpui-kit either.** `gpui-base`'s `Root` binds `tab` and
  `shift-tab` to its focus traversal, so a `tab` key down never reaches the canvas listener — the
  test `the_cycle_key_moves_the_armed_layer_but_tab_never_arrives` asserts exactly that. A key
  *binding* can claim the keystroke (`secondary-tab` here, in the `waveform` context), and 0.11 has
  no way to release a binding again, so a claim on plain `tab` would be a global one: the value is
  called `key cycles` rather than `tab cycles` for that reason.
- **A hit test has to be in pixels, not seconds.** The bead is 7 px wide at every zoom, so the
  tolerance and the snap threshold are `HIT_PX / zoom` and `SNAP_PX / zoom`; a fixed number of
  seconds would make the bead ungrabbable at fit zoom and a trap at a fine one.
- **The mark's ring and the range band can coexist.** They answer different questions — where the
  next command applies, and what will be looped or zoomed — and the ring reads on a saturated part
  colour where a band does not. Whether a mark needs a *selection* separate from the ring is the
  ticket's own question; the prototype gives it the ring only.
- **A press on a mark must end the range.** With `armed click`, pressing a bead is a grab, not a
  seek, and leaving the old band alive makes two selections disagree about what the next command
  acts on.
- **A label field that asks for the rest of its row widens a resizable dock panel.** The field is
  `w(px(150.0))` and `flex_none()`, not `flex_1()` — the same finding as in the egui pass, and the
  dock reproduces it exactly.
- **The panel's layer header does not fit four controls on one line at 320 px.** It is two rows:
  name and `+`, then `only` and `shown`. The first render of `shots/marks-panel-1024x640.png` is
  what showed it.

## Tests

```sh
cargo test -p toolkit-spike-gpui
```

`src/disqualifiers.rs` answers [#14](https://github.com/cbenz/transcribe-app/issues/14)'s four short questions with four tests: a wheel event
driven headlessly, a screenshot with no window on screen, an IME composition reaching a `gpui-kit`
input, and what AccessKit receives from a hand-drawn canvas. The screenshot test writes
`shots/headless-1024x640.png`.

Wheel scrolls, `ctrl+wheel` zooms anchored on the row under the pointer, `alt+wheel` changes the
line height.

## Layout

```
src/main.rs          bootstrap: gpui_kit::application + open_window
src/workspace.rs     the shell: dock, document panels, command palette, keymap file
src/view.rs          the Entity: state, actions, wheel, the two canvases
src/canvas.rs        state -> Scene (quads and labels), then Scene -> Window::paint_quad
src/palette.rs       Color32 (the shape the shared model needs) and the GitHub palettes
src/scroll.rs        the three wheel models, driven from a timer task rather than from a frame
src/bench.rs         --scene-bench, geometry only, no window
src/marks.rs         #11's document (marks with ids and labels), the six switches, snap, undo
src/disqualifiers.rs the four ticket-21 tests
src/mark_gestures.rs #11's gestures through real input, and the marks-panel screenshot
```

`layout.rs`, `model.rs` and `peaks.rs` are included from `crates/waveform-prototype` with
`#[path]`, not copied: the domain is shared, so any difference between the two screens is a
toolkit difference. `model.rs` imports `egui::Color32`, which is the one place where the shared
domain was not toolkit-neutral; a four-byte `Color32` shadows the name (see `src/main.rs`).
