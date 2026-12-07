# Report — the same screen in GPUI

Ticket [#14](https://github.com/cbenz/transcribe-app/issues/14), 2026-11-25.
One throwaway crate, `crates/toolkit-spike-gpui`, written the way a GPUI author would write it,
against the egui prototype in `crates/waveform-prototype`. No code is promoted; the answer to
"which toolkit" is the author's, and this file exists so that answer can be made on evidence.

## What was built, and what it does not cover

| The [#7](https://github.com/cbenz/transcribe-app/issues/7) screen | egui prototype | GPUI spike |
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
| Document panel: split, resize, two tabs | yes, a fixed `SidePanel` with hand-drawn tabs | **yes, a real dock**: drag a tab out, redock it, resize the split, relaunch and find the layout — `DockArea` + `DockSkin` |
| Command palette: filter, `↑↓`, `enter` | yes, ~150 lines in `workspace.rs` | **yes**: `gpui-kit` `Command` + `CommandState`, wired in 20 lines |
| Chord row | yes | no |
| Selection by drag, click to seek | yes, `response.drag_started_by` + `locate` | **yes**: `on_mouse_down`/`move`/`up` + the view's own hit test over `lines`; band drawn per row, brackets at real boundaries only |
| Mark dragging, edge dragging, undo steps | yes | no |
| Mark editing | yes | no |
| Help overlay | yes | no |
| Headless input tests | yes, `egui::Context::run_ui` | **yes**: `TestAppContext` + `test-support`: wheel, IME, AccessKit, screenshot, drag-to-select, dock round-trip |
| Screenshots | yes, PPM, needs Xvfb | **yes**: `capture_screenshot` offscreen, no Xvfb, PNG |

The selection drag was the first thing the spike left out and the most informative to add back:
`canvas.rs` already knew how to paint the band, but nothing set `session.selection`, so the band
was a hardcoded 12..34 s fixture. Porting it cost ~70 lines and one already-shared helper
(`layout::x_to_time`), and it exercised the part of GPUI a retained painter would have hidden: a
drag is "state changes, `notify`, repaint from scratch", and the hit test is the view's own,
against the same `lines` the paint uses. Two of its rough edges are worth recording — the stacked
model clamps a pointer past a line's right edge to the line's end (a row holds what it spans), and
a `MouseDown` handler needs `window.focus(&handle, cx)`, not `window.focus(&handle)`.

So the spike answers the drawing-and-wheel question and the shell question. What it still lacks is a
human hour on it, which is the author's half. Code: **2,912 lines** (`src/`, less the copied `model.rs`; the two files included from the
prototype do not count) against **4,687** for the egui side (`app.rs` + `app/*.rs`, tests
included), for the subset above — and the 700 lines the shell added are the ones that bought a dock, a palette and a
keymap file.

## What the Coding Guides change for the real app

GPUI Kit ships its rules as agent skills (`npx skills add longbridge/gpui-kit -g`, installed at user
level like the rest of the author's skills; see the repo `AGENTS.md`). The spike was written before they were
read, so this is the honest delta between what it does and what the guides ask — the list to carry
into the real code, not a defect list for throwaway code.

1. **Theme tokens before literals.** `palette.rs` hand-rolls four palettes in hex and `canvas.rs`
   hardcodes `BLOCK_RADIUS`, `GAP`, `INSET`. Chrome must come from `cx.theme()`; the part colours
   are domain data and stay in the model, which the guides allow.
2. **Feature crates, not files.** One crate with `view.rs` / `workspace.rs` / `canvas.rs` classifies
   files by implementation role. The guides want a capability per crate (`workspace`, `waveform`,
   `structure`, `marks`) with the app shell composing them.
3. **Layout work out of `prepaint`.** The spike fits the piece and rebuilds the stack inside the
   canvas's prepaint closure, because that is the only place the width is known. In the real app
   that is an explicit measure step owned by the view, not a mutation hidden in a render callback.
4. **Handler names.** `act_fit`, `act_zoom_selection` follow a prefix the guides do not have; they
   ask for `on_<intent>` or the intent itself (`fit_piece`, `zoom_to_selection`).
5. **Accessibility per screen.** AccessKit was proved on a single element. The guides want every
   interactive surface reached through the tree, re-read after each state change.
6. **Tests by layer.** Geometry and state transitions belong in pure tests (`layout.rs` already has
   them), then `VisualTestContext` for focus, keyboard and pointer contracts — the spike jumps to
   `TestAppContext` and a screenshot.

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

The egui side now has the same measurement, added as `--scene-bench` in
`crates/waveform-prototype` (`cargo run --release -p waveform-prototype -- --scene-bench`). It times
one headless `egui::Context::run_ui` pass at the same five zoom/line-height pairs, on the same piece,
and counts the shapes that pass produced:

| px/s | line height | lines | shapes | frame ms |
|---|---|---|---|---|
| 240 | 64 | 42 | 27,174 | 1.60 |
| 900 | 64 | 139 | 29,269 | 1.76 |
| 900 | 28 | 139 | 59,575 | 3.57 |
| 4,000 | 64 | 614 | 29,262 | 1.91 |
| 20,000 | 64 | 1,540 | 29,262 | 1.73 |

(Run on an idle machine, the same piece and screen as the GPUI table. On a loaded one the same
command reported up to 3.9–9.7 ms, which is why both tables are quoted as a range and neither as a
ranking.)

**Read the two tables with one caveat.** They do not time the same operation: the GPUI figure is
`canvas::build` (geometry into primitives) and the egui one is layout + shape building +
tessellation, which is everything egui does on the CPU before the GPU sees a frame. Both are read
against 16 ms, and on that reading neither toolkit is the problem — the work is 1.5–3.6 ms on the
GPUI side and 1.6–3.6 ms on the egui side, for the same picture. What differs by three orders of
magnitude is the number of things handed to the rasteriser: 30–83 primitives for GPUI (one filled
`Path` for the whole stack) against ~29,000 egui shapes. That is why the egui number barely moves
with the line count and the GPUI build time does: egui's cost is per-shape bookkeeping on a stack
that rebuilds every frame, GPUI's is path building. A real app caches both.

## What the first build of this spike got wrong

Worth recording, because it is the part a reader would otherwise blame on GPUI:

- **It drew the synthetic signal, not the piece.** `peaks::synthetic` is noise by construction: a
  solid grey band where the egui prototype shows Garner. The spike now opens the prototype's own
  default recording and only falls back to the synthetic signal when the file is missing.
- **It used the wrong part palette.** The prototype's demo content hardcodes `Muted`; the [#7](https://github.com/cbenz/transcribe-app/issues/7)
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

**The stroke claim of [#3](https://github.com/cbenz/transcribe-app/issues/3) is dead.** `PathStyle::Stroke(StrokeOptions)`,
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
| Command palette | custom, ~150 lines in `workspace.rs` | **ootb**: `gpui-kit` `Command` + `CommandState`, ~20 lines |
| Document panel: split, resize, two tabs | ootb `SidePanel`, tabs custom | **ootb**: `gpui-kit` `DockArea` + `DockSkin`, drag/redock/persist, ~40 lines + the panel trait |
| Structure view: parts as buttons, chords, notes | custom over ootb buttons/labels | custom over kit `Button` |
| Marks list: layers, chips, `shown`/`only` | custom over ootb toggles | custom over kit `Switch` |
| Mark label text input, IME | ootb `TextEdit` | **ootb**: `gpui-kit` `TextInput` (IME unverified) |
| Native menu bar | none; drawn menus or the palette | GPUI app menu; the kit's menu components for the window |
| File dialog | ootb `rfd` | GPUI's own `prompt_for_paths`; unverified here |
| Shortcuts: one command table, overrides file, remap from the UI | custom table + custom settings file | GPUI `Action` + a keymap JSON read through `KeyBinding::load`, plus a name→action table; **verified end to end** (see the shell section) |
| Tooltips, help overlay, status readout | ootb tooltip + custom overlay | kit tooltip + custom overlay |
| Headless tests driving real input | `egui::Context::run_ui`, no dependency | **ootb**: `TestAppContext` + `gpui-kit`'s `test` module behind `test-support`; four tests pass in 1.9 s |
| Screenshots for the paint matrix | `--shots`, PPM, needs Xvfb | **ootb**: `HeadlessAppContext::capture_screenshot`, PNG, no Xvfb, no window |

Counted honestly: the kit turns **seven** of the shell components from `custom` into `ootb` — top
bar controls, sliders, palette, panel with tabs, text input, headless tests, screenshots — and one
canvas component (band text) goes the other way.

## The four disqualifiers, answered by tests

[#14](https://github.com/cbenz/transcribe-app/issues/14) lists four things egui does not have to be cleared before anything else. All four are
`#[gpui_kit::test]` cases in `src/disqualifiers.rs`; `cargo test -p toolkit-spike-gpui` runs them
in 1.9 s including the eleven tests the shared domain already had.

| Disqualifier | Verdict | What it cost |
|---|---|---|
| A wheel event driven headlessly | **no hole.** `window.dispatch_event(ScrollEvent{..}.to_platform_input(), cx)` inside `cx.update_window`, after one `render_frame` so the stack is laid out. 24 `ctrl+wheel` notches zoom 16 → 290 px/s, then a plain wheel moves the offset. No GPU, no window, no extra dependency beyond `test-support`. | ~15 lines of test, and the knowledge that the stack is built in `prepaint` so a frame must run first. |
| A screenshot without a window on screen | **no hole, and better than egui.** `HeadlessAppContext::with_platform(.., platform::current_headless_renderer)` + `capture_screenshot` returns an `RgbaImage` from a window that was never shown: `shots/headless-1024x640.png`, 2048×1280 device pixels at scale factor 2. No Xvfb, no PPM, no external tool. | ~15 lines. The egui arm needs `--shots` under Xvfb. |
| IME in `gpui-kit`'s `TextInput` | **no hole for composition.** `TestInput::new(ElementInputHandler::new(bounds, input_state), window)` then `compose_text(None, "にほ", Some(0..2), cx)` writes the preedit and `"日本"` commits it; the value observed through `InputState::value` is correct at both steps. What this does **not** prove is the OS candidate window and focus routing to a native IME — gpui-kit's own testing guide says the same, and that check needs a real desktop session. | ~25 lines, and one caveat that stays in the "unmeasured" list. |
| AccessKit on a hand-drawn canvas | **no hole, and a fix is cheap.** A bare `canvas` contributes nothing to the tree. One `div().role(Role::Image).aria_label(..)` is found by `window.find_by_label`; the test asserts both directions. Giving each line its own node means one such `div` per line (a layout node), or `Element::a11y_synthetic_children` for a node without layout. | ~30 lines in the panel, no per-frame cost. |

Two findings fell out of this, and both are in the report's favour:

- the four short disqualifiers cost **one afternoon of test writing**, not a rewrite;
- `gpui-kit`'s test surface (`TestWindowExt`, `TestInput`, `TestQueryExt`, `TestSupportExt`) is
  shipped and documented, with a `TESTING.md` that says exactly what a test does not prove.

The one snag worth recording, because it ate an hour and is not the toolkit's fault: `use
gpui_kit::*` at the crate root puts GPUI's `#[test]` attribute in scope, so the expansion of
`#[gpui_kit::test]` re-invokes itself and the compiler reports a *recursion limit* rather than an
ambiguity. Importing `gpui_kit` items by name fixes it.

## The shell: a dock, a palette and a keymap file

`src/workspace.rs`. What came off the shelf:

| The screen | Where it comes from | Lines in the spike |
|---|---|---|
| Dock area, split, drag-to-redock, tab groups, persisted layout | `gpui_kit::component::dock`: `DockSkin::dock_area` + `DockArea::add_panel` + `dump`/`load` | ~40 |
| The document panel, as two tabs | one `DocPanel` implementing `gpui_base::dock::Panel` + `gpui_component::dock::Panel`, registered twice | ~30 of trait, ~60 of view |
| The palette, with filtering, `↑↓`, `enter`, `esc` | `gpui-kit` `Command` + `CommandState` (`init` binds the four keys itself) | ~20 |
| Commands | GPUI `actions!` + `.on_action(..)`, twelve unit structs | ~70 (handlers) |
| Shortcuts from a file | `.spike/keymap.json`, `KeyBinding::load` + a name→action match | ~40 |
| Layout persistence | `DockAreaState` is `Serialize`, so `serde_json` to `.spike/dock.json` | ~25 |

**It is tryable, not screenshotted.** Verified under `Xvfb` with `xdotool`, on the debug build —
that is GPUI's **X11** backend, chosen because it drives a throwaway display without touching the
session, and it tells us nothing about the Wayland path the app would ship on. The claims that
matter are therefore also asserted headlessly, in `src/shell_tests.rs`: `dump` → JSON → `load` →
`dump` reproduces the layout, with all three panels rebuilt from their names through the registry,
and no display server of any kind. Steps 1–5 below are the interactive pass:

1. launch: `Waveform` in the centre, `Structure` and `Marks` tabbed in the right dock
   (`shots/shell-dock-1440x900.png`);
2. drag the `Structure` tab from the right dock into the centre: it becomes a second tab next to
   `Waveform`, the right dock keeps `Marks`, and `dock.json` is rewritten with the panel in
   `center` and the split size resolved to pixels (`shots/shell-dragged-tab.png`);
3. relaunch: `dock layout: restored from crates/toolkit-spike-gpui/.spike/dock.json`, same
   arrangement;
4. `Commands` opens the palette, `↑↓`/`enter`/`esc` work, and typing filters
   (`shots/shell-palette.png`);
5. `t` — a binding read from the keymap **file** — switches the theme, which proves the file reaches
   `KeyBinding::load` and dispatches the `Action`.

That last point is the answer to the ticket's question about [#5](https://github.com/cbenz/transcribe-app/issues/5). **The settings file
survives in shape and changes in content.** The overrides file is still a file, still hand-editable,
still user-owned — but `KeyBinding::load` takes a `Box<dyn Action>`, so a JSON file naming
`spike::Fit` needs something on this side to turn that name into an action. GPUI's own keymap
loader does it against its action registry; a spike with twelve commands writes a `match`. Ticket
04's one command table does not disappear, it becomes the action enum plus that table. The win is
that the palette, the menu items and the keymap now all dispatch the *same* `Action`, which ticket
04 wanted and egui made the app build by hand.

## What is still unmeasured

Explanations of what the four disqualifier tests do *not* prove, then what needs a GPU or a human:

1. **Frame time with a real GPU**, at 1024×640 and 20 lines, while scrolling and while the playhead
   runs. The software-Vulkan numbers above cannot stand in. The spike now carries the counter this
   needs: the footer shows the last frame's geometry build, its paint, and the mean build time.
2. **The OS input method**, as opposed to composition: `TestInput` drives
   `replace_and_mark_text_in_range` directly, so a real `fcitx`/`ibus` session with the candidate
   window is still untested. Same for the native file dialog and the app menu.
3. **The debug-profile spin**: is it the scene build, the present path, or the X11 loop? A release
   build does not show it, so it may never matter.
4. **A screen reader listening**: the tree carries a role and a name now, but no AT-SPI client has
   read it, and the per-line nodes the component inventory assumes are not built.
5. **A human on both builds for an hour.** The dock, the palette and the keymap are tryable and
   verified by driving them, but the author's own hands are the measurement [#14](https://github.com/cbenz/transcribe-app/issues/14) asks for.

## Verdict

The author's, and given: **gpui-kit**, recorded as ADR-0007. What this spike contributed to it: the
drawing model works and is not slower to build; the sharpest cost is text on a canvas; the sharpest
gain is the shell the kit already ships — a real dock, a palette and a keymap file in ~700 lines,
against 4,687 for the egui UI it would replace.

The first thing the real code needs is the guides themselves: `npx skills add longbridge/gpui-kit -g`,
named in the repo `AGENTS.md` with the crate version they must match, so no one starts a screen
without them. The delta between those guides and this spike is listed above, in
"What the Coding Guides change for the real app".
