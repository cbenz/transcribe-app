# Marker and structure model

Type: grilling
Status: resolved
Blocked by: —

## Question

What is a marker, what is a structure, and which of the two is the source of truth?

The question the author raised and left open: a marker *is* a click, but the app can treat
it as the start of a segment running to the next marker — and the segment may be meaningless.
So: is the point the truth and the segment a view, or the reverse, or does each marker carry
a flag saying whether it opens a segment?

Related, and settled in the same session:

- What a structure is (A/B/A/C groups of markers) and whether it is a marker list with a
  name, its own entity, or a projection.
- Dynamic repeats ("play this group 4 times"): a repeat count attached to the structure, a
  first-class `Repeat` entity pointing at a range, or something else. Copies must stay live
  when the source changes.
- The vocabulary. "Marker" is the current word but the author is uneasy with it once
  segments are involved; propose a canonical term, record it in `GLOSSARY.md`.
- How a marker list from transcrinote (named, coloured, lockable lists) maps onto this.

Prior reading: [Semantic export formats and existing structure models](12-research-semantic-formats-and-structure-models.md) — MEI's `<expansion>`, Cubase's arranger chain and Transcribe!'s marker granularity are the reference points.

## Working notes

Round 1–3, settled:

- Layers are first class: a structure, a "phrases to work on" layer, a "hard to transcribe"
  layer. A span runs between two marks of the same layer, or explicitly to a timecode.
- The mark is the source of truth. A span is an attribute of its opening mark:
  `end = NextInLayer | Timecode(t)`. Overlapping spans are allowed.
- The structure tiles the whole recording. Zones that do not count (applause, count-in,
  talking) become parts of type `Ignored`. No gaps in the middle; the author would edit such
  a recording outside the app.
- MEI and MusicXML are export formats only and do not shape the storage model.
- `Structure` is a business object (occurrences), not a layer of marks and not a flagged
  layer. Boundaries belong to it; the structure track is a view over it.
- Repeats are not stored. A repeat is the same `Part` occurring again, so `Form` is derived.
  A naive run-length over part names is wrong (it invents "A three times" where the unit is
  the whole AABA chorus); the derived form must come from repeated-group detection, which is
  heuristic. Hence a view, never data, never used outside display.
- The editing component (place, drag, rename, select, undo) is written once and parameterised
  by model; marks and occurrences get different renderings.
- Vocabulary: Layer, Mark, Span, Part, Structure, Form, Tag, Ignored.

Still to confirm: occurrence fields and units, and what `Type` buys.

## Answer

Marks and structure are two models that share one editing paradigm, recorded in
[ADR-0001](../../../docs/adr/0001-structure-is-a-business-object.md) and
[ADR-0002](../../../docs/adr/0002-span-is-an-attribute-of-its-mark.md).

Layers. A layer is a named, ordered, coloured set of marks, shown and hidden on its own. The
author wants at least the structure, a "phrases to work on" layer and a "hard to transcribe"
layer. A mark belongs to exactly one layer, otherwise "until the next mark" has no meaning.

Marks and spans. The mark is the source of truth; a span is an attribute of its opening mark,
`end = NextInLayer | Timecode(t)`, and overlapping spans are allowed. Units everywhere are
`f64` seconds on the media clock.

Structure. `Structure` is a business object holding occurrences, not a marker layer and not a
flagged layer. It tiles the whole recording: the first occurrence starts at 0, the last ends
with the file, and zones that do not count become parts of type `Ignored`. Because it tiles,
an occurrence stores only its start, the end being where the next one begins:
`Occurrence { part, start, label? }`.

Parts. `Part { name, colour, type, tags, variant_of? }`. The name follows the chord-chart
convention, an uppercase letter, and `A'` marks a variation of A: the same opening chords,
a different ending. The variation is data (`variant_of`), not a name to parse. The single
per-occurrence override is an optional `label`, empty by default; everything else comes from
the part.

Repeats. Nothing is stored. A repeat is the same part occurring again, so `Form` is derived
from the structure. A naive run-length over part names is wrong, since the unit is the whole
chorus `AABA` and not the letter: the derived form has to come from repeated-group detection,
which is heuristic. It is therefore a display summary only, never stored, never used outside
display, and allowed to be wrong.

Tags. Key-value, on a part (applause, speech, presenter for an `Ignored` zone) or on a mark
(later, the phrase catalogue). No dedicated interface in v1; the field exists so nothing is
lost.

Vocabulary is fixed in [GLOSSARY.md](../../../GLOSSARY.md).
