# Report — the same screen in GPUI

Ticket [18](../../.scratch/transcribe-app-v1/issues/18-prototype-choose-the-gui-toolkit.md), 2026-11-25.
One throwaway crate, `crates/toolkit-spike-gpui`, written the way a GPUI author would write it,
against the egui prototype in `crates/waveform-prototype`. No code is promoted; the answer to
"which toolkit" is the author's, and this file exists so that answer can be made on evidence.

## What was built, and what it does not cover

| The ticket 08 screen | egui prototype | GPUI spike |
|---|---|---|
| Line breaking: Continuous, break at part changes | yes | yes, both |
| One global time scale, ragged rows, short part leaves its row empty | yes | yes |
| Blocks look: saturated blocks on the surface, part names on the band | yes | yes |
| Waveform silhouette, two columns per pixel | yes | yes |
| Marks: bead and hairline, per layer, clipped to the line | yes | yes |
| Playhead: white line, triangle, highlighted row | yes | yes |
| Unified range, brackets with posts only at the real boundaries | yes | yes |
| Minimap, 52 px, part bands, sparse waveform, thumb | yes | yes, painted (not draggable) |
| Wheel: Instant, Smooth, Inertia | yes | yes |
| `ctrl+wheel` zoom anchored on the row under the pointer | yes | yes |
| `alt+wheel` line height | yes | yes (plus a slider) |
| Fit piece, zoom to range, isolate, seek, theme | yes | fit, zoom to range, seek, theme |
| Wash and Ribbon looks, the paint matrix | yes | no, Blocks only |
| Document panel, command palette, chord row | yes | no |
| Mark editing, undo, selection by drag | yes | no |
| Help overlay, scripted screenshots, headless input tests | yes | no |

So the spike answers the drawing-and-wheel question, which is what this app is. It does not
answer the shell question, and it has not been used by a human for an hour the way the egui
prototype has. Code: **1,309 lines** against **4,620** for the egui UI (`app.rs` +
`app/workspace.rs`), for the subset above.

## Measurements

Same machine, same day, release builds (`debug = 1` from the workspace profile), all window work
under `Xvfb` 1440×900 with Mesa's software Vulkan (`lavapipe`). Software rendering is the
important caveat: **these are not GPU frame times.**

| | GPUI + gpui-kit | egui |
|---|---|---|
| Crates compiled for the build | 544 | 213 |
| Cold `--release` build | 13m25s | 17m11s |
| Binary, with the workspace's `debug = 1` | 438 MB | 224 MB |
| Idle CPU, release, window open, nothing playing | 0.0 % | 0.0 % |
| Idle CPU, **debug**, window open | ~70 % of one core, with 0 frames painted | not measured |

The debug figure is a real finding rather than a flake: it reproduces, it is confined to the main
thread, and an empty view in the same binary costs 0 %. Under a debug profile the GPUI window
burns a core while painting nothing; the release build does not. Anyone iterating on an audio app
would notice. It is not a GPU measure and I would not generalise it beyond this stack.

Scene build, GPUI only, 1,388 × 860, the real piece, mean over 200 iterations
(`cargo run --release -p toolkit-spike-gpui -- --scene-bench`):

| px/s | line height | lines | primitives | scene build |
|---|---|---|---|---|
| 240 | 64 | 33 | 62 | 1.29 ms |
| 900 | 64 | 103 | 39 | 1.39 ms |
| 900 | 28 | 103 | 83 | 3.36 ms |
| 4,000 | 64 | 446 | 33 | 1.35 ms |
| 20,000 | 64 | 1,540 | 30 | 1.94 ms |

The first build of this file drew **one quad per waveform column**: 36,000–87,000 primitives a
frame, 0.6–1.4 ms to build and a crawl to scroll, because every one of those quads went through
`paint_quad` and the instance buffers on every frame. The waveform is now a single filled `Path`
holding one sub-path per segment of the whole stack — 30–83 primitives, at the price of 1.3–3.4 ms
of path building. The paint cost fell by three orders of magnitude and the build cost rose by two:
that is the right trade for scrolling, and it is also the finding — **the per-frame rebuild is the
cost, not the toolkit**. A real app caches the stack and translates it.

There is no equivalent number for egui: the prototype has no instrumentation, and adding it means
editing the arm that is supposed to stay untouched. That is a gap in this report, not a result.

## What the first build of this spike got wrong

Worth recording, because it is the part a reader would otherwise blame on GPUI:

- **It drew the synthetic signal, not the piece.** `peaks::synthetic` is noise by construction: a
  solid grey band where the egui prototype shows Garner. The spike now opens the prototype's own
  default recording and only falls back to the synthetic signal when the file is missing.
