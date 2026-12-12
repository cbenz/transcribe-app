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
| `m` | `waveform::MarkToggle` |
| `c` | `waveform::CenterPlayhead` |
| `delete` | `waveform::DeleteMark` |
| `secondary-z`, `secondary-shift-z` | `waveform::Undo`, `waveform::Redo` |
| `escape` | drops the selection and any open field (listener, not a command) |

`waveform::ShowInPanel` is bound to no key: it is the context menu's `Show in panel`.

An existing `.spike/keymap.json` is not rewritten: delete it to pick up the bindings added by a
later build. The one written before #11's pass lacks `m`, `c` and the undo pair, which is why
`ctrl+z` did nothing.

The prototype variables — the ones that are not app commands — stay on raw keys: `1`/`2` line
break, `w` wheel model, `n` line numbers, `p` part palette.

## Mark editing

The ticket asked what a click hits first when the left button already seeks, drags a range and
grabs the loop and selection edges. The author tried the switchboard the egui pass left behind and
answered; this build carries the answers, not the comparison, so the six switches are gone.

**Those answers, for the record** (the issue holds the reasoning):

| Question | Answer |
|---|---|
| how a mark is placed | `m` at the playhead, and nothing else: no `alt+click`, no placing click, and no field opening on the way — a placement is mute |
| what `m` does on a mark | it toggles: within 8 px of a mark handle it deletes it instead of stacking a second one |
| what a mark snaps to | the playhead and the part edges, both, within 8 px — except the candidate a dragged mark was grabbed on |
| what deletes a mark | `suppr`, and the right button's `Delete mark` on a mark |
| how the layer being edited is chosen | the marks panel's layer tab: it filters the list, shows the layer alone and arms it |
| where the label is entered | over the mark handle: a double click on the canvas opens the field there; `rename` in the panel opens one in the row; `enter` or leaving the field commits |
| when a drag opens its undo step | at its first real move |

**Two dock panels, not one.** `Structure` and `Marks` sit beside each other, the way `#8` placed
them, and both use the same furniture: one row per thing, the timecode as a link at the right edge
of the row, and the whole row clickable. `Marks` carries tabs — `All`, virtual and with no side
effects, plus one per layer; a layer tab arms that layer and shows it alone on the canvas, `All`
brings every layer back. A row is the label, `rename`, `×` and the timecode. `Structure` is one row
per part occurrence, numbered, timecode at the right.

**The label field opens where the click happened.** A double click on a mark handle puts the field over
it, on the canvas; `rename` in the panel puts one in the row. One undo step per commit.

**Finding a mark.** A mark is 7 px wide, so seeking to it is not the same as seeing it: a seek and
the right button's `Show in panel` flash it — three rings that grow and fade over 1.4 s — and
`Show in panel` selects the row as well.

**On the canvas**, a press on a mark handle wins over the waveform: the handle gains a thicker ring
in the layer's own colour, the mark drags, and the press ends any live range. A press on the empty
waveform seeks *and* drops the selection, and `escape` drops it from the keyboard. The right button
names only the mark handle under the pointer, so the menu does not open over empty canvas; its items are
`Show in panel` and `Delete mark`, and `suppr` dismisses the menu it was opened from. `ctrl+z` undoes
and `ctrl+shift+z` redoes the marks only, as document snapshots — the session (playhead, range,
loop) is never undone.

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
- **`tab` is not a canvas key on gpui-kit, and that is why the layer cycle went away.** `gpui-base`'s
  `Root` binds `tab` and `shift-tab` to its focus traversal, so a canvas listener never sees it; the
  egui pass had the same finding. A key *binding* can claim it (`secondary-tab`), which the previous
  build did, but 0.11 cannot release a binding again and the answer to the layer question turned out
  to be the panel's tabs, not a key. Both the cycle and its two bindings are gone.
- **A hit test has to be in pixels, not seconds.** The mark handle is 7 px wide at every zoom, so the
  tolerance and the snap threshold are `HIT_PX / zoom` and `SNAP_PX / zoom`; a fixed number of
  seconds would make the mark handle ungrabbable at fit zoom and a trap at a fine one.
- **The mark's ring and the range band can coexist.** They answer different questions — where the
  next command applies, and what will be looped or zoomed — and the ring reads on a saturated part
  colour where a band does not. Whether a mark needs a *selection* separate from the ring is the
  ticket's own question; the prototype gives it the ring only.
- **A press on a mark must end the range.** Pressing a mark handle is a grab, not a seek, and
  leaving the old band alive makes two selections disagree about what the next command acts on.
- **A label field that asks for the rest of its row widens a resizable dock panel.** The field is
  `w(px(150.0))` and `flex_none()`, not `flex_1()` — the same finding as in the egui pass, and the
  dock reproduces it exactly.
- **The panel's layer header does not fit four controls on one line at 320 px.** It is two rows:
  name and `+`, then `shown`. The first render of `shots/marks-panel-1024x640.png` is what showed
  it, and the `only` switch that made it four is gone with the tabs.
- **A mark sitting on a part break has to be drawn on the row that ends there.** The break is a gap
  between two cards, so painting that mark at the next row's left edge put it inside the following
  part, where the author read it as vanished. `marks::on_line` decides it, and it takes a
  `continued` flag for the row that opens the visible stack: otherwise the mark disappears when the
  row it belongs to scrolls out of view.
- **Half a mark handle on each side of a break.** A mark sitting on a part break is drawn as two half
  discs, the left one at the right edge of the row that stops there and the right one at the left
  edge of the row that picks up. Drawing it wholly on one row made a mark dragged onto a break look
  like it had jumped into the neighbouring part.
- **The mark handle's selection ring is two rounded quads, not a stroke.** The window paints quads and
  paths, and a hollow ring in the layer's own colour is an outer disc plus an inner disc in the
  casing colour. The white square the first pass drew is gone; the ring keeps the hue, which was
  the author's ask.
- **The context menu hangs off the canvas, not off the mark handle.** A mark handle is painted geometry, not an
  element, so the menu cannot be attached to it. The right press records the mark it hit and the
  menu builder returns its items only when there is one — an empty `PopupMenu` renders nothing, so
  the menu does not open over empty canvas.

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
src/marks.rs         #11's document (marks with ids and labels), the toggle, snap, undo
src/disqualifiers.rs the four ticket-21 tests
src/mark_gestures.rs #11's gestures through real input, and the marks-panel screenshot
```

`layout.rs`, `model.rs` and `peaks.rs` are included from `crates/waveform-prototype` with
`#[path]`, not copied: the domain is shared, so any difference between the two screens is a
toolkit difference. `model.rs` imports `egui::Color32`, which is the one place where the shared
domain was not toolkit-neutral; a four-byte `Color32` shadows the name (see `src/main.rs`).
