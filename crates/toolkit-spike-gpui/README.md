# toolkit-spike-gpui

Throwaway code that answers [#14](https://github.com/cbenz/transcribe-app/issues/14):
what the [#7](https://github.com/cbenz/transcribe-app/issues/7) waveform stack looks like when it is written in GPUI with `gpui-kit`, next to
the same screen written in egui in `crates/waveform-prototype`.

Nothing here is promoted to `crates/app`. The report is `REPORT.md`; this file only says how to
run it.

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

The prototype variables — the ones that are not app commands — stay on raw keys: `1`/`2` line
break, `m` wheel model, `n` line numbers, `p` part palette.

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
src/disqualifiers.rs the four ticket-21 tests
```

`layout.rs`, `model.rs` and `peaks.rs` are included from `crates/waveform-prototype` with
`#[path]`, not copied: the domain is shared, so any difference between the two screens is a
toolkit difference. `model.rs` imports `egui::Color32`, which is the one place where the shared
domain was not toolkit-neutral; a four-byte `Color32` shadows the name (see `src/main.rs`).
