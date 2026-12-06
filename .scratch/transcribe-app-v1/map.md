# Map — Transcribe App v1

## Destination

`docs/spec/v1.md`: the v1 specification of a free software desktop app that transcribes
music by ear — a *work player*: open audio, slow it down, transpose it, read a multi-line
waveform, mark the structure (A/B/A/C with dynamic repeats), navigate by keyboard, loop a
cell, save the project. The specification names the domain types and the project file
schema, not only prose. A builder can execute it without re-deciding anything.

The route runs through two decisions the spec depends on, established by a desktop bench: which
time-stretch engines the app ships and how the user chooses between them, and what owns the
transport those engines plug into.

## Notes

- Target: desktop, Rust. Android is out of the toolkit question: if it ever matters, it gets a
  native app. The toolkit must not be chosen for mobile.
- Bench UI: `egui`/`eframe`, and the repo is a cargo workspace: `crates/engine`,
  `crates/stretch-bench`, and `crates/app` later. The bench keeps egui because it already runs;
  the app is gpui-kit ([Toolkit choice by prototype](issues/21-prototype-choose-the-gui-toolkit.md),
  ADR-0007).
- A shell ported into a prototype must be **tryable**: launch it, drag a tab, redock it, resize a
  split, relaunch and find the layout. A screenshot is not an answer about a dock.
- Fresh code. `~/Dev/perso/transcrinote` is archived read-only: mine its *ideas*
  (app command registry, command palette, undo/redo, multi-line waveform, timecode
  editing), never its files.
- Python has no role in the app; offline analysis scripts may live in `tools/`.
- Repository artefacts are written in English; the conversation is in French.
- Skills to consult: `grilling` + `domain-modeling` for decision tickets, `research` for
  fact tickets, `prototype` for the UI questions, `codebase-design` when the model hardens.
- Tempo is in scope, asked for as indispensable, but not as a stored number: the transcriber marks
  where each part starts and how many bars it holds, and **the tempo is derived from the
  boundaries** (ADR-0008). Automatic detection is narrowed to counting the bars between two given
  boundaries, on explicit command. The playback rate is stated in BPM, in percent or as a ratio.
  Tickets [19](issues/19-grilling-tempo-model.md) and
  [20](issues/20-grilling-rate-entry-and-units.md).
- Standing requirement, whatever the tempo model lands on: **play from a mark starts exactly at
  that mark's timecode**, sample-exact, no rounding and no pre-roll. Audipo rounds and the error
  is audible. The workflow that uses it is
  [structure entry](issues/24-grilling-structure-entry.md).
- The data model must leave room for what follows v1 (chord grids, notes, tags) without
  pretending to design it now. Tempo was on that list and has graduated into tickets 19 and 20.
- Time-stretch target: usable down to 0.1x on solo piano without warble or smeared
  transients. The engine decides more than the UI does, which is why the engine is a user
  preference rather than a build-time choice (ADR-0005).
- Free software only, no paid licence. GPL engines (Rubber Band) are acceptable; the
  distribution consequence belongs in the ADR that picks the engine set.
