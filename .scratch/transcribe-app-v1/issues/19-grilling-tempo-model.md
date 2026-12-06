# Tempo: what the recording's tempo is, and how the app learns it

Type: grilling
Status: resolved
Blocked by: 05

## Question

Should the app hold a musical **tempo** for the piece at all, and where does the number come from?

Today the map says v1 has no tempo: the [multi-line waveform](08-prototype-multi-line-waveform.md)
dropped fixed bars precisely because there was no tempo to lay them against, and the
[project file](05-grilling-project-file-schema.md) only reserved room for a tempo map. The ask that
opened this ticket: automatic detection is wanted and considered indispensable, alongside tapping
the tempo and typing it.

That makes three different tempo-shaped numbers that the app must not confuse, and naming which is
which is the first thing to settle:

- the **source tempo** of the recording, a musical fact the piece has whether or not the app knows
  it (128 BPM, or "no stable tempo");
- the **target tempo** the user wants to hear;
- the **playback rate**, the transport's factor, which is the ratio of the two — and which
  [ticket 07](07-grilling-choose-the-engine.md) currently calls the factor and expresses as `0.5x`.

[`timestretch`](../research/timestretch-method.md) carries the
detection, in an `analysis` feature that is not an input to its DSP and not a dependency of its core:

- `analyze(&[f32], sample_rate)` returns a per-file artifact holding `bpm`, `beat_positions`,
  `downbeat_offset_samples`, `transient_onsets` with strengths, and per-band onset flux.
- `detect_beat_grid` returns a `BeatGrid` — `bpm`, `beats`, and `segments` when the tempo moves.
- Its own gates, on **synthetic percussive clicks only**: an F-measure of 0.85 or better at a
  ±70 ms tolerance for constant tempos from 65 to 150 BPM with no octave folding, a 120 → 132 BPM
  ramp tracked, a tempo step split into segments of ~122 and ~138, jitter survived, and 174 BPM
  declared octave-ambiguous on purpose. No real music, no album, no solo piano.
- The same pass yields key, loudness and band peaks, cacheable in a `.tsa` container validated
  against the audio's content hash — which is also the waveform peaks cache the app needs.

To settle, in this order:

1. **The repertoire is the crux.** The app is for transcribing piano by ear; the tracker is scored
   on click trains. On a Chopin nocturne, a rubato ballad, a solo intro, what does the app show?
   Is "no stable tempo" a first-class answer rather than a wrong number?
2. **What the tempo is attached to.** One number for the piece, one per part, or a map of segments
   with their times? Does a tempo map belong to the `Document` (undoable, part of the work) or to
   the `Session` (saved, never undone)? The [file schema](05-grilling-project-file-schema.md)
   reserved the room but decided neither.
3. **When detection runs.** On open, in the background, on an explicit command? What the workspace
   shows while it runs, and what it says when it finds nothing.
4. **How the user corrects it.** The octave error (87 vs 174, half vs double) is the failure the
   tracker's own tests concede. A double/halve button, a tap, a typed number? Is the correction
   stored as the truth, or is detection re-run on every load and the correction layered over it?
5. **Whether any of this is v1**, given that [the scope ticket](10-grilling-v1-scope-and-screens.md)
   has not answered it and the spec is not written.
6. **The dependency.** Take `timestretch-analysis` directly, or `timestretch` with `analysis` on?
   Either way the beats must come through our own type: [ADR-0006](../../../docs/adr/0006-no-third-party-type-crosses-the-player-seam.md)
   forbids a crate type in the `Document`, the `Session` and the project file, and only
   [ticket 07](07-grilling-choose-the-engine.md)'s two shipped engines matter for playback, so
   detection is available whatever engine the user runs — a point worth stating in the ADR.

Downstream: the bar-and-beat grid ([ticket 17](17-grilling-bar-and-beat-navigation.md)) needs the
answer to 2 and 4, and the rate's unit ([ticket 20](20-grilling-rate-entry-and-units.md)) needs 1
and 3 — a bpm display is meaningless without a source tempo behind it. The words this ticket picks
— tempo against rate, source against target — go into `GLOSSARY.md`.

## Comments

## Answer

The ticket opened with a tempo map of segments and closed without any tempo at all. Driving it
was Audipo: the transcriber marks the start of each part by ear and types how many bars it
lasts. Those two facts are enough. Reasoning in [ADR-0008](../../../docs/adr/0008-musical-time-is-derived-from-the-structure.md).

