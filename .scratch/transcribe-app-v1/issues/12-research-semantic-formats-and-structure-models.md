# Semantic export formats and existing structure models

Type: research
Status: resolved
Blocked by: —

## Question

What should the app produce at the end, and what can be learned from how existing tools model
markers and structures?

Two halves:

- Formats: MusicXML vs MEI vs MIDI — what each carries of rhythm, repeats, chords and
  annotations; which Rust crates read and write them; what is lost when a factored piece with
  dynamic repeats is flattened on export.
- Existing models: how Sonic Visualiser, Soundslice, Transcribe! and Audipo-shaped tools
  structure marker lists, sections, repeats and labels; which of their choices are worth
  copying and which are traps.

## Answer

See [research/semantic-formats-and-structure-models.md](../research/semantic-formats-and-structure-models.md).

Formats. MusicXML 4.0 carries rhythm, chords (`<harmony>`) and annotations, but repeats are
barline ornament: `times` exists only on a backward repeat outside an ending, and nothing
pairs a forward with its backward — Verovio has to *infer* play order, "simple patterns only".
MEI 5 is the only one that separates written form from execution order (`<expansion plist>`,
several kept side by side), anchors a section on real time (`<when absolute abstype>`), and
annotates a group of events. MIDI gives ticks, a tempo map, `FF 06` section markers and cue
points: an instant and a string, no structure. Crates: `musicxml` 1.1.2 (MIT) and `midly`
(Unlicense) exist; there is no MEI parser in Rust, only Verovio through FFI (LGPL-3.0 C++).
Flattening loses the identity of the repeat and the counter as data, and gains rounding:
MusicXML wants integer divisions and barlines where our markers are clicks in seconds.

Existing models. Sonic Visualiser stores flat homogeneous layers and cannot make an
annotation *about* something. Transcribe! has marker granularity as a property
(section/bar/beat) but three fixed types and no named group, hence no repeat count. Soundslice
treats "expand repeats" as a display transform and quantises clips to barlines. Cubase's
arranger chain is the closest model: an ordered chain separate from the timeline, with
Repeats, Mode and Counter columns. Audipo's mark-to-mark loop is a transport mode, and its
temporary marks are a trap to avoid.

The proposals the report ends on (factored JSON as master, a pure `expand(chain)`, v1 exports
of JSON + `.lab`/CSV + MIDI, MusicXML only once a bar grid exists) are proposals: they are
settled in [Marker and structure model](03-grilling-marker-and-structure-model.md) and
[Assemble docs/spec/v1.md](13-grilling-assemble-the-spec.md), not here.
