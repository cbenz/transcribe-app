# toolkit-spike-gpui

Throwaway code that answers [issue 21](../../.scratch/transcribe-app-v1/issues/21-prototype-choose-the-gui-toolkit.md):
what the ticket 08 waveform stack looks like when it is written in GPUI with `gpui-kit`, next to
the same screen written in egui in `crates/waveform-prototype`.

Nothing here is promoted to `crates/app`. The report is `REPORT.md`; this file only says how to
run it.

## Run

```sh
cargo run --release -p toolkit-spike-gpui                 # six minutes of synthetic signal
cargo run --release -p toolkit-spike-gpui -- piece.flac   # any file symphonia reads
```

The audio never plays: the playhead runs on a fake clock (`space`), as in the prototype. The
question is the drawing and the input, not the sound.

## Keys

| Key | What it does |
|---|---|
| `space` | run the fake playhead |
| `f` | fit the whole piece to the window |
| `z` | zoom the loop/selection onto one line |
| `i` | isolate the loop/selection |
| `1` `2` | line break: Continuous, break at part changes |
| `t` | theme: GitHub dark, GitHub light |
| `m` | wheel model: Instant, Smooth, Inertia |
| `+` `-` | zoom in, out |
| `←` `→` | seek one second |

Wheel scrolls, `ctrl+wheel` zooms anchored on the row under the pointer, `alt+wheel` changes the
line height.

## Layout

```
src/main.rs      bootstrap: gpui_kit::application + open_window
src/spike.rs     the Entity: state, keys, wheel, the two canvases
src/canvas.rs    state -> Scene (quads and labels), then Scene -> Window::paint_quad
src/palette.rs   Color32 (the shape the shared model needs) and the GitHub palettes
src/scroll.rs    the three wheel models, driven from a timer task rather than from a frame
```

`layout.rs`, `model.rs` and `peaks.rs` are included from `crates/waveform-prototype` with
`#[path]`, not copied: the domain is shared, so any difference between the two screens is a
toolkit difference. `model.rs` imports `egui::Color32`, which is the one place where the shared
domain was not toolkit-neutral; a four-byte `Color32` shadows the name (see `src/main.rs`).
