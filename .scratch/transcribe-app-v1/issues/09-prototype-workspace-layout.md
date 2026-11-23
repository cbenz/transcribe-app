# Workspace layout

Type: prototype
Status: resolved
Blocked by: —

## Question

How is the workspace arranged — tracks stacked, or separate "ateliers"?

The author imagines something close to a video editor: an "atelier balisage" for marking, and
later an "atelier transcription" for entering notes, with structure/chord tracks, waveform,
spectrum and audio stacked as tracks, each with mute/solo.

Prototype two or three arrangements and choose on what the work actually needs:

- Which tracks exist in v1 and what each one shows horizontally aligned with the others.
- Whether the ateliers are modes (switching re-lays out the workspace) or just panels.
- Where the keyboard-and-command surface lives when the goal is repeated fine listening.
- Which arrangement survives a 13-inch screen, since the multi-line waveform wants height.

## Progress

2026-11-20 — a first pass built inside `crates/waveform-prototype` (same crate as ticket 08 and
ticket 16, no second app), then revised on the author's notes. A `WORKSPACE` row in the top bar
holds the switches; everything else in the crate still describes what ticket 08 left.

**Two views of one canvas, not arrangements.** `Fit piece` is the ticket 08 stack. `Mono-line` is
one line with a free horizontal window (wheel pans, `ctrl+wheel` zooms around the pointer, the
window follows the playhead). Mono-line is the same canvas, and the only thing it adds over a
maximal line height is the horizontal offset the stacked model does not have — which is the map's
open question. The first build's third arrangement, "track strips" (tracks above a single line,
with a header column), was dropped: it was mono-line plus the horizontal pan, not a workspace of
its own.

**Tracks are rows inside each line.** A chord row above the waveform and a spectrum row below it,
in every line. There is no separate track area and no header column: a strip above a stacked
canvas cannot stay aligned with it. A marks lane per layer was built and dropped as redundant —
a mark is already a bead on the waveform at its timecode.

**The document is a panel.** `off` / `right` (fixed 380 px) / `bottom` (fixed 240 px), `alt`+`1 2 3`.
It holds the written form: one block per part — name, length of one pass, pass count — the part's
chords at their timecodes and its notes; the execution order sits in the margin, one clickable
entry per pass. Clicking a chord or a note seeks to that offset in the pass nearest the playhead.
The atelier version built first (a mode that replaces the canvas, with a minibuffer) was dropped:
the author wants a split on the right, and a permanent text field also swallowed the canvas keys.

**The chords belong to the part.** `Part` carries `chords: Vec<Chord { offset, label }>` and a
nominal length, so two passes of A share their chords and their length, and attacks are free
(3.4 s, 4.1 s, 6.9 s) because v1 has no tempo or bar to snap to. Notes follow the same rule.

Seven screenshots (24 to 30) are in `crates/waveform-prototype/shots/`; switches, keys and findings
are in its `README.md`. Tests cover the palette filter, the shared chords and lengths of two passes,
the free attacks, and the notes' part anchors. `--shots` needs `Xvfb` + `env -u WAYLAND_DISPLAY` to
keep the focus (the image list says how).

Left for the author:

- Does mono-line earn its keep? It only exists if v1 accepts a horizontal offset, and that also
  means a scrollbar or a follow rule for a long piece. Otherwise `Fit piece` is the only view.
- Chords row above every line: accepted.
- Is the document the place to enter notes, or only to read them? Nothing is editable in this pass.

Settled since: the spectrum row (dropped), the order margin (dropped), the fixed panel width
(it resizes), the panel as a mode (it is a split), the part counts in the header (dropped).

Second round, after the author used it:

- The fake spectrum row is gone. It was a piano-roll-shaped noise, not a spectrum, and it took 40%
  of every line to earn nothing. Reading notes on a segment, a part or from a mark — and whether a
  score can live in a strip under the waveform or only on zoom — is not this ticket; the map's
  spectrogram and note-entry fog holds it.
- Mono-line pans on both wheel axes: a mouse's vertical notch and a touchpad's two-finger pan move
  the one axis, which is what the device makes people expect.
- The panel resizes (drag its edge) and carries two views: `structure` (the written form, square
  chips, chords as buttons with no timecode in the label, the play order in the margin) and
  `markers` (one block per layer, round chips, marks as buttons with timecodes — reading only,
  the gestures stay in ticket 16).
- A resizable panel and its content fight: a shared panel id restored the other side's rect, and a
  scroll area asking for all the width grew the panel to the window and left the canvas at zero
  width. One id per side, and content bounded by allocated columns, is the fix.

Still open: does mono-line earn its keep without a decided horizontal offset (and then a scrollbar
or a follow rule for a long piece)? Is the order margin worth its 84 px? Does the panel need a
default width larger than 380 px?

