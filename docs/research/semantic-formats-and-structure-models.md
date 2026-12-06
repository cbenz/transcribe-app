# Semantic export formats and existing structure models

Research note, November 2026. Crate versions, licences and repository states checked on
2026-11-14.

## The question

Two questions that the v1 spec has to answer together:

1. What does the app emit at the end — a project file only, or a score/MIDI export — and
   what does each candidate format actually carry of what this app produces (rhythm,
   repeats, chords, annotations)?
2. How do tools that already solved a nearby problem (Sonic Visualiser, Transcribe!,
   Soundslice, the mobile practice players, DAW arranger tracks) structure marker lists,
   sections, repeats and labels, and which of their choices should this app copy?

The second question is the one that constrains the model. The formats are downstream of it.

## Short answer

- **The project file is the master and it stays factored.** Sections with an ordered
  chain and per-entry repeat counts, exactly as the structure ticket proposes. The
  "played-once" form is a *derived* expansion computed on demand, never stored. This is
  the arrangement that MEI encodes with `<expansion>` and that Cubase encodes with an
  arranger chain, and both of them treat the expanded form as an output, not the source.
- **v1 exports, cheapest first:** a MIDI file (tempo map + marker/cue meta events) and a
  flat label list (`.lab`/CSV). Both are a few hundred lines of code and both are what
  other waveform tools read. Neither carries notation, and neither pretends to.
- **MusicXML is an export for when a bar grid exists**, not a v1 requirement. It is the
  only one of the three that carries chords and rhythm well, and it cannot carry this
  app's structure without being flattened into measures first. Repeats in MusicXML are
  barline ornaments: a repeat is a pair of barlines, so a section boundary must land on a
  measure.
- **MEI is the only target that can hold the model losslessly** — `<section>` +
  `<expansion>` + `<when absolute>` + `<harm>` + `<annot>` is very close to what this app
  wants to say. It is also the only one with no Rust library: the sole path is Verovio
  (LGPL-3.0, C++20, FFI). Treat MEI as the long-term round-trip target with a writer we
  own, not as v1 work.
- **What flattening destroys** is not the notes but the identity of the repetition:
  which markers belong to the same section, how many times it plays, what differs on
  iteration 4, and the link back to the single recording. Those are exactly the things
  the app exists to record.

## Part 1 — What each format carries

### 1.1 Rhythm and time

