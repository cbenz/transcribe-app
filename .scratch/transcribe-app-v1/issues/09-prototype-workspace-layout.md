# Workspace layout

Type: prototype
Status: claimed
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
ticket 16, no second app), because the layout only means something around the real canvas. A
`WORKSPACE` row in the top bar switches three arrangements, `tab` cycles them; everything else in
the crate is untouched, so ticket 08's screenshots still describe the default window.

- **One canvas** — the waveform stack keeps the window. The other tracks become rows *inside each
  line*: a chord row above the waveform, a marks lane and a spectrum row below it. The structure
  stays inside the block where ticket 08 put it; a separate structure row had nowhere to go.
- **Track strips** — the video-editor shape: Structure, Chords, Waveform, Marks and Spectrum as
  strips above **one line**, each named in a header column, sharing one axis and one horizontal
  window (the wheel pans, `ctrl+wheel` zooms).
- **Ateliers** — marking and transcription as modes. Balisage is the canvas; Transcription keeps
  a resizable canvas strip at the top, gives the height to a notes document, and puts a
  minibuffer at the bottom. The command palette (`:`) is the surface in the other two
  arrangements.

The window can be resized from the top bar to 1440×900, 13" 1280×800 and 13" dense 1024×640, so
each arrangement can be judged at the constraint. Seven screenshots (24 to 30) are in
`crates/waveform-prototype/shots/`; the run instructions and the switches are in its `README.md`.
Four new tests cover the palette filter, the chord grid and the notes order.

What the pass already shows, to argue with:

- A strip and a stacked line disagree about what a row is: the strips stay aligned only by giving
  up the multi-line fit, and then they need a horizontal offset the stacked model does not have.
- Rows inside the line cost height on every line at once: four track rows turn a 12-line fit into
  an 8-line fit at the same line height.
- Mute/solo has nothing to act on with one audio stream; what a track needs in v1 is visibility
  and height.

Left for the author: pick an arrangement (or say which parts of each should combine), say whether
the ateliers are modes or panels, and say where the keyboard-and-command surface lives when the
goal is repeated fine listening. The arrangement also decides whether the map's open question
about horizontal panning has to be answered in v1.
