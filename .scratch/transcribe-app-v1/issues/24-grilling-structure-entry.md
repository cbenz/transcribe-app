# Enter the structure fast: marker list, presets and projected repetitions

Type: grilling
Status: open
Blocked by: 19

## Question

How does a transcriber lay down a whole structure — A A B A — in a few minutes, and what does the
app do with the repetitions it can guess?

The workflow to make good on, taken from how it is actually done in Audipo and from what the
[tempo model](19-grilling-tempo-model.md) decided:

- The waveform is the main view; the marker list lives in the `Panel`, on the right. The
  transcriber zooms on the rising front of the first note of a section and marks it there.
- On the first pass, a part is named and its bar count typed once: "A, 8 bars". On every later A,
  picking `A` in the list **preselects** its bar count, and the metric comes with it.
- When the number of bars is known and the part's end is known, the tempo follows, so the app can
  **propose** the next marker's position ("the B starts here") for the transcriber to accept.
- Having laid A A B A once, a command projects the pattern: the remaining repetitions of the
  `Group` are laid down as derived markers, keeping the same bar counts and the same tempo.
- Moving a marker is **not** a drag: place the playhead, press space to check, adjust, then a button
  snaps the marker to the playhead. The list is where markers are selected and moved.
- A "ghost" marker shows where the projection — or the previous tempo — would put the marker, so
  the drift between what was played and what the grid predicts is visible before the marker moves.
- Every marker is **playable**: a ctrl-click on its dot in the list, or a small triangle overlay in
  the marker's row, starts playback at that marker's timecode. This is what makes the two starts of
  a part reachable with the pointer — click the part's marker for the downbeat, the pickup's marker
  for the lead-in — without a separate mode. The keyboard commands stay (play from mark, play from
  mark with its pickup); the click is the pointer path to the same two actions.
- The **pickup** is drawn so it reads as a lead-in rather than as a boundary: a dashed line or arrow
  running left from the part's marker, in the marker's row and over the waveform. Something has to
  distinguish "the bar before this line" from "the line itself", and a dashed tail does.
- The structure can also be entered **ahead of time**: a form, or markers appended at timecode 0,
  so A A B A exists before any of it is placed.

Invariants the interface must enforce, since a marker row accepts what the model refuses:

- A pickup's timecode is strictly **before** its part's start, and at or after the start of the
  preceding part. A part starting at timecode 0 can have no pickup at all, and the command is
  disabled there rather than accepting a negative time.
- A pickup is never a boundary: it does not appear in the structure's tiling, and moving it moves no
  part.

Open questions:

- Are projected markers **materialised** into ordinary timecodes on acceptance, or do they stay
  linked to the pattern and follow it? A live link has to be stored, and ADR-0004 refuses to store
  derived facts; a frozen timecode is a plain fact that any later edit can move on its own.
- What "derived" means when the transcriber then edits one of them: moving the B of the second
  repetition changes the tempo of the preceding A of that repetition, and of nothing else.
- Whether the ghost is drawn only while a marker is selected, and what it shows when the tempo it
  projects from is itself derived from a marker that has since moved.
- What the part preset remembers: bar count, metric, and nothing else, or also the last tempo
  typed for it.

## Constraint carried into the spec

Play from a marker must start **exactly** at that marker's timecode, not at a rounded or
pre-rolled position. Audipo gets this wrong and it is visible; the player seam (ADR-0006) and the
transport must make the exact sample the start of playback.

## Out of this ticket

Note entry, the MIDI player and per-note timecodes ([the tempo ticket](19-grilling-tempo-model.md)
carries the deferral); mark layers and the mark editing gestures, which
[mark editing gestures](16-prototype-mark-editing.md) owns — though the "every marker is playable"
rule above is written to apply to `Mark`s too, and belongs to whoever revisits that hierarchy.