MusicXML is measure-first. A note carries `<duration>` in units of `divisions` per quarter
note, and its position is the accumulated duration of what precedes it in the measure;
`<backup>` and `<forward>` move the cursor so several voices can share one measure
([note](https://www.w3.org/2021/06/musicxml40/musicxml-reference/elements/note/),
[backup](https://www.w3.org/2021/06/musicxml40/musicxml-reference/elements/backup/)).
Written rhythm is `<type>` + `<dot>` + `<time-modification>` for tuplets; sounding duration
is `<duration>`. The split is deliberate: `<tie>` is sound, `<tied>` is notation, and grace
notes have no `<duration>` at all.

There is no absolute-time axis. Everything is metrical, and the only bridge to seconds is
tempo, expressed as `<sound tempo="...">` on a direction, plus per-note `attack`/`release`
offsets in divisions. The spec asks for integer divisions "both for MIDI interoperability
and to avoid roundoff errors"
([divisions](https://www.w3.org/2021/06/musicxml40/musicxml-reference/data-types/divisions/)),
which is the honest hint that a MusicXML file describes an idealised performance.

MEI has the same metrical backbone (`@tstamp`, `@dur`, `@dur.ges`, `@tstamp.ges`) and, in
addition, a real absolute-time escape hatch: the `<when>` element "indicates a point in
time either absolutely (using the `absolute` attribute), or relative to another `when`
element", with `@abstype` naming the kind of values used
([when](https://music-encoding.org/guidelines/v5/elements/when.html)). A `<section>` can
carry `@when` pointing at one of these
([section](https://music-encoding.org/guidelines/v5/elements/section.html)). MEI can
therefore pin a structural boundary to an audio time, which neither of the other two can
do.

MIDI is the opposite end: a flat tick axis (or SMPTE time), a tempo map, and time
signatures. Nothing about measures is stored beyond the meter events an exporter chooses
to write. Time is continuous and exact; the musical grid is a reading of the tempo map.

### 1.2 Repeats

MusicXML encodes repeats orthographically, on the barline:
`<barline><repeat direction="backward" times="4"/>`. The `times` attribute "indicates the
number of times the repeated section is played" and, with `after-jump`, "only [is] used
with backward repeats that are not part of an ending"
([repeat](https://www.w3.org/2021/06/musicxml40/musicxml-reference/elements/repeat/)).
`<ending number="1,2" type="start|stop|discontinue">` handles voltas, where `number`
indicates "which times the ending is played"
([ending](https://www.w3.org/2021/06/musicxml40/musicxml-reference/elements/ending/)).
Dal segno and da capo jumps are playback attributes on `<sound>`: `dacapo`, `dalsegno`,
`tocoda`, `segno`, `coda`, `fine`, `forward-repeat`, all with `time-only` to say which pass
through a repeated section they apply to
([sound](https://www.w3.org/2021/06/musicxml40/musicxml-reference/elements/sound/)).

Two consequences matter here. First, there is no repeat *object*: there is a forward
marker and a backward marker, and whatever pairs them is the reading application's
problem. Nothing in the schema says which backward marker closes which forward marker,
which is why nested repeats cannot be expressed and why the per-pass qualifiers
(`time-only`, `after-jump`) exist as patches on top. Second, nothing in MusicXML names a
performance order. Verovio's own manual says the quiet part out loud: when no expansion is
encoded it "will try to infer one by parsing measure repetitions. This feature is still
limited, and only simple repetition patterns will be properly inferred. Inferring
`expansion` is also supported with the MusicXML input"
([Verovio, repetition
expansion](https://book.verovio.org/advanced-topics/expansions.html)).

MEI separates the written score from the performance order. `<ending>` is "alternative
ending for a repeated passage of music; i.e., prima volta, seconda volta, etc.", and
`<expansion>` "indicates how a section may be programmatically expanded into its
'through-composed' form". Its `@plist` holds "an ordered list of identifiers of descendant
`section`, `ending`, `lem`, or `rdg` elements", with the example sequence
`#A #End1 #A #End2`
([expansion](https://music-encoding.org/guidelines/v5/elements/expansion.html)). An
expansion element may sit inside a `<section>`, so a hierarchy of expansions is legal, and
several expansion elements may coexist: Verovio's example ships `expansion-default`,
`expansion-minimal` and `expansion-maximal` for the same minuet, differing in whether the
da capo keeps its internal repeats.

MIDI has no repeat concept whatsoever. Section names survive only as marker meta events
(`FF 06`), which the SMF specification describes as "the name of that point in the
sequence, such as a rehearsal letter or section name ('First Verse', etc.)"; cue points
(`FF 07`) carry "a description of something happening on a film or video screen or stage
at that point"
([SMF 1.0 spec, meta events](https://midimusic.github.io/tech/midispec.html); the
normative document is RP-001, distributed by
[MIDI.org](https://midi.org/standard-midi-files-specification)). A marker is an instant
with a string. It has no duration, no parent, no count.

### 1.3 Chords

MusicXML: `<harmony>` "represents harmony analysis, including chord symbols in popular
music as well as functional harmony analysis in classical music", built from `<root>` /
`<numeral>`, `<kind>`, `<bass>`, `<degree>`, with stacked harmonies for chords like V of II;
the `<numeral>` (Roman numeral) route was deprecated in 4.0 in favour of `<numeral>`-free
pop symbols plus `<function>`
([harmony](https://www.w3.org/2021/06/musicxml40/musicxml-reference/elements/harmony/)).
Simultaneous notes are grouped with `<chord/>` inside `<note>`. This is the richest and most
interoperable chord encoding of the three, and it is what MuseScore, Sibelius and Finale
write.

MEI: `<harm>`, "an indication of harmony, e.g., chord names, tablature grids, harmonic
analysis, figured bass", with `@chordref` into a `<chordDef>`, and durations in both
metrical (`@tstamp`, `@dur`) and gestural (`@tstamp.ges`, `@dur.ges`) terms
([harm](https://music-encoding.org/guidelines/v5/elements/harm.html)). Broader than
MusicXML, less widely implemented.

MIDI: nothing semantic. Chord symbols typically travel as text meta events or in the track
name, which is a convention, not a specification. Program changes say which instrument, not
which chord.

### 1.4 Annotations and labels

MusicXML: `<direction>` is "a musical indication that is not necessarily attached to a
specific note", carrying one or more `<direction-type>` children plus an `<offset>` and an
optional `<sound>`
([direction](https://www.w3.org/2021/06/musicxml40/musicxml-reference/elements/direction/)).
Section labels have a natural home in `<rehearsal>`, one of the direction types. Free text
is `<words>`. Both are direction-types, so a section letter and a bit of prose are the same
kind of object to a reader.

MEI: `<annot>` "provides a statement explaining the text or indicating the basis for an
assertion". Participating entities go in `@plist`; the start is given by `@tstamp`,
`@tstamp.ges`, `@tstamp.real` or `@startid`, the end by `@dur`, `@dur.ges` or `@endid`, and
`@resp` records who is making the claim
([annot](https://music-encoding.org/guidelines/v5/elements/annot.html)). This is an
annotation that can point at a group of events and span a range, which is what "the fourth
chorus is louder" needs.

MIDI: `FF 01` text event ("any amount of text describing anything"), `FF 05` lyric,
`FF 06` marker, `FF 07` cue point. All are instants with strings.

### 1.5 Comparison

| | MusicXML 4.0 | MEI 5 | MIDI (SMF 1.0) |
| --- | --- | --- | --- |
| Rhythm | measures, divisions, `<backup>`/`<forward>`, tuplets, ties | same metrical model, richer (`@dur.ges`) | ticks + tempo map; no measures unless exported |
| Absolute time | only via tempo and per-note attack/release | `<when absolute>` / `@abstype` | native (ticks×tempo, or SMPTE) |
| Repeats | barline pairs, `times` on backward repeats, voltas via `<ending>`, jumps via `<sound>` | `<ending>` + `<expansion>` with an explicit performance-order list, nestable, several versions | none |
| Chords | `<harmony>`: root/kind/bass/degree, functional harmony | `<harm>` + `<chordDef>` | none (text by convention) |
| Annotations | `<direction>`/`<rehearsal>`/`<words>`, note `<lyric>` | `<annot>` with plist and range, `<syl>`/`<verse>` | text/marker/cue/lyric meta events |
| Structure anchor | measure numbers (strings, layout-ordered) | `<section>`, `@when`, `@label`, `@n` | marker strings on a tick axis |
| Carries audio timing | no | yes, through `<when>` | yes |

### 1.6 Rust crates

**MusicXML.** [`musicxml`](https://crates.io/crates/musicxml) 1.1.2, MIT, last release
2024-11-05, 22k downloads all-time / 1.6k recent, GitHub
[hedgetechllc/musicxml](https://github.com/hedgetechllc/musicxml) last pushed the same day,
19 stars, 2 open issues. It is a full-schema element model ("implements the full official
MusicXML Standard", read/write, `.mxl`, partwise↔timewise, `no_std`), which is the right
shape for a mapper: `<repeat>`, `<ending>`, `<sound>` and `<harmony>` come through as data,
and there is no expansion or performance-order layer in the API
([docs.rs](https://docs.rs/musicxml/latest/musicxml/)). Two things to weigh: it is a
single-organisation crate with no release in two years, and the README's TODO still lists
removing the `regex` dependency. [`acorde-io`](https://crates.io/crates/acorde-io)
(1.3.11, MIT OR Apache-2.0, updated 2026-11-07, MusicXML/MIDI/ABC/MSCZ) is the live
alternative, with the usual caveat of a project created in July 2026.

**MEI.** No dedicated parser on crates.io. The only route is
[`verovio`](https://crates.io/crates/verovio) 0.3.6 / `verovio-sys` / `verovio-data`, safe
bindings over Verovio 6.x
([ro-ag/verovio-rs](https://github.com/ro-ag/verovio-rs)), licence LGPL-3.0-or-later,
which means a C++20 build of vendored Verovio sources and an LGPL obligation on the
resulting binary. Upstream [Verovio](https://github.com/rism-digital/verovio) is healthy
(976 stars, pushed 2026-11-12, LGPL-3.0). The README states MEI editing is a deliberate
non-goal for the 0.x line, which is fine here: we would want MEI *writing*, and that is a
small, well-specified subset (sections, expansions, whens, harm, annot) that does not need
Verovio at all.

**MIDI.** [`midly`](https://crates.io/crates/midly) 0.5.3, Unlicense, 611k downloads
(242k recent), last release 2023-01, repo pushed 2024-07, 202 stars
([negamartin/midly](https://github.com/negamartin/midly)). Reads and writes SMF, zero-copy,
`no_std`. Meta events are first-class, so marker/cue/tempo writing is direct. Dormant but
tiny and stable; the old alternatives are worse: [`rimd`](https://crates.io/crates/rimd)
has had one release, in 2016; [`wmidi`](https://crates.io/crates/wmidi) handles live MIDI
messages and not SMF files; [`midi_file`](https://crates.io/crates/midi_file) 0.2.0 (MIT,
pushed 2026-07-19) is explicitly for authoring, with a small API and few users.

Reading the licence column for the project: MIT/Unlicense crates impose nothing; Verovio's
LGPL-3.0 is compatible with a GPL-licensed app and adds a relinking obligation for an
MIT/Apache one. The same distribution argument the engine ADR has to make applies here, one
step earlier, so the decision should be recorded in the same place.

### 1.7 What flattening costs

Take a piece held as A B A C, where B plays four times with a different last chorus. Export
it to any of the three formats and the factored form has to become a linear sequence. What
survives and what does not:

- **Survives in all three:** the notes (MusicXML/MEI), the absolute timing of the played
  sequence (MIDI, or MEI via `<when>`), and one string per boundary.
- **Survives only in MusicXML, and only if the boundaries land on barlines:** a reader can
  re-derive *a* repeat structure from the barline pairs. It will not be the structure the
  app held: a forward/backward pair means a contiguous span, so A B A C needs two pairs and
  a per-iteration exception needs voltas. The `times` attribute lives on the backward
  repeat, never on a group.
- **Survives only in MEI:** the identity of the repeated unit and its relation to the
  expansion list. `<expansion plist="#A #A #B ...">` says which sections produce the
  performance, so the written form stays factored while the played form is explicit. Even
  here, a repeat count of four is written as four entries, not as an integer.
- **Lost everywhere:** the count as a first-class number, the difference between "the same
  section again" and "a copy of those measures" (after flattening, editing iteration three
  no longer edits iterations one and four), and the link from each iteration back to the
  region of the *single* recording it corresponds to. That last one is specific to this
  app: the audio contains one performance in one order, so a second iteration has no
  audio of its own. Flattening either duplicates a time range or invents one.
- **Manufactured by the process:** rounding. MusicXML needs integer `divisions` and measure
  boundaries; the markers in this app are click positions in seconds. Unless a tempo map
  and a bar grid exist, the export has to snap, and the snap is not recoverable.

There is a second-order cost worth naming in the spec. Once a flattened score exists, it
looks authoritative. Soundslice ships "Expand repeats" as a *display* transform precisely
because unrolled notation is worse to edit than the factored score, and it disables the
feature inside the notation editor
([Soundslice, expanding repeats](https://www.soundslice.com/help/en/player/advanced/17/expanding-repeats/)).
A track that only unrolls on demand keeps the editable artefact factored. The rule to carry
over: the factored form is the source, the expanded form is a projection with a defined
recomputation rule.

## Part 2 — How existing tools model this

### Sonic Visualiser

The model is panes and layers. A layer is one of a fixed set of kinds: time instants, time
values, notes, regions, boxes, text, images
([reference manual](https://www.sonicvisualiser.org/doc/reference/4.5/en/)). Time instants
are points with an optional label; regions have a value, a duration and an optional label;
the text layer holds labels "fixed to a particular position in time" appearing "at a
particular height on the layer", and is "intended for informal or descriptive annotations
that are not attached to other sorts of features". Data is imported from CSV/TSV or from
the `.svl` XML layer format, and the session (`.sv` or `.svl`) stores panes, layers, their
data, display properties and where each layer came from — but never the audio.

Worth copying: layers are cheap, homogeneous and independently addressable, and the session
records provenance next to the data. For this app that argues for storing each annotation
list as its own collection with a stated source, rather than one giant document tree, and
for keeping audio out of the project file.

Trap: there is no structural entity at all. A section is a region; a repeat is
unrepresentable; text annotations cannot be *about* something else. Anything resembling
"section B, chorus, played 4 times" has to be re-invented per user and per file, and every
layer is a separate navigation surface. This is the flat-marker-list model at its most
disciplined, and it is the model the structure ticket already rejected.

### Transcribe!

Markers come in three declared kinds — section, measure, beat — created with `S`, `M`,
`B`. A measure marker can be converted into a section marker after the fact, and a marker
can be given automatic subdivisions instead of materialising beat markers. Arbitrary events
("the place where a particular lyric or chord or note happens") go in Text Blocks. Loops
and positions are stored separately from markers, in their own list. The project file is a
small text file (`.xsc`) that pairs with an audio file by path and contains no audio
([FAQ 3](https://www.seventhstring.com/xscribe/faq3.html),
[overview](https://seventhstring.com/xscribe/overview.html)).

Worth copying: granularity as a property of a marker rather than a tree of containers;
subdivisions as a parameter rather than as generated data; loops and positions as named
entities distinct from markers (a loop is a practice object, not a structure); a project
file that references audio instead of embedding it; and the eminently cheap affordances —
mark while playing, equally-space a run of markers between two existing ones.

Trap: three fixed kinds is an enum, not a hierarchy, so the model cannot express a group
with a name, let alone a repeat count. Sections exist only as boundary points, which means
"play this section four times" has nowhere to live, and deleting the right marker silently
redefines a section. It is a very good navigation model and a dead end for structure.

### Soundslice

Notation-first, with the practice layer bolted on around it. Repeats are barline-attached
and carry an explicit playback count ("Soundslice will ask you how many times it should
repeat"), alternate endings take comma-separated numbers, and jumps follow the MusicXML
vocabulary ([repeats and
directions](https://www.soundslice.com/help/en/creating/notations/98/repeats-and-directions/)).
Loops are selections that snap to notes, rests and barlines, with a loop menu offering
count-in and "play loop only once"
([looping](https://www.soundslice.com/help/en/player/basic/4/looping/)). Clips are saved
bar ranges that open in focus mode, and they "must always begin and end on barlines"
([clips](https://www.soundslice.com/help/en/player/basic/302/clips/)). Personal artefacts —
practice log, clips, private notes, performances — live in a per-user notebook separate from
the score.

Worth copying: the display-time unroll; a repeat count attached to the thing that repeats;
and the split between the shared artefact (the score) and the private one (the notebook).
For a single-user v1 that split looks premature, but the seam is cheap to leave open.

Trap: everything is bar-quantised. That is fine for a notation product and wrong as a
foundation for an app whose structure is anchored on audio positions, since a click rarely
lands on a barline and a piece may have no bar grid at all.

### Cubase arranger track (and Logic's arrangement markers)

Cubase comes closest to the model in the structure ticket. Arranger events are named ranges
on the timeline; the *arranger chain* is an ordered list of those events, each row with a
Repeats column ("enter the number of repeats"), a Mode column (`Normal`, `Repeat Forever`,
`Pause After Repeats`) and a Counter column that "indicates which repetition of the event
is playing" during playback
([chain editing](https://www.steinberg.help/r/cubase-pro/15.0/en/cubase_nuendo/topics/arranger_track/arranger_track_arranger_chain_editing_c.html?contentId=1BZxN%7ErJObqpGeQzvrQb1Q),
[repeat modes](https://www.steinberg.help/r/cubase-pro/15.0/en/cubase_nuendo/topics/arranger_track/arranger_track_arranger_chain_repeat_mode_r.html)).
Logic's arrangement markers are the simpler cousin: named, resizable ranges on an
arrangement track, eight bars by default
([Apple](https://support.apple.com/guide/logicpro/add-arrangement-markers-lgcpb9f20ee5/mac)).

Worth copying: the chain is a *separate* ordered list, so repeats are data rather than
copies of the timeline; a repeat mode enum stays tiny; and the runtime shows the current
iteration, which is the affordance a transcriber actually needs while working on chorus 4.
The section identity is stable across the chain, which is what makes per-iteration
annotations possible.

Trap: in a DAW the chain is a playback device that replaces the timeline, and committing it
destroys the factorial. This app is the reverse case — the chain *is* the artifact — so the
commit/flatten command must be export-only.

### Audipo and the mobile practice players

Named marks on a track, jump to next/previous mark, speed and pitch control, and a
mark-to-mark loop that repeats the interval delimited by two marks. The detail worth
reading twice: every seek silently creates a temporary mark (green), which is not saved
unless promoted to a normal mark (yellow), and mark-to-mark loop mode ignores the temporary
ones ([playback screen
docs](http://devcice.com/audipo/android/ja/player-window.html),
[Play Store listing](https://play.google.com/store/apps/details?id=jp.ne.sakura.ccice.audipo)).

Worth copying: mark-to-mark loop as a transport mode over the marker list, and the fact
that a marker list alone is enough for a usable practice player.

Trap: transient auto-marks on navigation. It doubles the state of every marker and it
pollutes the list the user actually curated. This app should not create markers as a side
effect of seeking.

### The flat label file, as the interchange floor

Every waveform tool reads the same three columns: start, end, label — Audacity's label
tracks, Sonic Visualiser's CSV/TSV import, Transcribe's text blocks. It carries no
hierarchy and no semantics, and it costs almost nothing to emit. It is the one export that
is worth shipping on day one alongside the MIDI file.

## Part 3 — What the app should produce

Stated as decisions the spec can adopt:

1. **The project file is the source of truth, and it stores the factored form.** Named
   sections (id, label, start, end), an ordered chain of section references with a repeat
   count and a repeat mode, and annotations that point at section ids or at chain entries.
   No expanded copy of the chain is stored. This is MEI's `<expansion>` and Cubase's
   arranger chain, with the store/derive polarity chosen the safe way round.
2. **Expansion is a pure function.** `expand(chain) -> [SectionInstance { section_id,
   iteration, start, end }]` is deterministic, cheap, and recomputed on load. Playback,
   looping, keyboard navigation and every export consume it. Nothing else may hold a copy.
3. **v1 exports: own JSON, `.lab`/CSV, MIDI.** MIDI carries the tempo map (or SMPTE
   offsets when there is no reliable tempo), one `FF 06` marker per section instance or
   per unique section with an iteration suffix, and `FF 07` cue points for anything finer.
   `midly` writes all of it. Labels carry the marker list without structure.
4. **MusicXML becomes an export when, and only when, a bar grid exists.** Map sections to
   measures, emit `<rehearsal>` for section labels, `<barline><repeat>` + `<ending>` for
   contiguous repeats with per-iteration differences, `<harmony>` for the chord grid, and
   `<direction><words>` for annotations. When a boundary falls inside a measure, refuse and
   say which one: a silently snapped export is worse than none.
5. **MEI is the eventual lossless target, written by us.** The subset is small:
   `<section>` with `@label`/`@n`/`@when`, one or more `<expansion>` with `@plist`,
   `<ending>`, `<harm>`, `<annot>` with `@plist`/`@startid`/`@endid`, and `<when
   absolute abstype="s">` for audio anchors. That is `quick-xml` plus a validator, not a
   Verovio dependency, and it keeps the LGPL question out of the app binary.
6. **A flattened score is output only, and reproducible.** If a user wants the unrolled
   score, the app writes it from the factored form on demand. The reverse import is
   lossy by construction and should be documented as such.

What follows for the project-file schema ticket: the schema needs a section id, a chain
list with a repeat count and mode, an iteration-qualified key for annotations, and a place
for the tempo map — the last one being what makes both the MusicXML and the MIDI export
possible.

## What is still unverified

- Whether `musicxml` (or `acorde-io`) round-trips `<ending>` and `<sound>` without loss in
  practice. Needs a fixture test with a real file from MuseScore, one with voltas and a
  da capo, parsed and re-serialised.
- Whether a MusicXML export can be produced without a full bar grid by emitting an implicit
  single-measure structure, or whether that is a lie worth avoiding. MuseScore's and
  music21's behaviour on mid-measure repeats is the thing to check.
- How other software reads marker meta events with iteration suffixes in the name. MIDI has
  no place for an iteration field, so the encoding is a convention we would be inventing;
  worth checking what Reaper and Logic write for repeated section names.
- No listening or user test of mark-to-mark loop versus a chain-based loop. The Cubase-style
  chain is the better data model, but the cheap transport mode is what people use.

## Sources

- MusicXML 4.0, W3C Community Group Final Specification:
  [repeat](https://www.w3.org/2021/06/musicxml40/musicxml-reference/elements/repeat/) ·
  [ending](https://www.w3.org/2021/06/musicxml40/musicxml-reference/elements/ending/) ·
  [barline](https://www.w3.org/2021/06/musicxml40/musicxml-reference/elements/barline/) ·
  [sound](https://www.w3.org/2021/06/musicxml40/musicxml-reference/elements/sound/) ·
  [direction](https://www.w3.org/2021/06/musicxml40/musicxml-reference/elements/direction/) ·
  [harmony](https://www.w3.org/2021/06/musicxml40/musicxml-reference/elements/harmony/) ·
  [note](https://www.w3.org/2021/06/musicxml40/musicxml-reference/elements/note/) ·
  [backup](https://www.w3.org/2021/06/musicxml40/musicxml-reference/elements/backup/) ·
  [divisions](https://www.w3.org/2021/06/musicxml40/musicxml-reference/data-types/divisions/) ·
  [schema listing](https://www.w3.org/2021/06/musicxml40/listings/musicxml.xsd/)
- MEI Guidelines v5:
  [expansion](https://music-encoding.org/guidelines/v5/elements/expansion.html) ·
  [ending](https://music-encoding.org/guidelines/v5/elements/ending.html) ·
  [section](https://music-encoding.org/guidelines/v5/elements/section.html) ·
  [when](https://music-encoding.org/guidelines/v5/elements/when.html) ·
  [annot](https://music-encoding.org/guidelines/v5/elements/annot.html) ·
  [harm](https://music-encoding.org/guidelines/v5/elements/harm.html) ·
  [shared text/expansion chapter](https://music-encoding.org/guidelines/v5/content/shared.html)
- Verovio: [repetition expansion](https://book.verovio.org/advanced-topics/expansions.html) ·
  [upstream repository](https://github.com/rism-digital/verovio)
- Standard MIDI Files: [specification entry point (RP-001, MIDI.org)](https://midi.org/standard-midi-files-specification) ·
  [meta-event text and definitions](https://midimusic.github.io/tech/midispec.html) ·
  [meta-event table](https://www.recordingblogs.com/wiki/midi-meta-messages)
- Crates: [musicxml](https://crates.io/crates/musicxml) ·
  [musicxml docs](https://docs.rs/musicxml/latest/musicxml/) ·
  [hedgetechllc/musicxml](https://github.com/hedgetechllc/musicxml) ·
  [acorde-io](https://crates.io/crates/acorde-io) ·
  [midly](https://crates.io/crates/midly) · [negamartin/midly](https://github.com/negamartin/midly) ·
  [midi_file](https://crates.io/crates/midi_file) · [rimd](https://crates.io/crates/rimd) ·
  [wmidi](https://crates.io/crates/wmidi) ·
  [verovio](https://crates.io/crates/verovio) · [ro-ag/verovio-rs](https://github.com/ro-ag/verovio-rs)
- Sonic Visualiser: [reference manual 4.3/4.5](https://www.sonicvisualiser.org/doc/reference/4.5/en/)
- Transcribe!: [FAQ 3 (markers, text blocks, loops)](https://www.seventhstring.com/xscribe/faq3.html) ·
  [overview](https://seventhstring.com/xscribe/overview.html) ·
  [screenshots](https://www.seventhstring.com/xscribe/screenshots.html)
- Soundslice: [expanding repeats](https://www.soundslice.com/help/en/player/advanced/17/expanding-repeats/) ·
  [repeats and directions](https://www.soundslice.com/help/en/creating/notations/98/repeats-and-directions/) ·
  [looping](https://www.soundslice.com/help/en/player/basic/4/looping/) ·
  [clips](https://www.soundslice.com/help/en/player/basic/302/clips/) ·
  [notebook](https://www.soundslice.com/help/en/player/notebook/315/overview/) ·
  [expand-repeats announcement](https://www.soundslice.com/blog/97/new-expand-repeats-automatically-unfolds-repeated-music/)
- DAW structure models:
  [Cubase arranger chain editing](https://www.steinberg.help/r/cubase-pro/15.0/en/cubase_nuendo/topics/arranger_track/arranger_track_arranger_chain_editing_c.html?contentId=1BZxN%7ErJObqpGeQzvrQb1Q) ·
  [Cubase arranger chain repeat modes](https://www.steinberg.help/r/cubase-pro/15.0/en/cubase_nuendo/topics/arranger_track/arranger_track_arranger_chain_repeat_mode_r.html) ·
  [Logic arrangement markers](https://support.apple.com/guide/logicpro/add-arrangement-markers-lgcpb9f20ee5/mac)
- Audipo: [playback screen documentation](http://devcice.com/audipo/android/ja/player-window.html) ·
  [Play Store listing](https://play.google.com/store/apps/details?id=jp.ne.sakura.ccice.audipo)
