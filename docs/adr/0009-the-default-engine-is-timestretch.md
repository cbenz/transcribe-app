# The default engine is timestretch

[ADR-0005](0005-the-player-ships-more-than-one-engine.md) settled that v1 ships more than one
engine — Signalsmith Stretch and timestretch, both MIT, the user choosing in the preferences — and
left three things to an ear verdict: which engine is the default, whether Rubber Band earns a place
back despite GPL-2.0-or-later, and whether formant preservation is worth exposing. The bench could
not answer them because it is not a listening test.

[#13](https://github.com/cbenz/transcribe-app/issues/13) took that verdict with file-based listening
sets: three windows of the Garner file at `0.5x`, `0.25x` and `0.1x` for the three engines, and
transpositions of `−3`, `+2` and `+5` semitones through each engine's own pitch stage, with a
formants-held variant wherever an engine has one. Every pair shared the excerpt, the start sample
and the level.

## Decision

**The default engine is `timestretch`.** The author's order is the same on every excerpt and every
factor: timestretch, then Rubber Band R3, then Signalsmith. Signalsmith is the engine that produces
the "harp" impression — attacks read as plucked rather than struck — which is the artefact first
named when auditioning its `0.1x` render.

**The set stays as ADR-0005 fixed it: Signalsmith and timestretch, MIT, chosen in the
preferences.** Nothing about the licence or the distribution changes.

**Rubber Band stays out of the v1 set and in the bench**, behind the `rubberband` cargo feature,
off by default. It came second by ear on every excerpt, and second place does not buy a
GPL-2.0-or-later obligation on the whole binary while the first place is MIT. The ear also rejected
its character outright: a bright, "falsely spatialised, vibrating" sound that timestretch does not
have. That is measurable — the bench drives it with Rubber Band's default `CHANNELS_APART`, and its
output decorrelates the two channels by six decibels (side/mid −2.3 dB against the source's −7.0,
L/R correlation 0.26 against 0.67) where Signalsmith and timestretch leave the source's image
untouched. The crate's own documentation calls that mode an "unnatural increase in width" with a
loss of mono compatibility. The numbers in the bench report therefore describe the channels-apart
mode, not the engine's ceiling, and any return of Rubber Band starts by re-auditioning it with
`CHANNELS_TOGETHER`.

**Formant preservation is engaged where an engine has a stage, not exposed as a preference.**
Of the shipped engines only Signalsmith has one. The setting is not worth a switch because the ear
finds its effect on piano **very fine** — a little brighter or duller, nothing more — which the
measurement bears out: holding the envelope moves the average-spectrum centroid by 100 to 380 Hz
depending on the shift, a spectral tilt, not a change of identity. Formants are what makes a voice
a voice; a piano's envelope is broad enough that shifting it is nearly a no-op. The decision
therefore costs nothing either way, and the ear preferred the engine with no formant stage at all.

## What the verdict corrected

The bench put Signalsmith first on attacks at `0.25x`, `0.5x` and `0.1x` (`attack_kept 1.00` at
`0.1x`, `transient_ratio −0.2 dB`, `hpss −2.17 dB`) and timestretch last of the three at `0.1x`
(`attack_kept 0.62`). The ear puts them the other way round. Both cannot be describing the same
thing.

The measure is not wrong about what it checks: attacks are **present**, and near the timecode they
map to. What the ear reacts to is whether an attack is **sharp** — and a phase vocoder can leave
every attack in place while turning each one into a pluck. `attack_kept`, `transient_ratio` and
`hpss` have nothing to say about rise time, which is the quantity that decides it. The bench note
already recorded that an attack rise-time measure was implemented and dropped as unstable; the
verdict says that was the wrong measure to drop.

Also measured while wiring the pitch stage: timestretch and Rubber Band transpose a 220 Hz tone
exactly (0.0 cents of static error at `−3`, `+2` and `+5`), where Signalsmith is 7.2 cents sharp at
`+2`. And the formant toggle is bit-identical at zero transposition on both engines that have one,
which is why it belongs to the pitch stage and not to the stretch.

**timestretch has no hidden formant stage.** The ear ranked it first on transposition, so it was
worth asking whether it holds the envelope without saying so. A harmonic stack shaped by a fixed
Gaussian envelope, read as the centre of its strongest 1/6-octave band: at `+5` semitones the
envelope goes from 898 Hz to 1165 Hz through timestretch — the same move as Signalsmith and Rubber
Band with preservation off (1165 Hz) and clearly unlike either with it on (898 and 872 Hz). Its
cleanliness at pitch shifts comes from shifting the envelope cleanly, not from holding it.

## What this does not decide

- **Whether v1 promises `0.1x`.** The ear places timestretch first there, and the artefact at that
  factor is still the harp attack. ADR-0005's "below `0.25x` the app promises nothing about the
  sound" stands until the spec says otherwise.
- **SoundTouch.** It is out of the set for graininess and LGPL, and the audition did not include it.
- **Rubber Band's return.** Closed for v1, not for good: the licence question returns with any
  request for a second engine, and the code stays compiled in the bench so it can.

## Consequences

- `Session`'s engine preference defaults to timestretch ([#22](https://github.com/cbenz/transcribe-app/issues/22)
  owns the rate and the preferences surface around it).
- `crates/engine` now drives each engine's own pitch stage behind
  `TimeStretchEngine::render_with`, with `pitch_stage()` saying whether an engine can hold
  formants. The app's `Player` seam takes the same two flags, which is what
  [ADR-0006](0006-no-third-party-type-crosses-the-player-seam.md) means by owning the seam.
- The bench keeps its four engines and its numbers, and
  `crates/stretch-bench/BENCH-REPORT.md` now records where those numbers disagreed with the ear
  instead of ranking on them.
