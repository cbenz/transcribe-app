# Musical time is derived from the structure

A transcriber does not know a recording's tempo before marking it. What they know is where a
section starts — the first beat of its first bar — and how many bars it lasts: "A, 8 bars". [#21](https://github.com/cbenz/transcribe-app/issues/21) started from the opposite
assumption, a tempo map of segments each carrying a BPM, and arrived here after watching the actual
gesture in Audipo: markers at part starts, a bar count typed once per part, a zoom on the rising
front of the first note, and no tempo anywhere in the user's hands.

So the recording's **times are the truth**, and **musical time is derived from them**, never the
other way round.

## Decision

A `Part` — the reusable pattern — carries its `meter` (beats per bar) and its `bar_count`. A `Part
occurrence` carries the timecode where it starts, as [ADR-0001](0001-structure-is-a-business-object.md)
already required. Nothing else is stored about tempo.

The tempo of an occurrence is therefore a division:

```
tempo = bar_count × beats_per_bar / (next_start − start)
```

A constant tempo per occurrence, which is exactly what the mesh assumes: the bars of a part are
evenly spaced between its start and the next part's start, so the comb closes by construction and
no error accumulates from one part to the next.

- **Nothing derived is stored.** No `tempo` field, no tempo map, no tempo segments. This extends
  [ADR-0004](0004-the-file-stores-the-factored-structure.md)'s rule that the file stores facts and
  not their consequences.
- **A part may have no grid.** No `bar_count` means no comb in its span: no bars, no beats, and
  notes there are placed by timecode. That is how a rubato passage is represented — not by a tempo
  segment that models a slowdown, but by the honest statement that there is no grid.
- **Editing a tempo moves a boundary; editing a bar count moves the mesh.** Typing or tapping a
  tempo for an occurrence rewrites the start of the *next* occurrence so that `bar_count` bars fit at
  that tempo. Changing the bar count moves no boundary and re-derives the tempo. Nothing pushes the
  following parts along: a boundary that the user placed is where they put it, so the part that
  gains time takes it from its immediate neighbour, whose own bar count, and therefore tempo, then
  changes.
- **The pickup is not a boundary.** A part occurrence may carry an optional `pickup` timecode,
  earlier than its start, from which the part is heard: the melodic lead-in that belongs to the
  incoming section while occupying the tail of the previous one. It moves no boundary and does not
  join the bar mesh — the bar before the part start is the previous part's last bar, which is what a
  pickup is. Playback offers both starts: with the pickup, without it.
- **A `Part variant` may override the bar count and the meter**, and that is what makes it a
  variant of the pattern rather than a new part.
- **A tempo hint is a hint.** The `Document` may carry the piece's tempo as the user knows it,
  before any part is measured. It proposes the position of the next marker and is displayed where no
  part covers the playhead. Wherever a part exists, the derived tempo wins; nothing reads the hint
  as a reference.

## Consequences

Tempo becomes a property of the **performance**, not of the pattern: the same `Part` played slower
on its third pass has a slower derived tempo, and no scale factor has to be stored to say so. That
is the "dynamic tempo" a future MIDI player needs, obtained for free.

It contradicts one line of ADR-0004 — "per-pass tempo drift is stored, never derived from a scale
factor" — which is amended there and superseded here: the drift was never a stored fact, it is what
`bar_count` over a measured duration says.

It narrows automatic detection to the question that remains open after marking: *how many bars
between these two boundaries?* Counting bars inside a given span is a far easier and more reliable
problem than blind beat tracking, and its worst failure — one bar too many or too few, the same
octave error a tempo tracker makes — is visible on the comb.

It makes the bar count the sensitive number. With the boundaries right and the count right, the comb
lands on the attacks; a count off by one spreads a uniform offset across the whole part, and every
bar line misses by the same fraction. That is a legible error, and it is corrected by editing one
integer.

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
  notation editor uses. Deferred rather than rejected: it is what a fine rubato needs, and it would
  reintroduce, under another name, exactly the segment map this decision removes. A part without a
  grid plus per-note timecodes covers v1.
