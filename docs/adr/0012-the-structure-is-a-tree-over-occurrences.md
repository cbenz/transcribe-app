# The structure is a tree of groups over timed occurrences

[#37](https://github.com/cbenz/transcribe-app/issues/37) reopened the structure model that
[ADR-0004](0004-the-file-stores-the-factored-structure.md) recorded, once the inputs stopped being
only jazz charts. The model has to hold a ragtime's `AA BB A CC DD`, Chopin's repeated exposition,
first and second endings, a `da capo al fine`, a pop song, a Bach prelude with landmarks and no
repetition, Stravinsky's meter and tempo changes inside a part, and a recording with no discernible
form — without a new exception per piece. It also has to keep the promise that tempo is derived and
the file stores facts, not their consequences ([ADR-0008](0008-musical-time-is-derived-from-the-structure.md),
[ADR-0004](0004-the-file-stores-the-factored-structure.md)). Decided in the grilling of 2026-12-06.
This ADR amends ADR-0001, ADR-0004 and ADR-0008.

## Decision

### Two layers, one optional

The **`Structure`** is the abstract structure: a set of `Group`s, with no timecodes. It is optional.
When no group has been defined, a reading of the patterns is inferred for display and never
written; creating or adopting a group makes the structure stored and authoritative.

The **`Structure realisation`** is what actually plays: the occurrence tree, with timecodes on the
leaf `Part occurrence`s and nowhere else. It is the business object of
[ADR-0001](0001-structure-is-a-business-object.md) and it is complete on its own; the `Structure`
only says which patterns the occurrences replay.

### A tree, not a graph

A `Group` is an ordered list of children, each with its own `id`. A child references a `Part`,
another `Group`, or a plan-only `Repeat { id, count, child }`. Groups can hold groups, so a whole
unit can repeat (`[expo, expo]` for a repeated exposition).

There is no `Choice` and no `BarGroup`. First and second endings are two groups, `[body, C]` and
`[body, D]`; since both reference the same `Part` entities, editing a shared part reaches both, and
nesting `body` as its own group shares the order too. A `da capo al fine` is the sequence written
out, `A B C A B`. Storing a branch per occurrence to avoid repeating a group in the list bought
nothing. A graph with goto and branch edges would add non-lexical jumps that expansion, tempo
derivation and export would have to police; written music does not need them.

`Repeat` exists only in the `Structure`. It expands into `count` child occurrences in the
realisation, so the realisation never stores a count: "this group plays six times" is six
occurrences. Editing `count` later never creates or deletes occurrences. Gained occurrences are
suggested when placing the next one; occurrences whose anchor no longer exists (a `Repeat` index
out of range, a removed child) stay in the realisation, flagged as a warning, until the user
re-anchors them on another child or part, or deletes them. Editing the structure deletes no
occurrence for the same reason.

### Occurrences and time

A `Group occurrence` references its `Group`, or stands alone with its own children when no group
exists, and carries **no timecode**. Its span is the minimum and maximum of its leaves.

A `Part occurrence` is a leaf. It references its `Part` and carries `start: Timecode`, always on
the occurrence — creating a part does not create a bar —, `end: Option<Timecode>`, optional anchors
on later bars, and an optional `Pickup`. When `end` is absent, the occurrence runs to the next
occurrence's start or to the end of the file; when present, it stops there and leaves a **gap**.
Where two parts abut, the junction is the next occurrence's `start` alone, one fact, moved by one
command.

The structure therefore no longer tiles the whole file: a part may be defined on its own, and two
parts need not touch. A warning appears when the children of a group are not contiguous, and a
group with a gap has no group tempo. [ADR-0001](0001-structure-is-a-business-object.md) is amended
accordingly; what survives is the separation between the structure and the mark layers, with a
prelude landmark as a `Part` without bars.

### Parts, bars and variants

A `Part` carries `{ id, name, colour, type, tags, bars: Vec<Bar>, variant_of: Option<PartId>,
patches: Vec<Patch> }`. The name is free text, never parsed, with no default `A'`; identity is the
`u64` `id`. A `Bar { id, meter }` carries its own id and its own meter, so a meter change inside a
part is a bar with another meter and a run of equal meters is a derived reading, not a stored
`BarGroup`. `bar_count` is `bars.len()` and `Part.meter` disappears; a part with `bars: []` has no
grid, which is how [ADR-0008](0008-musical-time-is-derived-from-the-structure.md) represents
rubato.

A `Part variant` keeps `variant_of`, a stored link from the variant to its source, and carries
**patches** on the source's bars: `Insert`, `Remove` and `Replace` with literal bars, anchored on
the `id` of the first source bar affected, at bar scale or above, never below the bar. Editing the
source outside a patched range reaches the variant. Deleting a bar that anchors a patch asks for
confirmation; if the user confirms, the patch stays but becomes disabled and can be re-anchored.
A diff below the bar — chords or notes differing inside a measure — waits for harmony, and the
patch is where it will ride.

### Tempo from bar anchors

`Part occurrence.start` anchors bar 0, and any later bar may carry an optional anchor. Anchors are
the start, the internal bar anchors, and the end boundary (the next part's start, an explicit
`end`, or the end of the file). Between two consecutive anchors:

```
tempo = sum of beats of the bars in the interval / (next_anchor − anchor)
```

A part with no internal anchor has one tempo, as ADR-0008 decided. With internal anchors it yields
several, has no single part tempo, and the canvas draws a tempo mark above the part at each anchor
where the tempo changes. Beats are evenly spaced inside each interval and bars follow their meter.
A tempo change needs no cut: anchor the bar at the change, and the recording remains the truth.

The display of those marks uses an epsilon in the app settings (2 BPM by default), so that an
imperceptible difference does not litter the canvas. The epsilon affects display only, never the
derivation or the grid.

**`Tempo hint` is removed.** The app transcribes a recording, it does not publish a score: a typed
tempo header has no place here, and a hint would disagree with the recording. The
average-of-derived-tempos readout goes with it. A suggested `bar_count` for another part of the
same group, derived from a neighbour's tempo, is only a proposal, not a stored group tempo.

## Consequences

Harmony will attach to a `Part` in bars and beats relative to the occurrence, so every pass
benefits; a floating segment on the timeline loses that and is not the primary store. That work
waits on the chord grid editor, and the per-bar content diff on variants rides on the patches.

`Mark` and `Layer` stay apart from the structure: the tiling constraint weakened, but tiling is
still not what marks do. A prelude landmark is a `Part` without bars.

The project file schema ([#17](https://github.com/cbenz/transcribe-app/issues/17)) moves: a tree,
timecodes at the leaves, an optional `end` on part occurrences, `Bar` entities, `variant_of` with
patches, and no `bar_count` or `meter` stored on a part. Structure entry
([#23](https://github.com/cbenz/transcribe-app/issues/23)) is walked again against this model; bar
and beat navigation ([#25](https://github.com/cbenz/transcribe-app/issues/25)) restarts its comb at
each part start; the dual playhead ([#27](https://github.com/cbenz/transcribe-app/issues/27)) reads
variants as parts with `variant_of`; the panel
([#36](https://github.com/cbenz/transcribe-app/issues/36)) shows the tree.

## Considered options

- **A graph with goto and branch edges.** A `da capo` and an ending are repeated or alternative
  sequences, which a tree already writes. A graph would add a stored branch per occurrence, a
  second description of what plays when, and expansion paths that need guarding against cycles and
  against jumping into the middle of a unit.
- **Merging `Part` and `Group`.** A part carries bars, colour, type and tags; a group carries an
  ordered list of children. Merged, half the fields would be empty in either case. The needs behind
  the idea are met without merging: a group applied once is a semantic group, repeating a part is
  listing it twice, repeating a group is listing it twice, and nesting is a group among its parent's
  children.
- **Keeping `Choice`.** First and second endings as two groups share the same `Part` entities, so an
  edit reaches both, and a nested `Group` shares the order as well. `Choice` saved a copy of a
  group list at the price of a stored branch per occurrence.
- **Storing `Repeat` in the realisation.** It would put a count beside the occurrences it counts,
  and changing it would require inventing timecodes. The count stays in the structure and the
  realisation holds occurrences.
- **`BarGroup`.** A bar with its own id and meter is enough; a run of bars sharing a meter is a
  derived reading. A `BarGroup` entity would add a level with no operation of its own, and patch
  anchors need the identity of a single bar.
- **`variant_of` with no diff.** A variant that only points at its source cannot say where it
  differs, so editing the source could not reach it safely. Patches anchored at bar scale carry
  that, and still let edits outside a patched range propagate.
- **Anchoring beats rather than bars.** Deferred: bar anchors cover the tempo and meter changes of
  a part, and fine rubato will want beat anchors some day, as ADR-0008 already said.
- **Removing the separation between structure and marks.** Rejected: marks overlap, belong to
  layers and are instants; structure is a tiling of parts with shared identity and the `Ignored`
  type. ADR-0001's reasoning stands.
