# Choose the time-stretch engine

Type: grilling
Status: resolved
Blocked by: 06

## Question

Which engine does v1 ship, and what does that commit us to?

Read the bench report together: the author's blind A/B verdict decides, the objective
measurements only rank. Then settle the consequences:

- The lowest stretch factor v1 claims to support, and what the UI does below it.
- Pitch shift: a separate engine or the chosen one's own pitch stage? Formant handling?
- The licence consequence and how it constrains distribution, recorded as an ADR.
- The fallback if the chosen engine is abandoned upstream.

## Answer

2026-12-01 — the question changed shape before it was answered: v1 does not choose *one* engine.

**The set.** v1 ships several engines, and the user picks one at a time in the preferences. The v1
set is Signalsmith Stretch and timestretch. SoundTouch is dropped (grainiest at every factor, and
the only LGPL dependency, with the relinking work that implies). Rubber Band is declined for v1 —
its one systematic edge is graininess at 0.1x, which does not pay for GPL-2.0-or-later on the whole
binary — but it stays in the bench, where the ear verdict is still taken, behind its cargo feature.

**Licence.** The first research note predicted GPL; the set chosen makes that moot. Signalsmith is
MIT (C++11 header, bound with bindgen), timestretch is MIT and pure Rust, so the app stays **MIT**.
Recorded in [ADR-0005](../../../docs/adr/0005-the-player-ships-more-than-one-engine.md), which also
settles the two consequences: the engine is a user preference and never a field of the project
file, and the "abandoned upstream" question dissolves because the set is a list.

**Factor.** Curseur 0.1x–2x (range configurable in the preferences later), an exact value typed in
a field beside it, hard bounds 0.05x–4x in the `Session` with an explicit refusal rather than a
silent clamp. Below 0.25x the app promises nothing about the sound. No per-engine gating; the
preferences show what each engine holds.

**Pitch.** Transposition goes through the chosen engine's own pitch stage, in the same pass as the
stretch, never through a separate pitch engine. Formant preservation is exposed only where an
engine offers one (Signalsmith: `set_formant_factor` with pitch compensation; timestretch declares
it out of scope), and whether it is exposed at all waits on the audition. Auditioning it is
[ticket 18](18-prototype-audition-engines-and-pitch.md).

**Transport.** With more than one engine, the app owns the seam: a thin `Player` over position,
seek, loop, rate, pitch and the measured latency offset, with one adapter per engine, and no crate
type in the `Document`, the `Session` or the project file. `timestretch`'s `StreamSession` would
have been less code and is declined as the seam. Recorded in
[ADR-0006](../../../docs/adr/0006-no-third-party-type-crosses-the-player-seam.md).

Still open, and moved to ticket 18 rather than pretended: which engine is the **default**. That is
an ear verdict, and the bench is where it gets taken.

> **Amended** — the *Factor* paragraph above is reopened on its unit and its controls, not on its
> bounds: the rate is to be readable and enterable as BPM, as a percentage and as a ratio, with a
> tap button. [Ticket 20](20-grilling-rate-entry-and-units.md), which waits on
> [ticket 19](19-grilling-tempo-model.md) for the tempo it divides by.
