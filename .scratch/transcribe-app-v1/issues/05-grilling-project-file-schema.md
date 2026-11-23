# Project file schema

Type: grilling
Status: resolved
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

## Working notes

Six rounds. What each settled:

1. **Container and discipline.** One pretty-printed JSON file, atomic write, `.bak`. An integer
   `format` that refuses anything newer, migrations chained on load, unknown keys refused. Media
   referenced by relative path, absolute path, size and content hash.
2. **Missing or replaced audio.** The project opens in a degraded state; a relocation check
   re-verifies the hash; a duration drift beyond 0.5 s is a warning, never a silent rewrite.
3. **Identifiers.** `u64`, one namespace, typed newtypes, never reused within a session. A
   stored `next_id` was proposed and then dropped: it can be wrong, so it is recomputed at load
   as `max(id) + 1` and lives in memory only.
4. **Peaks and analysis caches.** Never in the project. Content-addressed in
   `$XDG_CACHE_HOME/transcribe/<kind>/`, keyed by the audio's hash, so a moved file keeps its
   waveform — what Audipo does with a MediaStore id, we get from the hash.
5. **The `Group`.** The flat `Occurrence` list of ticket 03 could not express "edit the second A
   once, every pass follows". A `Group` holds the pattern (ordered part slots, no timecode); a
   `Group occurrence` holds the timecodes of one pass. A structurally different pass is either a
   new `Group` or a standalone occurrence with `group: null`.
6. **Vocabulary.** `Part` is the chord-grid word (Wikipedia, *Chord chart* § Grid notation);
   `section` stays out. `Structure` is the tiling of the recording, `Form` is the derived
   sequence of part names — A A B A. Pitch correction is stored in cents, not semitones or
   percent, so that it composes exactly with the session's transposition.

## Answer

A single JSON file, three top-level blocks, and two levels of structure — the pattern and the
pass. Reasoning in [ADR-0004](../../../docs/adr/0004-the-file-stores-the-factored-structure.md).

```json
{
  "format": 1,
  "app_version": "0.1.0",

  "media": {
    "relative_path": "Erroll Garner - Like It Is.m4a",
    "absolute_path": "/home/…/Music/Transcription/Erroll Garner - Like It Is.m4a",
    "size_bytes": 18765432,
    "content_hash": "blake3:9f2c41d0…",
    "duration_secs": 145.8,
    "sample_rate": 44100
  },

  "document": {
    "parts": [
      { "id": 1, "name": "A",  "colour": "#2563eb", "type": "normal", "tags": [], "variant_of": null },
      { "id": 2, "name": "B",  "colour": "#f59e0b", "type": "normal", "tags": [], "variant_of": null },
      { "id": 3, "name": "A′", "colour": "#10b981", "type": "normal", "tags": [], "variant_of": 1 },
      { "id": 4, "name": "C",  "colour": "#ef4444", "type": "normal", "tags": [], "variant_of": null }
    ],

    "groups": [
      { "id": 2, "name": null,
        "slots": [ { "part": 1 }, { "part": 1 }, { "part": 2 }, { "part": 1 } ] }
    ],

    "group_occurrences": [
      { "id": 40, "group": 2, "name": "Theme",
        "parts": [ { "start": 0.0 }, { "start": 8.1 }, { "start": 16.2 }, { "start": 24.3 } ] },
      { "id": 41, "group": 2, "name": "Chorus 1",
        "parts": [ { "start": 32.4 }, { "start": 40.5 }, { "start": 48.6 }, { "start": 56.7 } ] },
      { "id": 42, "group": null, "name": "Break orchestral",
        "parts": [ { "part": 4, "start": 64.8 }, { "part": 4, "start": 72.9 } ] },
      { "id": 43, "group": 2, "name": "Chorus 2",
        "parts": [ { "start": 81.0 }, { "start": 89.1 }, { "start": 97.2 }, { "start": 105.3 } ] },
      { "id": 44, "group": null, "name": "Ending",
        "parts": [ { "part": 1, "start": 113.4 }, { "part": 1, "start": 121.5 },
                   { "part": 2, "start": 129.6 }, { "part": 3, "start": 137.7 } ] }
    ],

    "layers": [
      { "id": 5, "name": "Phrases to work on", "colour": "#10b981",
        "marks": [ { "id": 90, "at": 12.3, "end": null, "label": null, "tags": [] },
                   { "id": 91, "at": 44.0, "end": 52.0, "label": "difficult run", "tags": [] } ] }
    ],

    "pitch_map": []
  },

  "session": {
    "playhead": 0.0,
    "rate": 1.0,
    "transposition": 0.0,
    "loop": { "start": 32.4, "end": 64.8 },
    "selection": null,
    "zoom": 1.0,
    "layer_visibility": { "5": true }
  }
}
```