- **It used the wrong part palette.** The prototype's demo content hardcodes `Muted`; the ticket 08
  answer opens on `Sorbet`. The spike now applies the palette over the parts, and `p` cycles the
  four sets.
- **It ignored `gpui-kit`'s theme.** The chrome was painted with a hand-rolled palette. It now
  reads `cx.theme()` — background, border, foreground, muted — so the header, the footer and the
  controls follow the kit's theme and `primary`/`secondary` styling.
- **One quad per waveform column**, above.
- **It aliased at fit zoom.** A column spanning many peak buckets was sampled at one instant, so
  the whole-piece view came out as a zigzag; each column now asks `Peaks::range` for the span it
  covers, and falls back to the instant when the column is narrower than one bucket.
- Small ones: block corner radius, the ignored-part veil, the mark casing, the line-index gutter.

## Findings

**The stroke claim of ticket 02 is dead.** `PathStyle::Stroke(StrokeOptions)`,
`PathBuilder::stroke(px(w))`, dash arrays, and a `Background::LinearGradient` fill all exist in
`gpui-pre` 0.3.14. The spike uses a filled `Path` for the playhead triangle and a stroked `Path`
for the minimap thumb, and neither is a workaround.

**Text is not a paint primitive.** This is the sharpest difference found. egui draws a label from
the frame function (`painter.text(pos, align, text, font, colour)`). In GPUI a `canvas` paints
quads and paths; text has to be shaped by the text system and then painted per line:

```rust
let line = window.text_system().shape_line(
    text.clone().into(),
    px(size),
    &[TextRun { len: text.len(), font: font(".SystemUIFont"), color: rgba(colour).into(), ..TextRun::default() }],
    None,
);
line.paint(origin, px(size * 1.35), TextAlign::Left, None, window, cx)?;
```

Twenty lines of plumbing and three types for what is one call in egui, and nothing in the docs.rs
guide on custom drawing mentions it. It is not a blocker — the labels are there — but it is the
place where "hand-drawn UI" stops being the first-class case.

**`canvas` paint closures are `'static`, and the canvas size is only known in `prepaint`.**
Consequences a GPUI author lives with and an egui author does not:

- the view hands the closures a snapshot (`ViewState`) instead of borrowing itself, so every
  re-render clones the structure, the layers and an `Rc` of the peaks;
- the line stack cannot be built in `render()`, because it depends on the canvas width. The spike
  rebuilds it in `prepaint`, which means mutating the entity from inside the paint phase
  (`entity.update(...)`). That works, and it is also how a re-render loop is born: an author who
  calls `cx.notify()` from there gets a window that never sleeps. A shared `Rc<Cell<_>>` for the
  measured bounds is the safer idiom;
- `paint_quad` paints in **window** coordinates, so the canvas origin has to be added by hand.
  The egui painter arrives already positioned.

**Time belongs to the application.** egui repaints every frame, so the prototype's easing runs
from `frame()`. GPUI repaints on demand, so a gliding wheel needs a driver: the spike runs a 16 ms
timer task that stops as soon as neither the scroll nor the playhead needs a frame. Measured: 0
paints/s while idle, which is what makes the 0.0 % idle CPU possible.

**`gpui-kit` is the half egui leaves to the app.** The spike's top bar is built from the kit's
`Button`, `Switch` and `Slider`: about 40 lines including imports, and the controls come out
themed. Two caveats found in that small surface:

- the kit's state lives in your app, not in the widget: `Slider` needs an `Entity<SliderState>`
  created with `cx.new`, plus a stored `Subscription` to hear `SliderEvent::Change`. That is the
  shadcn model, and it is more wiring than egui's `ui.add(Slider::new(&mut value, ..))`;
- the kit and GPUI both re-export gpui, so `use gpui_kit::*` is enough to write `canvas` and
  `paint_quad`, but the deeper component paths (`gpui_kit::component::{button, slider, switch}`)
  have to be imported by hand.

**The "shared domain" was not toolkit-neutral.** `layout.rs` and `peaks.rs` are included from the
prototype with `#[path]` — verbatim, 555 lines that the two arms provably share. `model.rs` is the
exception: it imports `egui::Color32` for its part colours, and a `use` path cannot name a module
of the including crate, so the spike keeps a copy with that one line changed and a test
(`src/shared.rs`) that fails if the copy drifts. Worth knowing before the spec fixes the domain
types: a `Color` of the app's own, converted at the edge of each toolkit, is the shape that would
have cost nothing here.

## The component inventory