Third round, after a second session:

- The chord row is now the top of the part's card: the band colour runs up behind it and the
  label sits on its own chip. The hairline under the chords made them read as detached.
- The panel lost its `ORDER` margin (redundant with the blocks) and its title row: two tabs at
  the top left say which view it is.
- A part header is a button (square chip, name, seeks to the nearest occurrence of that part);
  the length in seconds and the occurrence count are gone — the word "passe" was mine, the
  glossary word is *occurrence*, and a chart does not need either number.
- Chord buttons got room above and below and less on the sides; no timecode in the label.
- The markers view lists **one mark per line**, timecode and label, with a `shown`/`hidden` switch
  and an `only` per layer (hide the others without changing their switches).
- Marks draw their label on the canvas beside the bead, and `part colours` mutes every part to
  one neutral so the marks are what stands out.

What is *not* this ticket, and where it went: entering a mark's label or a tag is a mark editing
gesture, recorded in ticket 16; tags themselves stay in the map's phrase-tag fog.

Fourth round:

- Resizing the panel or the window re-fits the piece: the canvas width changing now refits instead
  of hiding a line's worth of music.
- Hover is one state for the whole window: hovering a chord, a part or a mark lights it in the
  panel *and* on the canvas. The chip of a part sits inside its button, so the highlight wraps the
  colour with the name.
- A hidden list of marks stays listed, greyed out and not clickable, so the panel does not jump
  when a switch is flipped.
- Wording follows the glossary: `mark`, never `marker`, in the interface and the code (`DocView`,
  `marks_view`, the shot names).

## Answer

2026-11-22 — the question is answered; `crates/waveform-prototype` is the primary source
(thirty screenshots, `--shots`), and nothing is promoted: the answers are rewritten in
`crates/app` when it exists.

**One canvas, one view.** The piece is the stacked-line canvas of ticket 08, and that is the only
view. A mono-line view with a free horizontal window was built, used, and dropped: without a
horizontal offset the model does not have, it is the same canvas at another zoom, and the author
was never convinced it earned its place. So v1 does not pan horizontally: time always wraps into
lines, and the zoom is the way to see detail. That closes the map's horizontal-panning question.

**Tracks are rows inside each line**, never a strip above the canvas: a strip cannot stay aligned
with a stacked canvas, and every attempt to keep it aligned gave itself away as a second view of
the same thing.

- **Chords** are their own row at the top of each part's card, the band colour running up behind
  them: a chord reads as belonging to the music under it. The row costs about 15% of the line.
- **Marks** stay on the waveform as beads, with their label drawn beside them. There is no lane
  per layer: that was built and dropped as redundant.
- **The structure** stays where ticket 08 put it, inside the block.
- **The spectrum** row was built as a fake and dropped: it is not a spectrum, and reading notes is
  another question (the map's spectrogram and note-entry fog).
- **Part colours** can be muted to one neutral so the marks are what stands out.

**The document is a resizable Panel, not a mode.** It shows one view at a time, chosen by two tabs
at its top left: **structure** (one block per part, a header button with its colour chip and name,
its chords as buttons at free timecodes, its notes) and **marks** (one block per layer, one line
per mark with its timecode and its label, a `shown`/`hidden` switch and an `only` per layer; a
hidden list stays listed, greyed out and not clickable). It is on the right by default, can be at
the bottom or hidden, and it resizes — the canvas re-fits when its width changes. A part, a chord
or a mark hovered in one place lights up in the other.

**The chord grid belongs to the part.** `Part` carries its chords as an offset and a label, and a
nominal length; two occurrences of A have the same chords and the same length, and the attacks are
free because v1 has no tempo or bar to snap to.

**The command surface is a palette** (`:`), over the canvas, filtered by typing. A minibuffer
inside a panel was built and dropped: a permanent text field swallows the single-letter keys the
canvas navigation needs.

**What the panel is for** — entering, deleting, renaming and navigating marks, and the same for the
structure (renaming a part from the panel, or from the canvas by right-click) — is the mark and
structure editing prototype, [ticket 16](16-prototype-mark-editing.md), not this one.

**Left elsewhere**: the panel's width belongs in the user settings file, with the shortcut
overrides, not in the project's saved `Session`; the spec ticket records it. Reading notes, and
whether a score can live under the waveform, stays in the map's fog.

**What dies with the crate**: the whole arrangement layer — the switches, the hover state, the
generated chords and notes, the screenshots. What is kept as decisions: one canvas and one view,
tracks as rows inside the line, the chord row on the part's card, the marks' labels on the canvas,
the neutral part colours, the document as a resizable Panel with two views, and the palette as the
command surface.
