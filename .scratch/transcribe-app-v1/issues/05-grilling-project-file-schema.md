# Project file schema

Type: grilling
Status: claimed
Blocked by: 03, 04

## Question

What is the project file?

Decide the serialisation format (JSON is the working assumption), the version field and the
migration rule, and — the part that matters — what the schema must already accommodate for
what follows v1: tempo map, chord grids, notes, phrase tags, per-chorus exceptions, media
references (a path? a hash? both?).

Also: what happens when the audio file moves or disappears, and whether the project embeds
anything (waveform peaks, analysis caches) or derives everything on load.

Prior reading: [Semantic export formats and existing structure models](12-research-semantic-formats-and-structure-models.md)
— MEI's `<expansion>`, Cubase's arranger chain and Transcribe!'s marker granularity are the
reference points.