`custom` = hand-drawn or hand-composed from primitives. `ootb` = the toolkit or its ecosystem
ships it. The egui column is what `crates/waveform-prototype` actually does, not what it could do.

| Component | egui | GPUI + gpui-kit |
|---|---|---|
| Waveform stack: line breaking, ragged rows, vertical scroll | custom; scroll offset and three wheel models hand-rolled over raw `MouseWheel`, lines built in `frame()` | custom; same models over `on_scroll`, lines built in `prepaint` |
| Waveform silhouette | custom, `Mesh`, two columns per pixel | custom, `paint_quad` per column (or one filled `Path`) |
| Part blocks and bands | custom, `Painter::rect_filled` | custom, `paint_quad` |
| Part names on the band | **ootb**: `painter.text` | **custom**: `text_system().shape_line` + `TextRun` + `paint` |
| Marks: beads, casing, hairlines | custom | custom |
| Playhead, triangle, row highlight | custom; triangle as shapes | custom; triangle as a filled `Path` |
| Unified range, brackets, handles | custom | custom |
| Minimap | custom; the egui prototype also made it a scrollbar | custom; painted only in the spike |
| Hover shared between canvas and panel | custom | custom (not built in the spike) |
| Top bar and variables row | ootb containers, custom layout | **ootb**: `gpui-kit` `Button`, `Switch`, `Slider` |
| Sliders for zoom and line height | ootb `Slider`, restyled by hand for the light theme | **ootb**: `gpui-kit` `Slider`, themed, + `Entity`/`Subscription` wiring |
| Theme: System / GitHub / Catppuccin with a palette per theme | custom `Visuals` per theme | `gpui-kit` has `Theme`/`ThemeColor`; the spike still uses a hand-rolled palette |
| Command palette | custom, ~150 lines in `workspace.rs` | **ootb candidate**: `gpui-kit` `Command` (not wired in the spike) |
| Document panel: split, resize, two tabs | ootb `SidePanel`, tabs custom | **ootb candidate**: `gpui-kit` `Dock` + `Tab` (not wired) |
| Structure view: parts as buttons, chords, notes | custom over ootb buttons/labels | custom over kit `Button` |
| Marks list: layers, chips, `shown`/`only` | custom over ootb toggles | custom over kit `Switch` |
| Mark label text input, IME | ootb `TextEdit` | **ootb**: `gpui-kit` `TextInput` (IME unverified) |
| Native menu bar | none; drawn menus or the palette | GPUI app menu; the kit's menu components for the window |
| File dialog | ootb `rfd` | GPUI's own `prompt_for_paths`; unverified here |
| Shortcuts: one command table, overrides file, remap from the UI | custom table + custom settings file | GPUI `Action` + `Keymap` JSON close to [ticket 04](../../.scratch/transcribe-app-v1/issues/04-grilling-commands-shortcuts-undo.md); unverified here |
| Tooltips, help overlay, status readout | ootb tooltip + custom overlay | kit tooltip + custom overlay |
| Headless tests driving real input | `egui::Context::run_ui`, no dependency | `TestAppContext`/`VisualTestAppContext` exist; unverified here |
| Screenshots for the paint matrix | `--shots`, PPM, needs Xvfb | `HeadlessAppContext::capture_screenshot` / visual test context; unverified here |

Counted honestly: the kit turns five of the shell components from `custom` into `ootb` — top bar
controls, sliders, palette, panel with tabs, text input — and one canvas component (band text)
goes the other way.

## What is still unmeasured

Everything that needs a GPU, a human or a bigger port:

1. Frame time with a real GPU, at 1024×640 and 20 lines, while scrolling and while the playhead
   runs. The software-Vulkan numbers above cannot stand in.
2. The debug-profile spin: is it the scene build, the present path, or the X11 loop? A release
   build does not show it, so it may never matter.
3. IME and text input in the palette and in a mark label.
4. AccessKit: what a screen reader gets from the stack, and what it would cost to give each line a
   role and a name.
5. The panel, the palette and the keymap ported from `gpui-kit`, which is the half that would
   justify the pre-1.0 pin.
6. Headless tests and screenshots: `TestAppContext` and `capture_screenshot` are unverified here.
7. The same scene-build measurement on the egui side.

## Verdict

None here: [ticket 18](../../.scratch/transcribe-app-v1/issues/18-prototype-choose-the-gui-toolkit.md)
sets the bar — same screen in no more rounds, a frame time the author can feel, and the shell
components paying for the pin — and only the author can weigh it. What this spike adds to that
decision: the drawing model works and is not slower to build; the sharpest cost is text on a
canvas; the sharpest gain is the shell the kit already ships.