- Facts already gathered: [Rust time-stretch engines survey](issues/01-research-rust-time-stretch-engines.md),
  [Rust GUI toolkit survey](issues/02-research-rust-gui-toolkits.md),
  [`timestretch`'s method](issues/17-research-timestretch-method.md) — which already read the crate
  but not its optional `analysis` feature (beats, tempo segments, downbeats, key, peaks); that
  feature is summarised in [ticket 19](issues/19-grilling-tempo-model.md).

## Decisions so far

- [Rust time-stretch engines survey](issues/01-research-rust-time-stretch-engines.md): Signalsmith Stretch (MIT) is the front runner, Rubber Band (GPL) second, Sonic is speech-only, Bungee's Rust binding is archived.
- [Rust GUI toolkit survey](issues/02-research-rust-gui-toolkits.md): egui/eframe recommended and has an official Android target; GPUI has none; Slint is the fallback if egui's look becomes the problem. **Reopened and overruled by [Toolkit choice by prototype](issues/21-prototype-choose-the-gui-toolkit.md)**: the Android ground was dropped, path stroke and gradients now exist in GPUI, the live GPUI line ships through `gpui-pre` snapshots, and `gpui-kit` covers the shell egui leaves to the app.
- [Marker and structure model](issues/03-grilling-marker-and-structure-model.md): the mark is the truth and a span is an attribute of its opening mark; the structure is a business object of occurrences tiling the whole file, not a marker layer; repeats are not stored, `Form` is a derived display summary. Vocabulary in `GLOSSARY.md`, reasoning in ADR-0001 and ADR-0002.
- [Semantic export formats and existing structure models](issues/12-research-semantic-formats-and-structure-models.md): MEI is the only format that keeps written form and execution order apart; MusicXML cannot even pair a forward repeat with its backward; Cubase's arranger chain is the closest existing model of a named, repeated structure.
- [Objective metrics for slowdown quality](issues/11-research-objective-slowdown-metrics.md): no published scalar predicts perceived quality, so the bench reports a named vector — warble as periodic FM in cents, three transient ratios — and ranks nothing on kurtosis.
- [Multi-line waveform view](issues/08-prototype-multi-line-waveform.md): the piece is a stack of lines at **one global time scale** (`px/s`), with part changes as the default line break and Continuous as the fallback before a structure exists; fixed bars dropped (no tempo in v1) — **the bar half is reopened by [ticket 17](issues/17-grilling-bar-and-beat-navigation.md) and the tempo half by [ticket 19](issues/19-grilling-tempo-model.md)**. Two zoom factors, `px/s` and `px per line`; `Fit piece` moves both, `z` fits the selection, the app opens fitted, and `ctrl+wheel` anchors the row under the pointer (no horizontal pan, so no horizontal anchor). Selection and loop are one amber range, drawn as a segment-built outline across lines, `Brackets` by default; playhead is a white triangle and line overhanging the block gap; marks are beads with a bevel. Blocks is the default look with Sorbet parts on GitHub dark/light themes; `Intro`/`Outro` neutral and `Ignored` veiled; line numbers off. The right rail is a fixed-width minimap acting as a scrollbar, not a seek surface. Prototype kept as primary source in `crates/waveform-prototype`, no code promoted.
- [Commands, shortcuts and undo/redo](issues/04-grilling-commands-shortcuts-undo.md): one command table dispatched by a single function, undo as document snapshots, and a hard line between the `Document` (the work, undoable) and the `Session` (playhead, rate, loop, selection, saved but never undone). Shortcuts live in a user settings file holding overrides only, remapped from the interface. Reasoning in ADR-0003. Internationalisation carved out to ticket 15.
- [What `timestretch` computes and where it stands](issues/17-research-timestretch-method.md): a multi-resolution phase vocoder with an onset splitter and grain synthesis, pure Rust and MIT, whose real edge is player plumbing (`StreamSession` owns seek, loop, position, latency) but whose attack placement at 0.1x is the weakest of the three and which has no formant stage; Rubber Band's CLI is its own quality bar, and no independent measurement of it exists yet.
- [Choose the time-stretch engine](issues/07-grilling-choose-the-engine.md): v1 ships **several engines** and the user picks one in the preferences; the set is Signalsmith Stretch and timestretch, SoundTouch dropped, Rubber Band declined for GPL but kept in the bench. App stays MIT. Factor: slider 0.1x–2x (configurable later), exact value typeable, hard bounds 0.05x–4x in the `Session`, nothing promised below 0.25x. Pitch goes through the chosen engine's own stage, never a separate engine; formants only where an engine has them. The app owns the `Player` seam, no crate type crosses it. ADR-0005 and ADR-0006. The default engine waits on ticket 18.
- [Project file schema](issues/05-grilling-project-file-schema.md): one pretty-printed JSON file, `<audio stem>.transcribe`, with three blocks — `document` (undoable), `session` (never undone), `media` (a relative path, an absolute path, a size and a BLAKE3 hash). The structure is stored factored: a `Group` carries the pattern's part slots with no timecode, a `Group occurrence` carries the times of one pass, and a pass that matches no pattern stands alone with `group: null` — so a group occurrence cannot contradict its group. Nothing derived is written: no repeat count, no `form`, no peaks (content-addressed cache in `$XDG_CACHE_HOME`), no `next_id` (recomputed as `max + 1`). Ids are `u64`, one namespace, never reused in a session. Pitch correction is stored in cents beside the session's transposition. Reasoning in ADR-0004, which amends 0001 and overrules the polarity research 12 recommended.

- [Workspace layout](issues/09-prototype-workspace-layout.md): one canvas and one view (the ticket 08 stack; a mono-line view was built and dropped, so v1 never pans horizontally and time always wraps into lines); tracks are rows inside each line — chords at the top of the part's card, marks as labelled beads on the waveform, no lane per layer, no spectrum row, part colours mutable to one neutral; the document is a resizable **Panel**, never a mode, with two views (structure by part, lists of marks) and the palette as the command surface. Mark and structure editing in the panel is ticket 16. Vocabulary in `GLOSSARY.md` (`Panel`), primary source in `crates/waveform-prototype`.

- [Toolkit choice by prototype](issues/21-prototype-choose-the-gui-toolkit.md): the app is built on **gpui-kit** (GPUI + `gpui-base` + `gpui-component`), reasoning in ADR-0007. The shell is shipped rather than written — dock, palette and keymap file in ~700 lines against 4,687 for the egui arm; the drawing model holds (30–83 primitives a frame, 1.5–3.6 ms of geometry build); the four disqualifiers from ticket 02 became green tests, joined by drag-to-select and the dock's layout round-trip. Both prototypes stay as references, no code promoted. Taken without a real-GPU frame time and without the author's hour on both builds. Follow-ups: the shortcuts file now contradicts ADR-0003 ([ticket 22](issues/22-grilling-shortcuts-file.md)), and the kit version `crates/app` starts on (0.11 here, guides tracking 0.12) belongs to the ticket that creates it.

- [Tempo: what the recording's tempo is, and how the app learns it](issues/19-grilling-tempo-model.md): **musical time is derived from the structure**, nothing stores a tempo (ADR-0008, amending ADR-0004). A `Part` carries its `meter` and `bar_count`, a `Part occurrence` its start timecode, and the tempo of that pass is the division of the two — so a part played slower the third time reads as slower for free, the comb closes by construction, and no error accumulates across parts. A part without a bar count has **no grid** (rubato: notes by timecode). Typing or tapping a tempo rewrites the *next* pass's start; changing the bar count moves no boundary; a placed marker is never pushed along. The **pickup** is an optional mark attached to a part occurrence, earlier than its start, moving no boundary and joining no grid — playback starts with or without it, and `pickup_beats` was rejected for making the user count beats while looking at an attack. A **tempo hint** on the document proposes and displays only; wherever a part exists the derived tempo wins. Detection survives narrowed to "how many bars between these boundaries", on explicit command (a toolbar tool on a selection, a `Detect` per part in the structure panel), behind our own `TempoDetector` trait in `crates/engine` over `timestretch-analysis`; no `.tsa`, no FNV-1a, the cache stays ours and BLAKE3-keyed. The tap is a metronome's: median of the last 8 intervals, cold after 2 s, 20–300 BPM. Vocabulary in `GLOSSARY.md` (`Bar`, `Beat`, `Meter`, `Tempo`, `Grid`, `Pickup`, `Tempo hint`). Structure entry is [ticket 24](issues/24-grilling-structure-entry.md).

## Not yet specified

- Chord grid editor, and per-chorus exceptions: the grid itself now belongs to the part (ticket 09), so what is left is how it is edited, and how one occurrence departs from its part's grid.
- Note entry: rhythm by clicking on the waveform or the spectrum then quantising; how the
  notes are represented (a small text language vs a UI widget); what the export gives up
  when the source is factored with repeats.
- Spectrogram: in-app or separate view, and what it must show to help locate notes. A score or
  note grid under the waveform, shown only on zoom, is the alternative the workspace prototype
  left open; it dropped its fake spectrum row, which earned nothing.
- YouTube synchronisation, and whether opening a URL is part of v1 at all. yt-dlp as an
  optional dependency if it is.
- Multi-cursor playback: a primary cursor and derived cursors sharing one offset, the way a
  code editor shows several carets, so several passages play together. Raised from the waveform
  prototype; it changes the session model and what "loop a cell" means.
- Opus decoding: symphonia 0.6 has none, so `.opus` files cannot open. A decoder choice (or an
  ffmpeg sidecar) belongs to the spec.
- Phrase tags (key-value) and the catalogue of phrases across pieces.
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
