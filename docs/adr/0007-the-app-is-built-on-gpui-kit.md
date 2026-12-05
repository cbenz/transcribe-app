# The app is built on gpui-kit

The app is a free desktop application for Windows, macOS and Linux; [ticket
02](../../.scratch/transcribe-app-v1/issues/02-research-rust-gui-toolkits.md) answered the toolkit
question on paper in favour of eframe/egui, and [ticket
21](../../.scratch/transcribe-app-v1/issues/21-prototype-choose-the-gui-toolkit.md) reopened it
because three of its four grounds had expired. The screen of [tickets
08](../../.scratch/transcribe-app-v1/issues/08-prototype-multi-line-waveform.md) and
[09](../../.scratch/transcribe-app-v1/issues/09-prototype-workspace-layout.md) was therefore built
twice: `crates/waveform-prototype` in egui, `crates/toolkit-spike-gpui` on `gpui-kit`. The author
weighed both and chose **gpui-kit** — GPUI, plus `gpui-base` for behaviour and `gpui-component`
for the styled system.

Three things decided it, in this order:

**The shell is shipped, not written.** The workspace needs a resizable document panel with tabs, a
command palette, and a keymap that is remappable from a file. `gpui-kit` hands all three over —
`DockArea` with drag-to-redock and a serialisable layout, `CommandState` with filtering and
keyboard navigation, `KeyBinding::load` — for about 700 lines of glue. The egui arm took 4,687
lines to reach the same screen and owns every one of them.

**The drawing model holds.** The multi-line stack is one filled `Path` per line plus rounded quads
for the part blocks: 30–83 primitives per frame, 1.5–3.6 ms to rebuild the geometry, against
~29,000 shapes and 1.6–3.6 ms for the egui arm. The two measurements are not the same operation
(one is geometry build, the other includes layout and tessellation), so they are quoted as ranges
and not as a ranking. What they show is that a per-frame rebuild is viable on both, which was the
open question.

**The input paths egui gets for free are answered.** The four disqualifiers that ruled GPUI out in
ticket 02 are now tests: wheel events driven headlessly, an IME composition reaching a
`gpui-kit` input, a screenshot taken with no window on screen, and AccessKit reached from a
hand-drawn surface only when it is told to expose one. Drag-to-select, click-to-seek and the dock's
layout round-trip joined them.

The cost accepted with this choice: the guides are normative and external — the Coding Guides and
the Design Guides ship as agent skills rather than in the crate, so the repo names them in
`AGENTS.md` with the crate version they must match. Text on a canvas is the sharpest individual
gap: `painter.text` in egui against `shape_line` + `TextRun` + `paint` here.

What this does not settle, and what the ADR deliberately leaves alone:

- **The shortcuts file.** ADR-0003 has shortcuts in a user settings file holding overrides only.
  `KeyBinding::load` takes a JSON of action names, so the spike wrote a file holding *every*
  binding and matched names to actions in code. Two models are now possible and they differ in
  what a user's file means across versions; [ticket
  22](../../.scratch/transcribe-app-v1/issues/22-grilling-shortcuts-file.md) decides it.
- **The kit version.** This spike was written against `gpui-kit` 0.11 and the guides on `main`
  track 0.12. `crates/app` starts on one of them, and that choice belongs to the ticket that
  creates it.
- **What was never measured.** Frame time on a real GPU under the author's Wayland session, and the
  author's hour of hands-on use. The verdict was given without them; the numbers in
  `crates/toolkit-spike-gpui/REPORT.md` are the headless and offscreen ones.

The egui prototype stays in the repo and keeps its role: it is the reference for what the screen
should look like and behave like, and `layout.rs`, `peaks.rs` and `model.rs` are shared from it so
the two arms cannot drift. No code is promoted from either prototype — `crates/app` is written
against the guides, not copied from the spike.
