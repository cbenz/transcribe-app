# Multi-line waveform view

Type: prototype
Status: resolved
Blocked by: —

## Question

What does the multi-line waveform look like, and how does it behave?

The author's reference is Audipo: the whole piece visible at once as stacked lines, using the
screen area the way a single scrolling line cannot. prototype the layout against a real hour
of audio:

- How a line break is chosen — fixed time per line, fixed number of bars per line, or
  aligned to the structures from the marker model.
- Zoom: does zooming change the line count, the time span, or both?
- Where the playhead, the markers, the loop boundaries and the selection live when the piece
  spans many lines.
- Whether the same view serves the fine work (loop a cell) and the overview.

## Progress

2026-11-19 — prototype built in `crates/waveform-prototype` and revised after a first hands-on
session. It runs on one real piece (Erroll Garner, *Like It Is*, 2:48) rather than an hour; the
target material is a piece up to about ten minutes, and MP3, OGG/Vorbis, FLAC, M4A/AAC, WAV and
AIFF open through a file dialog. Twelve screenshots are in `crates/waveform-prototype/shots/`, the
run instructions are in its `README.md`. Nothing is folded into real code yet: there is no
`crates/app` to fold it into, so the crate stays in the tree as throwaway-but-kept, like the
bench.

What the prototype shows, question by question:

- **How a line break is chosen.** Two breaks, selectable at runtime and named by the author:
  **Continuous** (a fixed span per line, anchored, whatever the music does; the Audipo model) and
  **break at part changes** (a new line whenever the chorus moves to another part, a long part
  wrapping). Part changes are the only break where the colour bands read as *form* at low zoom;
  Continuous puts the same boundaries at a different x on every line. They coexist in one
  setting: before anything is marked the structure is empty and Continuous is what remains;
  part-aligned lines take over as soon as occurrences tile the piece. The third break from the
  first build, "fixed bars per line", is dropped: it needs a tempo v1 does not have, and 132 bpm
  drifts against the music as soon as the tempo moves.
- **Zoom.** One scale in pixels per second, shared by every line: a line spans at most
  `canvas width / zoom`, and a short part leaves the rest of the row empty instead of being
  stretched. That was the correction after the first session: part-aligned lines must not run at
  their own zoom, or the same horizontal distance means a different duration from one row to the
  next. Zoom runs from the whole region in one line to 0.1 s per line, about a frame; `f` fits
  the whole piece to the window and lets the line height adapt, `z` zooms the selection or loop
  to one line, `ctrl+wheel` and pinch zoom, `alt+wheel` changes the line height.
- **Where the session lives across lines.** The playhead line is white and the whole row is
  highlighted; no triangle flag. Marks are drawn per line with their spans clipped. The selection
  (blue) and the loop (amber) are one band per line, boxed on four sides, with edges and handles
  **only at the real boundaries**, and the boundaries can be dragged. The rail on the right is a
  narrow resizable minimap of the whole region: dim part colours, a sparse waveform, loop,
  selection, playhead and the window on screen.
- **Fine work and overview.** The same view serves both: `z` puts the loop on one line, `i`
  isolates the selection or loop — the rest of the piece is treated as if it did not exist, marks
  and all, like narrowing in Emacs — and `i` again brings it back. Fit to screen with part-aligned
  lines only works if the line height adapts, otherwise the whole piece lands in a fifth of the
  window.
- **Waveform over spectrogram.** Agreed: the waveform is the primary view and has to stay
  snappy; the spectrogram is a later, separate concern and is out of this prototype.

Left for the author: pick the default line-break policy (my reading is part changes once a
structure exists, Continuous before that; bars are out of v1), confirm the zoom endpoints, and say
whether the multi-cursor idea below belongs in v1. The ticket stays claimed until that verdict.

- **The paint matrix.** Three looks crossed with the line-numbers gutter: *Wash* (tint behind
  the waveform, colour chip and name at the top of each band), *Blocks* (pure black, saturated
  blocks inset a few pixels apart with a relief edge, the parts as beads on a rail) and *Ribbon*
  (a saturated ribbon along the top of each part, waveform below). No look draws a rule at a line
  start or at a part change: the colour change is the boundary. Part names sit at the top of
  their band, in one font; the per-line timecodes and the line numbers were the noise the author
  pointed at, and only the line index survives, behind a checkbox. **Blocks is the default**; the
  other looks stay selectable as settings. A `Theme` selector offers System (the default), Light
  and Dark, each with its own palette so the waveform and the bands keep their contrast; Blocks
  stays a dark surface by design. The loop and selection are drawn as one shape across lines,
  with a step at the line boundary and no rule through the band. The right rail is 52 px by
  default, drawn from whole part bands and a continuous waveform silhouette, and it obeys the
  same wheel and `ctrl+wheel` controls as the canvas.

