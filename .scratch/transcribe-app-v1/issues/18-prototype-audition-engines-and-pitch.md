# Audition the engines and their pitch stages

Type: prototype
Status: open
Blocked by: —

## Question

Which engine is the default, does Rubber Band earn a place back in the set, and is formant
preservation worth exposing?

[Ticket 07](../issues/07-grilling-choose-the-engine.md) settled that the app ships several engines
and the user picks one; it could not settle the default, because that is an ear verdict. Rubber
Band is out of the v1 set on licence grounds alone, and the same audition decides whether that is
right. Formant preservation exists only on Signalsmith — `timestretch` declares it out of scope —
so whether it is exposed as a setting is decided here too.

Extend `crates/stretch-bench`, whose engines already sit behind one trait:

- A semitone control beside the factor slider, −12…+12, driving each engine's own pitch stage in
  the same pass as the stretch. Signalsmith has `set_transpose_factor_semitones`; Rubber Band has
  `set_pitch_scale`; timestretch has `Parameters { pitch, .. }` with the joint bound
  `0.25 <= pitch / tempo <= 32`.
- A formant toggle, shown only for engines that have one (Signalsmith:
  `set_formant_factor(1.0, compensate_pitch)`; Rubber Band: `FORMANT_PRESERVED`). Hidden, not
  greyed, where the engine has no such stage, so the bench does not advertise a difference that is
  not there.
- Pitch accuracy in cents on the tone battery: the warble module already estimates static error
  against a known tone, so transposition just compares against the transposed nominal.
- The existing A/B and the existing named vector, unchanged: the other metrics measure stretch
  artefacts and have nothing to say about a static pitch shift.

Then the listening protocol, and the answer is whatever the author hears:

1. Stretch, on the three bench windows (12 s, 45 s, 100 s), at 0.5x, 0.25x and 0.1x, Signalsmith
   against timestretch, then against Rubber Band. Named artefacts only: bass wobble (Signalsmith
   12.5 dB of modulation and 76 cents of 3.6 Hz warble on a 110 Hz tone at 0.1x), attack placement
   (timestretch keeps 0.62, Rubber Band 0.81), graininess (timestretch +1.6 dB, Rubber Band +3 dB,
   Signalsmith +7.6 dB at 0.1x).
2. Pitch, at 1.0x, +2, +5 and −3 semitones, on a passage with piano bass and on a dense chord
   passage: which engine, and on Signalsmith whether formant preservation on or off sounds like a
   piano transposed rather than a tape sped up.

## Answer

<!-- to be taken by ear; the verdict names the default engine, Rubber Band's fate, and whether the
formant setting is exposed -->
