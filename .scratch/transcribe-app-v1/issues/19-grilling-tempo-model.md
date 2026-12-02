# Tempo: what the recording's tempo is, and how the app learns it

Type: grilling
Status: claimed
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