Recorded while using it, not built here:

- **Synchronised multi-cursors.** A primary cursor and derived cursors sharing one offset, like a
  code editor's multi-cursor, so several passages play together; raised from the prototype and
  carried to the v1 scope ticket.
- **Opus.** Symphonia 0.6 has no Opus decoder, so `.opus` files are the one common format the
  prototype cannot open. A decoder choice belongs to the spec.
- **Playback.** The prototype has no audio output, only a fake clock; hearing a looped cell is
  the next thing the waveform prototype would need to be judged as a work player.

## Comments

2026-11-19 — ninth round: inertia now moves on the notch and then glides, and when the piece
already fits the window the status says there is nothing to scroll (the likely reason it looked
dead after `Fit piece`); the selection release threshold drops to 5 ms and the drag anchor is the
press origin, so a short range is no longer swallowed by the drag threshold (the real floor is a
pixel at the current zoom, not a second); ctrl+wheel keeps the row under the pointer in place,
with the caveat that horizontal anchoring needs a horizontal pan the stacked model does not have;
zoom link defaults to time only. Twenty-three screenshots.

2026-11-19 — eighth round: preferences applied (instant scroll, dot marks, triangle playhead,
ctrl+wheel moving both zoom factors, GitHub themes, unified selection). Inertia was fixed to move
on the notch and then glide; the target is clamped every frame so scrolling cannot die after a
zoom. The playhead triangle and line overhang into the gap between blocks and the line starts at
the apex; the mark hairline starts under the disc and carries a white/dark bevel. `[` and `]` now
step between marks, playing starts at the selection when the playhead is outside it, and the
range look is a variable (fill, brackets, rounded, top bar). `Fit piece` moves both zoom factors;
`z` stays the detail fit. Twenty-three screenshots.

2026-11-19 — seventh round: the top bar grows a `PROTOTYPE VARIABLES` row, one switch per
question. Themes: System (with a `gsettings` fallback, which resolves light now where it used to
fall back to dark), GitHub dark and light, Catppuccin Mocha and Latte. Scroll: instant, smooth or
inertia, so the artificial easing can be compared with a velocity model that reverses at once.
Zoom link: ctrl+wheel moves the time zoom alone, both factors together, or both with the height
on a square root. Playhead: line, downward triangle or chevron. Marks: halo, notch or disc; the
block bevel lines are gone, they read as stray lines. Selection/loop: separate or unified; unified
is the default and turns the selection amber. The app opens fitted, so `Fit to screen` and the
opening view finally agree. The band outline is built from segments and no longer draws a
diagonal when the band jumps from the right of one block to the left of the next. Twenty-one
screenshots.

2026-11-19 — sixth round: `Fit to screen` changes the time zoom only, the line height is left to
the user; the right rail is a fixed-width minimap (52 px, no runtime resizing, no margin around
the thumb) that behaves like a scrollbar — a click beside the thumb pages, dragging the thumb
scrolls, and it no longer seeks; the selection, the loop and the playhead stop at the block's
vertical extent instead of overhanging the row; the waveform is muted and clipped to the coloured
blocks; marks get a grey casing for relief; a press is tested at the press origin, so grabbing a
mark or an edge no longer turns into a new selection; clicking the empty part of a row goes to the
line start; the vertical scroll is eased instead of jumping a notch at a time; the light-theme
playhead is indigo, not black; `Waveform canvas` entered the glossary. Sorbet is the default part
palette. Seventeen screenshots.

2026-11-19 — fifth round: line numbers are off by default (the author sees no point in them, the
gutter stays behind a checkbox); the part palette is now about A, B, C, D with a demo form that
also carries an Intro and an Outro, shorter sections on short pieces so a three-minute take shows
all of them; four sets to compare (Muted, Sorbet, Mineral, Signal), all pastel except Signal, and
none with the warning orange. In every set Intro and Outro are neutral and a step behind, and
Ignored recedes further: dimmer block, waveform under a veil of the surface colour. Seventeen
screenshots, the palette sets included.