**Musical time is derived from the structure.** A `Part` carries `meter` and `bar_count`; a `Part
occurrence` carries its start timecode; the tempo of that pass is `bar_count × beats_per_bar /
duration`. Nothing stores a tempo, so nothing can contradict the boundaries. The bars are evenly
spaced between a part's start and the next part's start, so the comb closes by construction and
no error accumulates across parts. A `Variation` may override bar count and meter, which is what
makes it a variation rather than a new part.

**A part may be without a grid.** No bar count, no comb, no bars: notes sit at their timecodes.
That is how a rubato passage is represented — not with a tempo segment that models a slowing, but
by saying there is no grid. Fine rubato will want anchored beat markers some day; that is exactly
the segment map this ticket removed, so it waits.

**Editing.** Typing or tapping a tempo for a pass rewrites the start of the *next* pass so that
`bar_count` bars fit; changing the bar count moves no boundary and re-derives the tempo. Boundaries
already placed are never pushed along: the pass that gains time takes it from its immediate
neighbour, whose bar count stands and whose tempo is therefore recalculated.

**The pickup is a mark, not a boundary.** A part occurrence may carry a `pickup` timecode, earlier
than its start, from which the part is heard — the melodic lead-in at the tail of the previous
part. It moves no boundary and joins no grid, because a pickup *is* the tail of the previous bar.
Two playback commands: from the start, or with the pickup. Rejected: `pickup_beats`, an integer of
beats to subtract from the first bar — it asks the user to think in beats at the moment they are
looking at an attack, and an extra click costs less than that arithmetic. The first pickup of the
piece, before any part starts, has no part to hang from and belongs to the leading silence
(`Intro`, or no part at all).

**A tempo hint is a hint.** The `Document` may carry the piece's tempo as the user knows it. It
proposes the next marker's position when a part has no bar count yet, and fills the tempo readout
where no part covers the playhead. Wherever a part exists, the derived tempo wins. The "tempo of
the piece" shown in the interface is the average of the derived tempos, not the hint.

**Input.** The tap is a metronome's: median of the last 8 intervals rather than a mean (one fumbled
tap moves the mean, not the median), a run reset after 2 s of silence, phase taken from the first
tap, bounds 20–300 BPM, and the interval spread shown as a stability witness. It writes the tempo,
which means it moves a boundary as above.

**No stored provenance.** A detected value is discardable; a value the user defined is the truth
and detection never overwrites it. Nothing records whether a number was typed, tapped or detected,
so nothing in the file grows a `source` field — the same rule as "nothing derived is written".

**Detection survives, narrowed.** Blind beat tracking is out: marking is needed anyway, and the
tempo falls out of it. What remains is the question the transcriber actually asks — *how many bars
between these two boundaries?* — which is far easier to answer reliably. Two entries: a global tool
in the toolbar, run on a significant selection (or skipping the intro by itself), and a `Detect`
next to the tempo field in the structure panel, which proposes a bar count for a part already
marked, the metric coming from the part. Its worst failure is one bar too many or too few — the
octave error a tracker makes, visible on the comb and corrected by editing one integer.

**The seam.** `timestretch-analysis` (not `timestretch` with its `analysis` feature) sits behind
our own `TempoDetector` trait in `crates/engine`, returning our own `TempoProposal`; one
implementation in v1, no crate type crossing, as ADR-0006 requires. Its `BeatGrid` already
expresses "no tempo detected" (`beats` empty, `bpm == 0.0`) and carries `confidence` with
`is_confident()` / `is_usable()`, and `TempoCandidate { bpm, salience }` ranks the metrical
alternatives — which is what a double/halve correction should lean on when it is offered.

**No `.tsa`.** Its own container, `TSAF` magic, consolidates what we cache anyway (pre-analysis
artifact plus waveform peaks) and binds it by FNV-1a over the mono analysis signal; our project
file already binds the media by BLAKE3 over the file bytes, and the two never interoperate. The
cache stays ours, under `$XDG_CACHE_HOME`, content-addressed like the media. BLAKE3 over FNV-1a
for the reason that decided it: 256-bit and collision-resistant by design, non-cryptographic
64-bit for the other.

Deferred, out of this ticket: per-note timecodes and the exact audio/MIDI synchronisation they
exist for ([note entry](../map.md)); beat markers inside a bar; the pitch interfaces (transposition
in semitones, fifths, octaves) which belong to tickets 07 and 20.

Vocabulary in `GLOSSARY.md` (`Bar`, `Beat`, `Meter`, `Tempo`, `Grid`, `Pickup`, `Tempo hint`);
ADR-0008 records the model, ADR-0004 is amended where it said per-pass tempo drift is stored.
