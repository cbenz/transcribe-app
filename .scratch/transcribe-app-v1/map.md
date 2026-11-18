# Map — Transcribe App v1

## Destination

`docs/spec/v1.md`: the v1 specification of a free software desktop app that transcribes
music by ear — a *work player*: open audio, slow it down, transpose it, read a multi-line
waveform, mark the structure (A/B/A/C with dynamic repeats), navigate by keyboard, loop a
cell, save the project. The specification names the domain types and the project file
schema, not only prose. A builder can execute it without re-deciding anything.

The route runs through one decision the spec depends on: which time-stretch engine to use,
established by a desktop bench.

## Notes

- Target: desktop, Rust. Android later; the toolkit must not exclude it (GPUI does).
- Bench UI: `egui`/`eframe`. Repo is a cargo workspace: `crates/engine`,
  `crates/stretch-bench`, and `crates/app` later.
- Fresh code. `~/Dev/perso/transcrinote` is archived read-only: mine its *ideas*
  (app command registry, command palette, undo/redo, multi-line waveform, timecode
  editing), never its files.
- Python has no role in the app; offline analysis scripts may live in `tools/`.
- Repository artefacts are written in English; the conversation is in French.
- Skills to consult: `grilling` + `domain-modeling` for decision tickets, `research` for
  fact tickets, `prototype` for the UI questions, `codebase-design` when the model hardens.
- The data model must leave room for what follows v1 (tempo, chord grids, notes, tags)
  without pretending to design it now.
- Time-stretch target: usable down to 0.1x on solo piano without warble or smeared
  transients. The engine decides more than the UI does.
- Free software only, no paid licence. GPL engines (Rubber Band) are acceptable; the
  distribution consequence belongs in the ADR that picks the engine.
- Facts already gathered: [Rust time-stretch engines survey](issues/01-research-rust-time-stretch-engines.md),
  [Rust GUI toolkit survey](issues/02-research-rust-gui-toolkits.md).

## Decisions so far

- [Rust time-stretch engines survey](issues/01-research-rust-time-stretch-engines.md): Signalsmith Stretch (MIT) is the front runner, Rubber Band (GPL) second, Sonic is speech-only, Bungee's Rust binding is archived.
- [Rust GUI toolkit survey](issues/02-research-rust-gui-toolkits.md): egui/eframe recommended and has an official Android target; GPUI has none; Slint is the fallback if egui's look becomes the problem.
- [Marker and structure model](issues/03-grilling-marker-and-structure-model.md): the mark is the truth and a span is an attribute of its opening mark; the structure is a business object of occurrences tiling the whole file, not a marker layer; repeats are not stored, `Form` is a derived display summary. Vocabulary in `GLOSSARY.md`, reasoning in ADR-0001 and ADR-0002.
- [Semantic export formats and existing structure models](issues/12-research-semantic-formats-and-structure-models.md): MEI is the only format that keeps written form and execution order apart; MusicXML cannot even pair a forward repeat with its backward; Cubase's arranger chain is the closest existing model of a named, repeated structure.
- [Objective metrics for slowdown quality](issues/11-research-objective-slowdown-metrics.md): no published scalar predicts perceived quality, so the bench reports a named vector — warble as periodic FM in cents, three transient ratios — and ranks nothing on kurtosis.
- [Commands, shortcuts and undo/redo](issues/04-grilling-commands-shortcuts-undo.md): one command table dispatched by a single function, undo as document snapshots, and a hard line between the `Document` (the work, undoable) and the `Session` (playhead, rate, loop, selection, saved but never undone). Shortcuts live in a user settings file holding overrides only, remapped from the interface. Reasoning in ADR-0003. Internationalisation carved out to ticket 15.

## Not yet specified

- Tempo inference and re-alignment, especially gradual tempo change: the mechanism is
  unclear. Net tempo changes anchored to a marker are the easy half.
- Chord grid editor, and how a grid attaches to a structure — with per-chorus exceptions.
- Note entry: rhythm by clicking on the waveform or the spectrum then quantising; how the
  notes are represented (a small text language vs a UI widget); what the export gives up
  when the source is factored with repeats.
- Spectrogram: in-app or separate view, and what it must show to help locate notes.
- YouTube synchronisation, and whether opening a URL is part of v1 at all. yt-dlp as an
  optional dependency if it is.
- Phrase tags (key-value) and the catalogue of phrases across pieces.
- Multi-track presentation: which tracks exist, in which order, how they stack, and
  whether the "ateliers" are separate modes.
- A command inspector: a mode where clicking any control reveals the command behind it and
  offers to set its shortcut, replacing the copy-the-id-then-filter-in-settings detour. The
  `command_button` helper already records each command's rect, which is the prerequisite; the
  mode itself is out of v1.
- Chorded and double-tap bindings (`Shift Shift`), the latter possibly as a modifier for
  navigating between `Mark`s. Out of v1; the binding schema would have to grow a modifier
  state machine.

## Out of scope

- Internal extension/scripting language, in the manner of Blender. Belongs to a later
  effort; preference already noted against Python and Lua by default.
- Shared web platform with user accounts and community corrections. Carries copyright
  exposure and belongs to its own effort.
- Chord chart authoring, formatting and publishing, including OpenCordCharts (fork-based
  database of charts, notes in `~/Notes/projects/ideas/opencordcharts.md`). The transcription
  app keeps the chord sequence flat for now.
- Score OCR from images or video (`video-to-sheet-music`), stem separation models, the
  mobile app with Game Boy-style note entry, blog and article generation.
