# The project file stores the factored structure, as groups and their occurrences

> **Amended by [ADR-0012](0012-the-structure-is-a-tree-over-occurrences.md).** The structure is a
> tree: a `Group`'s ordered children reference a `Part`, another `Group` or a structure-only
> `Repeat`, with no `Choice` and no `BarGroup`. A `Group occurrence` carries no timecode; its span
> is the minimum and maximum of its leaves, and the timecodes live on the leaf `Part occurrence`s.
> A `Part` carries `Bar` entities rather than a bar count and a meter, a `Part variant` carries
> bar-anchored patches, and nothing in the realisation counts repetitions. The structure is
> optional: when absent it is inferred for display and never written. This also replaces the bar
> count and meter named in the ADR-0008 note below.

[#4](https://github.com/cbenz/transcribe-app/issues/4) made the structure a business object that tiles the recording; [#10](https://github.com/cbenz/transcribe-app/issues/10) recommended
the opposite polarity, storing a chain of sections with repeat counts and deriving the expansion.
The project file does neither. A `Group` holds the pattern — an ordered list of children, no
timecode — and a `Group occurrence` stands for one pass, with the timecodes carried by its leaf
`Part occurrence`s. A pass that does not match any pattern is a group occurrence with no group,
carrying its own children.

The flat list of `Occurrence`s that 03 implied could hold the times but not the pattern: editing
"the second A" reached every pass only if the user selected them by hand, because nothing said
which A was the second of a unit. A stored chain could hold the pattern but not the times: a
repeat has no audio of its own, so expanding it has to invent a duration per pass, and the
recording is the only thing that knows them. Keeping both — chain plus tiled times — gives two
descriptions of what plays when, which will disagree. One entity that carries the children and
another that carries the times satisfies both requirements and keeps a single truth.

Consequences. Nothing in the realisation counts repetitions: "this group plays six times" is six
occurrences, and a structure-only `Repeat` is expanded when it is placed, not counted at play time.
The reading of the patterns is exact rather than heuristic — 03 had to abandon a run-length over
part names because it invents "A three times" where the unit is the whole chorus; the group
identity supplies the unit the run-length was missing. A group occurrence never overrides the
content of its group, so a passage that diverges structurally is a new group or a standalone
occurrence, and editing a child touches every pass that uses it, including ones the user meant to
differ; a variant expresses its difference through bar-anchored patches. When no structure is
stored, the abstract structure is inferred for display and never written, and creating or adopting
one makes it stored and authoritative. Per-pass tempo drift is stored, never derived from a scale
factor: it is the recording's fact, not the pattern's.

> **Amended by [ADR-0008](0008-musical-time-is-derived-from-the-structure.md).** The sentence above
> no longer holds: nothing stores a tempo, per pass or otherwise. A part carries its bar count and
> its meter, its occurrence carries the timecode where it starts, and the tempo of that pass is the
> division of the two — which is what "the recording's fact" always meant. The rest of this ADR
> stands: the factored structure, the group occurrences, and the refusal to write derived facts are
> what make the tempo derivable in the first place.

## Considered options

- **Flat part occurrences plus a group label.** Cheapest, and cannot clone: nothing links the
  second A of one pass to the second A of another.
- **Pattern with relative durations and a per-instance scale.** The most compact, and it invents
  times: one fermata in one pass forces a new pattern.
- **A group is one pass, with its own parts.** Every time is real and re-anchorable, and the clone
  is lost for the same reason the flat list loses it.
- **Group plus a chain with repeat counts** — the model [#10](https://github.com/cbenz/transcribe-app/issues/10) proposes, and the one a DAW
  arranger track implements. There the chain *replaces* the timeline, so the times live in the
  chain; here the recording is fixed and its times are the only real ones.
