# Musical time is derived from the structure

> **Amended by [ADR-0012](0012-the-structure-is-a-tree-over-occurrences.md).** A `Part` carries
> `Bar` entities, each with its own meter, rather than a bar count and a meter; `bar_count` is
> derived and a part with no bars has no grid. A `Part occurrence` carries its start, optional
> anchors on later bars and an optional end. Tempo is derived between consecutive anchors as the
> sum of the beats of the interval's bars divided by the duration, so a part with internal anchors
> has several tempos and reads as mixed. `Tempo hint` and the average-of-derived-tempos readout
> are removed.

A transcriber does not know a recording's tempo before marking it. What they know is where a
section starts — the first beat of its first bar — and how many bars it lasts: "A, 8 bars". [#21](https://github.com/cbenz/transcribe-app/issues/21) started from the opposite
assumption, a tempo map of segments each carrying a BPM, and arrived here after watching the actual
gesture in Audipo: markers at part starts, a bar count typed once per part, a zoom on the rising
front of the first note, and no tempo anywhere in the user's hands.

So the recording's **times are the truth**, and **musical time is derived from them**, never the
other way round.

## Decision

A `Part` — the reusable pattern — carries its `Bar` entities, each with its own meter (beats per
bar). A `Part occurrence` carries the timecode where it starts, as
[ADR-0001](0001-structure-is-a-business-object.md) already required, optional anchors on later bars,
and an optional end. Nothing else is stored about tempo.

The tempo between two consecutive anchors is therefore a division:

```
tempo = sum of beats of the bars in the interval / (next_anchor − anchor)
```

A constant tempo between anchors, which is exactly what the mesh assumes: beats are evenly spaced
inside each interval and bars follow their meter, so the comb closes by construction and no error
accumulates from one part to the next. A part with no internal anchor has one tempo; with internal
anchors it yields several, reads as mixed and draws a tempo mark at each change.

- **Nothing derived is stored.** No `tempo` field, no tempo map, no tempo segments. This extends
  [ADR-0004](0004-the-file-stores-the-factored-structure.md)'s rule that the file stores facts and
  not their consequences.
- **A part may have no grid.** No bars means no comb in its span: no bars, no beats, and notes
  there are placed by timecode. That is how a rubato passage is represented — not by a tempo
  segment that models a slowdown, but by the honest statement that there is no grid.
- **Editing a tempo moves a boundary; editing bars moves the mesh.** Typing or tapping a tempo for
  an occurrence rewrites the start of the *next* occurrence so that its bars fit at that tempo.
  Adding or removing bars moves no boundary and re-derives the tempo. Nothing pushes the following
  parts along: a boundary that the user placed is where they put it, so the part that gains time
  takes it from its immediate neighbour, whose own bars, and therefore tempo, then change.
- **The pickup is not a boundary.** A part occurrence may carry an optional `pickup` timecode,
  earlier than its start, from which the part is heard: the melodic lead-in that belongs to the
  incoming section while occupying the tail of the previous one. It moves no boundary and does not
  join the bar mesh — the bar before the part start is the previous part's last bar, which is what a
  pickup is. Playback offers both starts: with the pickup, without it.
- **A `Part variant` carries bar-anchored patches**, at bar scale or above (`Insert`, `Remove`,
  `Replace` with literal bars), and that is what makes it a variant of the pattern rather than a
  new part.

## Consequences

Tempo becomes a property of the **performance**, not of the pattern: the same `Part` played slower
on its third pass has a slower derived tempo, and no scale factor has to be stored to say so. That
is the "dynamic tempo" a future MIDI player needs, obtained for free.

It contradicts one line of ADR-0004 — "per-pass tempo drift is stored, never derived from a scale
factor" — which is amended there and superseded here: the drift was never a stored fact, it is what
the sum of beats over a measured duration says.

It narrows automatic detection to the question that remains open after marking: *how many bars
between these two boundaries?* Counting bars inside a given span is a far easier and more reliable
problem than blind beat tracking, and its worst failure — one bar too many or too few, the same
octave error a tempo tracker makes — is visible on the comb.

It makes the bars the sensitive number. With the boundaries right and the bars right, the comb lands
on the attacks; one bar too many spreads a uniform offset across the whole part, and every bar line
misses by the same fraction. That is a legible error, and it is corrected by editing the bars.

It costs precision where the music is not isochronous. A fermata, a ritardando, a bar that is not
the average length: the mesh cannot say it, and saying it badly is worse than not saying it, so such
a passage is declared without a grid.

## Considered options

- **A tempo map of segments, each carrying a BPM** — the model [#21](https://github.com/cbenz/transcribe-app/issues/21) opened with. Rejected: it
  is a fourth tempo truth next to the boundaries and the bar counts, it can contradict them, it
  needs a lane of its own to be edited in, and in practice the user never had the number in hand —
  they had the bar count.
- **A tempo stored per part occurrence, with the grid drawn from it.** Rejected: the boundary
  already determines it, so storing it means two sources for one number, and every edit has to
  decide which one it is changing.
- **Anchored beat markers, with time signatures between them.** The most general, and the model a
  notation editor uses. Deferred rather than rejected: [ADR-0012](0012-the-structure-is-a-tree-over-occurrences.md)
  anchors bars, not beats, and beats inside a bar remain evenly spaced between bar anchors. Fine
  rubato will still want beat anchors some day; a part without a grid plus per-note timecodes
  covers v1.
