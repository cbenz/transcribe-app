# Choose the GUI toolkit by prototype

Type: prototype
Status: resolved
Blocked by: —

## Question

`crates/app` does not exist yet; whatever it is built on decides the drawing model, the
command surface and the way every later ticket is written. [Ticket 02](02-research-rust-gui-toolkits.md)
answered it on paper with eframe/egui, and the answer is now partly stale: one of its four
grounds for ruling GPUI out (no Android) has been dropped by the author, and two others were
about facts that have moved. Which toolkit should the app be built on — decided by building the
same screen twice, not by reading.

## What changed since ticket 02

The four reasons ticket 02 gave for ruling GPUI out, re-checked on 2026-11-23:

| Ticket 02 said | Today |
|---|---|
| no Android target | still true upstream, and moot: the author will use native Android if it ever matters |
| `paint_path` fills, no stroke width | **expired**. `PathStyle::Stroke(StrokeOptions)`, `PathBuilder::stroke(width)`, dash arrays, and a fill can take a linear gradient |
| the crates.io release trails the repo by a year | half true: `gpui` on crates.io is still 0.2.2 (2025-10-22), but the live line ships as `gpui-pre` 0.3.14 (snapshot of `zed@f126950`, 2026-11), published by Longbridge, and `gpui-kit` pins the matching set for you |
| "the best way to learn these APIs is to read the Zed source code" | still the README's line, but `canvas` + `PathBuilder` + `paint_quad` now have a `custom_drawing` guide and a `canvas` example on docs.rs |

Two other facts, not reasons but weight:

- **Apps.** `awesome-gpui` lists 96 applications, 32 libraries. Not just Zed: DBDelve 2.1k,
  Navop 2.2k, GitComet 1.1k, Eleven 1k, gpui-component 21.3k stars. The list is honest enough to
  show the failure mode too (Codux, 471 stars, archived; hunk, archived).
- **`gpui-kit`** (Longbridge, Apache-2.0, 0.11.0) is not a widget set bolted on: 75+ components
  with AccessKit wired into the interaction layer, a Dock layout, a Command palette, a DataTable,
  a Chart, headless UI integration tests, and an `llms.txt`. The shell this app needs — panel,
  palette, tabs, top bar — is largely off the shelf there.

## Considered and closed: BUI

