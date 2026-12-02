# Bar and beat navigation

Type: grilling
Status: open
Blocked by: 05, 10, 19

## Question

Once a tempo and a metre are known, what does the workspace do with them?

The recording has no bars; the user knows where they are. Entering a tempo and a metre (4/4) is
enough to lay a grid of bars and beats against the recording, and that grid changes what the
workspace can offer:

- **Read-out**: a position shown as `A 3.2` (part, bar, beat) beside or instead of `2:18.4`.
- **Navigation**: step a beat, step a bar, go to the next bar line — keys that make repeated fine
  listening cheaper than nudging by one second.
- **Snapping**: whether marks, chords, loop cells and loop boundaries snap to the grid, and what
  happens on a tempo change or a ritardando.
- **Unit of the chord grid**: chords are entered at free timecodes today; a beat grid gives them a
  unit, and per-part exceptions become thinkable.

To settle:

- What the user must supply for all of this, on top of what
  [ticket 19](19-grilling-tempo-model.md) leaves in the project: a metre, where the first bar
  starts, one tempo per part or a tempo map, and what happens when the tempo drifts.
- Whether the grid is part of v1 or of what follows. The tempo itself is no longer fog: it is
  [ticket 19](19-grilling-tempo-model.md), which this ticket waits on.
- What it costs in the project file and in the `Session` (the grid is a view of the work, the
  tempo is an attribute of the work: which one is undoable?).
- Whether the bar counter replaces the timecode in the interface, or sits beside it, and what that
  does to the line breaks and to the chord row.