2026-11-19 — fourth round: the light theme now reaches the work area (Blocks paints on the
theme's surface, black in dark mode and white in light, instead of a fixed black canvas); the
mouse wheel scrolls the stack again (the offset was snapped to whole lines, so a notch smaller
than a line floored back to the same place, the offset is continuous now); the zoom and line
height sliders are restyled with the palette because egui's stock light slider is faint on a
custom panel; four part-colour sets to compare (Cool, Natural, Contrast, Muted), none with the
orange that read as a warning. Sixteen screenshots, palette sets included.

2026-11-19 — third round: a theme variant (System default, Light, Dark) with a per-theme palette;
Blocks kept as the default, the other looks left as settings; loop and selection drawn as one
outline across lines instead of a rule per line; the rail made to answer wheel and `ctrl+wheel`,
its horizontal striping traced to painting part colours row by row and fixed with whole bands and
a continuous waveform; the main waveform redrawn as a filled silhouette (two columns per pixel,
one colour) instead of a two-tone set of lines; part colours and contrast checked in both themes.
Twelve screenshots cover the matrix and the themes.

2026-11-19 — second round of notes from the author: "Fixed time per line" renamed **Continuous**;
"fixed bars per line" dropped, the author sees no use for it and v1 has no tempo; no thick vertical
rules at line starts or part changes, the colour change is the signal; stronger colours; the white
half-triangle replaced by a highlight of the whole playhead row; part names at the top of their
band, one font, no timecode beside them; no per-line timecodes, the line number behind a checkbox;
three looks (Wash, Blocks, Ribbon) crossed with the gutter; the right rail halved (52 px) and its
waveform made sparser. The nine screenshots cover that matrix.

2026-11-19 — the author used the prototype and sent a batch of notes. Acted on in the same build:
left-button-only selection; part-aligned lines at one global zoom, ragged widths; the line break
selectable instead of three variants; zoom clamped between one line per region and 0.1 s, with
fit to screen and an adjustable line height replacing the compressed "overview" mode; playhead in
white to stop it reading as a second loop; loop, selection and isolate in a legend; selection
turned into a loop with `l`; draggable loop and selection edges; isolate; zoom to selection;
`ctrl+wheel` (it was read from the scroll delta, which egui zeroes when it turns it into a zoom);
text-editor arrow keys (`←/→` 1 s and 5 s, `↑/↓` same column); a fixed `[` on a loop whose
endpoint was before the playhead; marks no longer rounded to 0.1 s; help open on first run; the
rail made resizable and narrower, redrawn as a real minimap; opening audio from a dialog on a
2:48 piece instead of a generated hour.

Not acted on: the hour-long scenario is dropped as a target, the spectrogram stays out of scope,
multiple cursors are recorded above for the v1 scope ticket.

## Answer

2026-11-19 — the question is answered; the prototype in `crates/waveform-prototype` is the
primary source (23 screenshots, `--shots`). Target material is one piece up to about ten minutes,
not an hour: the test piece is Erroll Garner, *Like It Is*, 2:48.

**Shape.** The piece is drawn as a stack of lines filling the canvas. There is **one time scale
for every line**, `pixels per second`; a line holds at most `canvas width / zoom`, and a short
part leaves the rest of its row empty instead of stretching. Nothing has its own zoom. That
single scale is the correction that made the view readable: a fixed time grid and a part-aligned
grid then differ only in where they cut, and the same horizontal distance means the same duration
everywhere.

**Line break.** Two modes, chosen in the interface, never three variants of the prototype:

- **Break at part changes** is the default once the structure exists: a new line at each part
  change, a part longer than the zoom allows wrapping, a sliver opening the next line. It is the
  only break where the colour bands read as form at low zoom.
- **Continuous** (a fixed span anchored at the region start, whatever the music does) is what
  remains before anything is marked, and the fallback for a file with no structure.

The third break of the first build, **fixed bars per line**, is dropped: v1 has no tempo, and a
hand-set bpm drifts against the music as soon as the tempo moves.

**Zoom.** Two factors: `px per second` (the time zoom) and `px per line` (the line height). They
are independent, and the interface names them that way.

- The zoom runs from the whole region in one line to 0.1 s per line, about a frame.
- `Fit piece` puts the whole piece in the window and moves **both** factors: the time zoom so the
  widest line fills the canvas, the line height so the stack fills the window. `z` is the other
  intent, detail: it zooms the selection onto one line and leaves the line height alone. The app
  opens fitted.
- `ctrl+wheel` moves the time zoom only (the default the author kept); `Both` and the invented
  `Both gentle` stay as prototype options, not as spec. It anchors the **row under the pointer**.
  A horizontal anchor is impossible in this model: the x of an instant is fixed by its line start
  and the scale, and there is no horizontal pan. Wanting that anchor means wanting a horizontal
  offset, which is a new decision (see the map).
- Zooming changes both the span per line and the line count; the stack scrolls vertically.

**Where the session lives.** The playhead is white, on its line, with a triangle that protrudes
half the gap above the block and a line that starts at the triangle's apex, never above it; the
row is highlighted. Marks are drawn per line, clipped to it, with a casing so they read on a
saturated block; a span crossing a line continues on the next. Loop and selection are **one
range** by default (Unified): amber, `l` arms looping over it, `c` clears it, `[` and `]` step
between marks, `n` and `p` between part changes. `Separate` (a blue selection plus an amber loop)
remains a prototype option. A selection can be as short as a pixel at the current zoom; the
release threshold is 5 ms, so a frame is reachable once zoomed in. Playing starts at the selection
when the playhead is outside it. Isolating (`i`) narrows the view to the selection, marks kept.

The range is one shape across lines: an outline built from segments (top, bottom, ends, and at
each line boundary only where one row covers and the other does not), so no diagonal appears when
the band jumps from the right of one block to the left of the next. `Brackets` is the default
look; `Fill`, `Rounded` and `Top bar` are settings. Ranges, playhead and waveform are clipped to
the block's vertical extent, and the waveform is clipped to the coloured blocks.

**Paint.** `Blocks` is the default look: black surface in the dark theme, white in the light one,
saturated part blocks a few pixels apart, labels at the top of each band, no rule at a line start
or a part change (the colour change is the boundary). `Wash` and `Ribbon` stay as settings.
`Sorbet` is the default part palette; `Muted`, `Mineral` and `Signal` are settings; `Intro` and
`Outro` are neutral greys a step behind the musical hues, and `Ignored` recedes further (dimmer
block, waveform under a veil of the surface). Themes: GitHub dark and light (System follows the
desktop and uses them), Catppuccin Mocha and Latte as alternatives. Line numbers are off by
default; there are no per-line timecodes.

**Minimap.** The right rail is a fixed-width minimap (52 px, width as a setting later, never a
runtime drag handle): whole part-colour bands, a continuous muted waveform, the loop, the
selection, the playhead, and a full-width thumb for the window. It behaves like a scrollbar — a
click beside the thumb pages, dragging the thumb scrolls — and does not seek. The name is
**minimap**.

**Scrolling.** `Inertia` is the default; `Instant` and `Smooth` stay as options. Inertia moves on
the notch, then glides on a velocity with friction so a notch the other way reverses at once.
The wheel is read from the raw `MouseWheel` events rather than egui's smoothed delta, so each
model owns its own smoothing and `Instant` is instant. When the piece already fits the window
there is nothing to scroll; a live readout in the top bar's third row shows `scroll 120/480` or
`scroll · fits`, rather than a status message that can go stale. The three models are covered by
headless tests that drive the real frame with synthetic wheel events.

**Mark editing** (further in [ticket 16](16-prototype-mark-editing.md)): an active layer chosen by
clicking its name, `m` at the playhead, `alt`+click under the pointer, drag to move, `delete` to
remove, `ctrl+z` to undo, one undo step per drag opened on the first real move. A press is tested
at the press origin, so grabbing a mark or an edge does not become a new selection; marks win over
the waveform, edges over the waveform. Clicking the empty part of a row goes to the start of the
line.

**What to keep, and what dies with the crate.** Keep as decisions: the single global time scale
and the ragged rows; the two line breaks and the fallback rule; the two zoom factors and the two
fit intents; pointer-anchored vertical zoom; the unified range and the segment-built outline; the
part roles (musical hues, neutral intro/outro, veiled ignored); the part-palette and theme sets as
user settings; the minimap as a scrollbar. No code is promoted: the answers are rewritten in
`crates/app` when it exists. The rest of the prototype (scripted screenshots, the `PROTOTYPE
VARIABLES` row, the abandoned looks and palettes) is thrown away.

Carried elsewhere: playback in the prototype is a fake clock (it says so in the help) — hearing a
looped cell belongs to the app; the spectrogram is out of scope; Opus decoding and synchronised
multi-cursors are in the map's fog.