[BUI](https://github.com/ppmpreetham/BUI) (`blenderui` 0.5.1 on crates.io) is Blender's UI
decoupled from Blender: a C core that owns layout, input and widget drawing, with a Rust
front-end offering `rsx!` markup, HTML elements and CSS classes, plus gpui-style builders. It
draws on the CPU or on an opt-in GPU renderer (Direct3D 11, OpenGL 3.3), has canvas items with
your own GLSL effect, an Android host, and damage rendering — an idle window costs 0% CPU, which
is exactly the property an audio app wants when it is not playing.

It is closed here on four grounds its own README states:

- **No accessibility at all** — it does not talk to UI Automation, AT-SPI or NSAccessibility, so a
  screen reader sees nothing. "Accessibility is planned." egui has it today.
- **Input methods on Windows only**, and no OpenType shaping. On Linux, every label edit would be
  engineered around the absence.
- **It looks like Blender and nothing else** — Blender themes only, no OS theme, accent or font.
  That contradicts the `Theme` setting [ticket 08](08-prototype-multi-line-waveform.md) already
  decided (System, GitHub, Catppuccin, following the desktop).
- **GPL-3.0-or-later** while this workspace is MIT: the whole app would ship GPL. Acceptable in
  principle — [the map](../map.md) already accepts GPL for a time-stretch engine — but it is a
  distribution decision that would have to be taken first, and nothing here forces it.

On top of that it is three months old, single-author, a C/C++ core behind an FFI boundary, and
its Rust crate is three weeks old with six releases. One thing is worth keeping: the design
property. **An idle window should cost nothing** becomes a criterion in the measurements below,
for both remaining candidates.

Against that, egui is the incumbent and has already carried a 4,620-line prototype through
twenty-plus author-visible rounds in one day (`crates/waveform-prototype`). That is the bar.

## Scope: the same screen, twice

Build a throwaway `crates/toolkit-spike-gpui` (register it in `AGENTS.md`'s Prototypes section
alongside the other two) against the answer of [ticket 08](08-prototype-multi-line-waveform.md),
and compare it with what `crates/waveform-prototype` already does. Reuse, unchanged,
`layout.rs`, `model.rs` and `peaks.rs` — about 950 lines that know nothing about a toolkit. Port
only what the comparison needs; this is not a rewrite of the workspace.

**Idiomatically, not one-to-one.** Each arm is written the way the toolkit's own authors would
write it, with its own composition primitives and its own vocabulary. The shared part is the
domain, the behaviour and the screenshots — never the shape of the UI code. Concretely:

- the egui arm stays a `frame(ctx, state)` function that rebuilds the view from state;
- the GPUI arm is an `Entity` implementing `Render`, painting through `canvas` prepaint/paint,
  and using `gpui-kit` components for the shell instead of hand-building it;
- nothing is transliterated call for call. A transliterated GPUI arm would be both the worst code
  and the worst evidence; where a primitive has no counterpart, the arm says so and rebuilds the
  behaviour another way, or reports it as a gap — that is a finding, not a failure;
- the same rule applies inside the egui arm to anything the prototype did by hand for lack of a
  widget: say why.

The comparison is on behaviour, frames and rounds, plus one judgement: would a maintainer of that
toolkit recognise the code as its own?

1. **The canvas.** Blocks look, filled waveform silhouette (two columns per pixel, one colour),
   part bands and labels, beads with a casing, white playhead with its triangle, the unified
   amber range drawn as a segment-built outline with handles only at the real boundaries, the
   52 px minimap. Both window sizes that matter: 1440×900 and 1024×640.
2. **The three input models.** Raw wheel events feeding `Instant` / `Smooth` / `Inertia`;
   `ctrl+wheel` zoom anchored on the row under the pointer; `alt+wheel` line height. GPUI's
   `on_scroll_wheel` carries per-axis deltas and a touch phase — confirm it is enough to build
   the same three models rather than egui's smoothed delta.
3. **The shell, only as far as it tests something.** Top bar with the `PROTOTYPE VARIABLES`
   row, the command palette with a filtered list and `↑↓`/`enter`, the document Panel with its
   two tabs. Use `gpui-kit` here and say what it saved.
4. **The harness.** The pure functions keep their unit tests. Add one driven test (a wheel event
   moves the scroll offset), one screenshot, and report what each cost.

Not in scope: Android, iOS, spectrogram, audio output, a project file, undo, the paint matrix
beyond Blocks, anything from ticket 09 that is not the panel.

## What to judge

Named questions, each with a verdict and its evidence. A verdict is a sentence the author can
act on, not a ranking.

- **Drawing.** Frame time on the stack at 20 lines and at 0.1 s/line, at 1024×640. Where the
  cost sits — tessellation, uploads, layout — and whether the filled silhouette can be a few
  `Path`s or has to be one quad-column per pixel.
- **Idle cost.** The window open, nothing playing, nothing moving: what a second of idleness
  costs in CPU and wake-ups. It is what BUI sold, egui gets for free by repainting only on input,
  and the one a GPU-driven toolkit has to earn.
- **The retained model.** The prototype's whole point was that the view is a pure function of
  `(peaks, viewport, playhead, marks, session)`. Does that survive `Entity` + `Render` +
  `cx.notify()`, or does change notification leak into the drawing code? What does a running
  playhead cost per frame when nothing else changes?
- **Text and shortcuts.** IME and text input in the palette (cosmic-text against a hand-drawn
  canvas). Then the one that reopens a decision: GPUI's `Action` + keymap JSON is close to what
  [ticket 04](04-grilling-commands-shortcuts-undo.md) settled — one command table, shortcuts
  remapped from the interface, a settings file holding overrides only — and close enough to be
  a trap. Say whether that file survives, or whether the settings file becomes a GPUI keymap.
- **Tests.** Can a wheel test be driven headlessly as cheaply as `egui::Context::run_ui` does
  it? Does a screenshot need a real GPU, a window, Xvfb? (The egui prototype needs Xvfb for
  `--shots`; the question is whether GPUI is better or worse.)
- **A hand-drawn canvas and a screen reader.** What AccessKit gets from a waveform-shaped
  `canvas`, and what it would take to give the stack a role and a name per line.
- **Build weight.** Cold compile of the spike, size of the dependency tree, the wayland/x11
  features, and what being pinned to a Longbridge-published snapshot of Zed's gpui implies for
  upgrading — against egui's "breaking every minor release", which is at least a version number
  you own.
- **Agent fit, measured.** How many rounds each toolkit took to reach the same screen, and how
  many API lookups came back empty. The egui figure is known: the ticket 08 prototype went from
  nothing to Blocks in one day. The GPUI figure is what the spike reports.

## Assets

- Code: `crates/toolkit-spike-gpui` on branch `cbenz/gui-toolkit-spike`, worktree
  `/home/cbenz/orca/workspaces/transcribe-app/gui-toolkit-spike`.
- Report with the measurement table: [`crates/toolkit-spike-gpui/REPORT.md`](../../../crates/toolkit-spike-gpui/REPORT.md).
- Screenshot of the Blocks look: `crates/toolkit-spike-gpui/shots/blocks.png`, and the shell:
  `shell-dock-1440x900.png`, `shell-dragged-tab.png`, `shell-palette.png` next to it, plus
  `headless-1024x640.png` written by the screenshot test.
- The four disqualifiers as tests: `crates/toolkit-spike-gpui/src/disqualifiers.rs`.
- The egui arm it is compared against: `crates/waveform-prototype`.

## Remaining before the verdict

Ordered by what decides it, not by cost. Cheap disqualifiers first, then the one lever that can
still flip the answer, then the measurement and the bookkeeping.

*2026-12-02 — items 1 and 2 are done: the four disqualifiers are tests that pass, the dock, the
palette and the keymap are ported and were driven under Xvfb with `xdotool` (drag a tab, redock it,
relaunch, find the layout). Item 4 is done too (`--scene-bench` in `crates/waveform-prototype`) and
the frame-time counter item 3 needs is in the spike's footer. What is left is the GPU run, the
author's hands, and the round count below.*

1. **Four short disqualifiers.** IME in `gpui-kit`'s `TextInput`; what AccessKit receives from a
   hand-drawn canvas and the cost to give each line a node (`div().role(..).aria_label(..)`, or
   `Element::a11y_synthetic_children`); a wheel event driven through `TestAppContext`; a
   `capture_screenshot`. Each is a hole that egui does not have.
2. **The shell, and it has to be *tryable*, not screenshotted.** A real `DockArea` with the
   document panel, its two tabs, a tab dragged out and redocked, a split resized and the layout
   persisted; the `Command` palette filtered with `↑↓`/`enter`; the keymap question below. This is
   the only part where GPUI has a structural advantage, so it is the only part that can flip the
   verdict. `egui`'s arm has a fixed `SidePanel`, not a dock: a working dock is a capability the
   switch would buy.
3. **Frame time on a real GPU at 1024×640**, and the author's own hands on both builds. Xvfb gives
   lavapipe, not a measurement; `Xephyr` on the running session keeps DRI3, and the spike needs a
   frame-time counter before that run.
4. **Symmetry for the scene table.** `--scene-bench` in `crates/waveform-prototype`, so the
   "scene build ms" column has two sides instead of one.
5. **The round count and the empty API lookups**, written into `REPORT.md`: first condition of
   the bar. Not written yet; the session log is in this ticket's Comments.
6. **The verdict itself**, applied by the author.

## Bar to clear

egui keeps the decision unless the spike shows all of:

- the same screen in no more rounds than egui took, and
- a frame time the author can feel at 1024×640, not a benchmark win, and
- that the panel, palette and keymap from `gpui-kit` and GPUI pay for the pre-1.0 pin — this is
  the strongest argument for GPUI, because it is the half egui leaves to the app.

If the spike only draws faster and nothing else, the answer stays egui and this ticket writes
down why in one paragraph.

## Deliverable

- `crates/toolkit-spike-gpui`, throwaway but kept like the other two.
- **The component inventory** (below): the list the author asked for — every component of the
  app, whether it is out of the box or custom, and on which primitive. Filled for egui from
  `crates/waveform-prototype` (existing, so the cells are evidence, not intention) and for GPUI
  from the spike, then extended with the components only the spec will add (mark label editing,
  the panel's structure view, the palette's commands).
- A report next to it: the measurement table above filled in with numbers and round counts, the
  porting cost of `app.rs` and `workspace.rs` (4,620 lines today) as a percentage of what had to
  change, and an explicit list of what the domain code did not have to care about.
- The verdict recorded as **ADR-0007** — this decision constrains every ticket after it — and
  [ticket 02](02-research-rust-gui-toolkits.md) amended with a pointer, the way ADR-0004 amends
  0001.

## Deliverable: the component inventory

One row per component the app needs, so that the author can read the whole UI surface before
committing. `custom` means hand-drawn or hand-composed from primitives; `ootb` means the toolkit
or its ecosystem ships it. Where the prototype answered, the egui cell cites what it did.

| Component | egui | GPUI + gpui-kit |
|---|---|---|
| Waveform stack: line breaking, ragged rows, vertical scroll | custom (`app.rs`), scroll offset and the three inertia models hand-rolled over raw `MouseWheel` | custom (`view.rs`), same models over `on_scroll`, lines rebuilt in `prepaint` because the canvas width is only known there |
| Selection by drag | custom, `response.drag_started_by` + `locate` | custom, `on_mouse_down`/`move`/`up` + the view's own hit test over `lines`; headless test drags it, a headless shot shows the band |
| Waveform silhouette | custom, `Mesh` two columns per pixel | custom, `paint_quad` per column; counts ~40k primitives per frame |
| Part blocks, bands, labels | custom, `Painter` + `Text` | blocks custom (`paint_quad`); **labels are not a paint primitive**: `text_system().shape_line` + `TextRun` + `paint`, ~20 lines |
| Marks: beads, casing, labels | custom | custom |
| Playhead, triangle, row highlight | custom | custom; the triangle is a filled `Path`, which also proves strokes exist |
| Unified range: segment-built outline, drag handles, priority over waveform | custom | custom; bracket posts as quads in the spike, no drag handles |
| Minimap (52 px, acts as a scrollbar) | custom | custom; painted only, the thumb is a stroked `Path`, not draggable yet |
| Hover shared between canvas and panel | custom (one state, two painters) | custom, not built in the spike |
| Top bar and the variables row | ootb containers + custom layout | **ootb**: `gpui-kit` `Button`, `Switch`, `Slider`, ~40 lines of wiring |
| Sliders (zoom, line height) | ootb, but restyled by hand for the light theme | **ootb**: `gpui-kit` `Slider`, themed, but its state is an `Entity<SliderState>` plus a stored `Subscription` |
| Theme: System / GitHub / Catppuccin, per-theme palette | custom `Visuals` per theme | `gpui-kit` ships `Theme`/`ThemeColor`; the spike still carries a hand-rolled palette, so ootb is untested |
| Command palette: filter, `↑↓`, `enter`, over the canvas | custom, ~150 lines in `workspace.rs` | candidate **ootb** `gpui-kit` `Command`, not wired |
| Document panel: split, resize, two tabs | ootb `SidePanel`, tabs custom | candidate **ootb** `gpui-kit` `Dock` + tabs, not wired |
| Structure view: parts as buttons, chords, notes | custom composition of ootb buttons and labels | custom over kit `Button` |
| Marks list: layers, chips, `shown`/`only` | custom composition of ootb toggles | custom over kit `Switch` |
| Mark label text input, IME | ootb `TextEdit` | **ootb** `gpui-kit` `TextInput`; IME unverified |
| File dialog | ootb `rfd` | GPUI's `prompt_for_paths`; unverified |
| Native menu bar | none — drawn menus or the palette | GPUI's own app menu plus the kit's menu components; unverified |
| Shortcuts: one command table, overrides file, remap from the UI | custom table + custom settings file | GPUI `Action` + `Keymap` JSON is close to ticket 04; unverified |
| Tooltips, first-run help overlay, status readout | ootb tooltip + custom overlay | kit tooltip + custom overlay; unverified |
| Headless tests driving real input | `egui::Context::run_ui`, no dependency | `TestAppContext` / `VisualTestAppContext` exist; unverified |
| Screenshots for the paint matrix | `--shots`, PPM, needs Xvfb | `HeadlessAppContext::capture_screenshot`; unverified |

The GPUI column is a finding of the spike, not a plan. A cell that stays `custom` on both sides
is a component the app owns either way; a cell that flips to `ootb` is what the switch would buy,
and the count of those cells is what has to justify the pre-1.0 pin.

Filled 2026-11-25 from `crates/toolkit-spike-gpui`: five shell components flip to `ootb` (top bar
controls, sliders, palette, panel with tabs, text input) and one canvas component goes the other
way — a part name on a band is `painter.text` in egui and twenty lines of text shaping in GPUI.
The measurements behind the table are in
[crates/toolkit-spike-gpui/REPORT.md](../../../crates/toolkit-spike-gpui/REPORT.md).

## Progress

2026-11-25 — the author's emphasis, recorded here so the next session does not lose it: the
**dockable panel is a requirement of the app**, not a nice-to-have, so the shell port must be
launchable and pokeable — drag a tab, drop it, resize a split, relaunch and find the layout —
rather than captured. A screenshot would not answer the question the shell is there to answer.

2026-11-25 — the GPUI arm exists: `crates/toolkit-spike-gpui`, a throwaway crate that draws the
ticket 08 stack in GPUI with `gpui-kit` and reports in `REPORT.md`. It covers the canvas and the
wheel (Blocks, silhouette, marks, playhead, unified range, minimap, one global time scale, both
line breaks, three wheel models, `ctrl+wheel` anchored on the row, `alt+wheel`), not the shell.
`layout.rs` and `peaks.rs` are included from the prototype with `#[path]`; `model.rs` is a copy
with one changed import because it names `egui::Color32`, and a test keeps the copy honest.

What the comparison already shows: building the GPUI arm is not slower than the egui one (544
crates, 13m25s cold release build against 213 crates and 17m11s); the scene is 0.6–1.4 ms of a
16 ms frame at ~40k primitives; both idle at 0.0 % CPU in release; a debug GPUI window burns a
core painting nothing. The sharpest cost found is text on a canvas — `painter.text` in egui
against `shape_line` + `TextRun` + `paint` in GPUI — and the sharpest gain is the kit's shell
components, five of which flip from `custom` to `ootb` in the inventory above.

Still open before the verdict: frame time on a real GPU, IME, AccessKit on a hand-drawn stack, the
panel and palette ported from `gpui-kit`, the headless-test and screenshot harnesses, and the
same scene-build measurement on the egui side. The ticket stays claimed.

## Answer

**The app is built on gpui-kit** — GPUI, plus `gpui-base` and `gpui-component`. Recorded in
[ADR-0007](../../../docs/adr/0007-the-app-is-built-on-gpui-kit.md). The evidence is
[`crates/toolkit-spike-gpui/REPORT.md`](../../../crates/toolkit-spike-gpui/REPORT.md), and both
prototypes stay in the repo as references.

What carried it: the shell is shipped rather than written (dock, palette, keymap file in ~700
lines against 4,687 for the egui arm), the drawing model holds (30–83 primitives per frame,
1.5–3.6 ms of geometry build), and the four disqualifiers from ticket 02 are now green tests —
wheel, IME, headless screenshot, AccessKit — joined by drag-to-select and the dock's layout
round-trip.

What the verdict was taken without, and therefore what ADR-0007 records as unmeasured: frame time
on a real GPU under the author's Wayland session, and the author's own hour on both builds.

What it leaves open: the shortcuts file contradicts ADR-0003 once the file holds every binding —
[new ticket 22](22-grilling-shortcuts-file.md); and the kit version `crates/app` starts on (this
spike is 0.11, the guides on `main` track 0.12) belongs to the ticket that creates the crate.

## Comments
- **2026-12-03** — Verdict given by the author: **gpui-kit**. Before any real screen, install the
  harness the kit ships: `npx skills add longbridge/gpui-kit -g` (the Coding Guides and the Design
  Guides, installed globally like the author's other skills), named in the repo `AGENTS.md` with the
  crate version they must match, so a newcomer meets it before writing UI. `REPORT.md` gained the delta
  between those guides and the spike: tokens before literals, feature crates over role-named
  files, layout out of `prepaint`, handler naming, per-screen accessibility, tests by layer.


2026-11-25 — renumbered from 18 to 21: main grew a second `18-prototype-audition-engines-and-pitch`
while this ticket sat claimed on its branch, and the ADR the verdict was promised as, 0005, had
been taken by the engine decision. The verdict becomes **ADR-0007**.


2026-11-25 — the spike is committed on `cbenz/gui-toolkit-spike` under `crates/toolkit-spike-gpui`
with `REPORT.md` next to the code. No verdict: the bar in the ticket is the author's to apply.

2026-11-25 — the author looked at the first build and it was not good enough to judge: it drew the
synthetic signal instead of the piece, used the `Muted` palette instead of the ticket 08 `Sorbet`,
painted its chrome with a hand-rolled palette instead of `gpui-kit`'s theme, and drew one quad per
waveform column — 36,000 primitives a frame, which is why scrolling crawled. All four fixed: the
default recording is the prototype's own, the palette cycles with `p`, the chrome reads
`cx.theme()`, and the waveform is one filled `Path` for the whole stack (30–83 primitives,
1.3–3.4 ms of build), with `Peaks::range` per column instead of an aliasing point sample. The
measurement table in `REPORT.md` is updated; the finding stands that the per-frame rebuild, not
the toolkit, is what a real app has to cache.

2026-12-02 — the four disqualifiers and the shell, both closed. `src/disqualifiers.rs` answers each
one with a test rather than a claim (wheel through `dispatch_event`, `capture_screenshot` offscreen,
`TestInput::compose_text`, `role`+`aria_label` on a canvas), and `src/workspace.rs` ports the shell:
a real `DockArea` with `Structure`/`Marks` tabbed beside the `Waveform` centre, the layout dumped to
`.spike/dock.json`, `gpui-kit`'s `Command` palette, and twelve `Action`s bound
from `.spike/keymap.json`. Driven under Xvfb with `xdotool`: the `Structure` tab was
dragged out of the right dock into the centre, the JSON followed, and a relaunch restored it;
`t`, read from the keymap file, switched the theme. Screenshots in `crates/toolkit-spike-gpui/shots`.

Caveat recorded, because it matters for the verdict: that run exercised GPUI's **X11** backend
under `Xvfb`, not Wayland. The layout claim is now also a headless test (`src/shell_tests.rs`:
dump → JSON → load → dump reproduces the layout, no display server), and the spike's README
carries the Wayland recipe for the GPU run (`swaymsg` + `grim` to capture, `SPIKE_REPORT=1` for
the frame counter). The real frame time must come from a session, not from Xvfb's lavapipe.

What that answers about ticket 04: the settings file survives as a file, but `KeyBinding::load`
takes a `Box<dyn Action>`, so a JSON of names needs a name→action table on this side. One command
table does not disappear; it becomes the action enum. The gain is that palette, menu and keymap
dispatch the same `Action`.

Also done: `--scene-bench` in `crates/waveform-prototype`, so the scene table has two sides
(1.5–2.8 ms per headless egui pass, ~29k shapes, against 1.3–3.4 ms of GPUI geometry build at 30–83
primitives; the report says why those are not the same operation), and the frame-time counter the
GPU run needs, printed in the spike's footer.

Rounds to the shell, for the "agent fit" bar: about forty tool calls, two compile-error rounds and
one wrong turn — a `use gpui_kit::*` at the crate root makes `#[gpui_kit::test]` expand into itself
and the compiler reports a recursion limit instead of an ambiguity. Empty API lookups: none against
the crate; the docs.rs guide on custom drawing still does not mention text, which the earlier
session recorded.

Still open: the real-GPU frame time at 1024×640, the author's hands on both builds, the OS-IME
check, a screen reader actually listening, and the verdict as ADR-0007.