### The rules

1. **Three blocks, three owners.** `document` is what undo moves, `session` is where the user
   stands and is never undone (ADR-0003), `media` is neither and is never rewritten by editing.
   The file makes the boundary of ADR-0003 visible instead of leaving it to the code.
2. **Identifiers.** `u64`, one namespace shared by parts, groups, occurrences, layers and marks,
   wrapped in a typed newtype. Never reused within a session. Recomputed at load as
   `max(id) + 1`; nothing is stored.
3. **Time is `f64` seconds on the media clock, everywhere.** No duration is stored anywhere: the
   end of a part occurrence is the start of the next, and the last one ends with the media. There
   is no `structure_end`.
4. **A group occurrence cannot lie about its group.** When `group` is present, `parts` carries
   exactly one entry per slot, in slot order, each with `start` and an optional `label`, and no
   `part` field: the part comes from the slot. When `group` is absent, every entry carries `part`
   and `start`. Attaching a group and then editing its content is unrepresentable, not merely
   forbidden.
5. **Nothing derived is stored.** No repeat count, no chain, no `form`. `form(occurrence)` — the
   sequence of part names, A A B A — is computed from the parts; `chart(group)` is the pattern
   without any timecode. Both are recomputed on load, never written.
6. **Pitch has two homes.** `session.transposition` is listening comfort (semitones, undoable
   never); `document.pitch_map` is a correction that belongs to the work — a list of steps
   `{ at, cents }`, empty meaning zero everywhere, undoable and saved.
7. **The file never carries derived data.** Peaks and spectrograms live in
   `$XDG_CACHE_HOME/transcribe/<kind>/<hash>-<params>`, content-addressed, disposable, rebuilt on
   demand, never in the project and never in the audio's folder.
8. **The reader is strict.** `format` is an integer; a higher one is refused with a message; a
   migration chain runs on load and the file is only rewritten when the user saves; unknown keys
   are errors. No downgrade path.

### The audio

`media` holds a relative path (the project and its audio move together), an absolute path (the
project moves), the size and a BLAKE3 hash of the file's bytes. Two paths, because either can
break alone; a hash, because neither tells "moved" from "replaced by a namesake", and the
document's positions are seconds that a wrong file makes silently false.

When the audio is missing the project still opens: the document is intact, the timeline is drawn
from `media.duration_secs`, the waveform is empty, and a persistent banner offers *Locate…*. A
relocated file is re-hashed. A hash mismatch warns and changes nothing. A duration drift beyond
0.5 s produces a warning naming both durations, again changing nothing. Opening, closing and
saving never rewrite a timing.

### The file itself

`<audio stem>.transcribe`, beside the audio, plain JSON inside — the extension is ours, the
content stays diffable (as REAPER's `.rpp` does). *Save as…* is available. Writing goes to a
temporary file and is renamed into place, keeping one `.bak` of the previous version; nothing
else is versioned. A file association (`.desktop` and MIME type) is packaging work, not schema,
and belongs with the release.

### Deliberately absent

- A chain of sections with repeat counts, and any expansion field — the polarity [research
  12](12-research-semantic-formats-and-structure-models.md) recommended; overruled in ADR-0004.
- A stored `next_id`, a stored `form`, a stored peak cache, a `structure_end`.
- Key bindings: user-scoped settings, never in the project (ticket 04).
- Tempo map, chord grid, notes: they arrive with `format: 2`, when they exist. A reserved empty
  field promises a feature the app does not have.

### Handed to other tickets

- **Screens (10)**: where *Save as…*, the modified flag and the relocation banner surface; the
  shape of `session.selection`, stored here as a time range `{ from, to }` because v1 selects a
  cell to loop.
- **Multi-line waveform (08)**: the peak bucket resolution that goes into the cache key.
- **Spec (13)**: this schema is the one `docs/spec/v1.md` carries.

Context from ticket 09, recorded when it was resolved: the width and the side (right, bottom,
hidden) of the **Panel** belong in the user settings file with the key bindings, not in the
project's saved `Session`, because they say how this reader likes their window rather than
anything about the work. The session keeps what is about *where the user is in this piece*:
playhead, rate, transposition, loop, selection, zoom, layer visibility.
