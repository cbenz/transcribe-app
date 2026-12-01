# `timestretch` — what it computes, and where it stands

Sources: the crate as vendored (`~/.cargo/registry/src/*/timestretch-0.16.0`), its upstream
repository (README, `docs/CORE_ARCHITECTURE.md`, `CHANGELOG.md`, `qa/`,
`benchmarks/QUALIFICATION.md`), `crates.io`, and the bench numbers in `bench-results.md`.
Read 2026-12-01.

## Identity and licence

- `timestretch` 0.16.0, **MIT**, © 2026 Rob Morgan. Workspace split into `timestretch`,
  `timestretch-core`, `timestretch-analysis`, `timestretch-accelerate`, `timestretch-wasm`.
- Pure Rust apart from an optional `Accelerate` FFT/vector binding on macOS; no C or C++
  compiler, no `libclang`, no vendored C++. `#![forbid(unsafe_code)]` in every crate except
  the Accelerate boundary.
- 16 releases (0.5.0 → 0.16.0) with **breaking changes**: 0.16 removed the old engine graphs and
  presets and made `StreamSession` the sole facade. A 0.x with API churn and a documented
  migration path; a consumer must expect to follow it.

## What it computes

Not a naive phase vocoder: a hybrid core with three cooperating parts.

- `HybridCore` coordinates **spectral processing + pitch-mark analysis + grain synthesis**, so
  transients are handled by grain synthesis rather than being smeared by the STFT alone.
- `SpectralCore` is the phase vocoder plus resampling. `MultiResolutionStretcher` picks the FFT
  by profile — Live 2048 / hop 512, Studio 16384 — and a three-band `frame_flux` drives
  onset/transient decisions (`transient.rs`, `splitter.rs`, `scheduler.rs`, `selector.rs`).
- `Direct` wraps each core in buffering and timing: `Direct → HybridCore → Direct → SpectralCore`.
- Two control paths. `PreservePitch` is the ordinary keylock: the phase vocoder holds pitch while
  the tempo ratio moves. `VarispeedFirst` runs a sinc resampler at the input for tempo and leaves
  the phase vocoder only to pitch-correct at a delay-matched transposition — the DJ-deck layout,
  with control-to-audio latency collapsed to the resampler lookahead.
- "Keylock" is the DJ term for exactly that: change tempo, hold pitch.

## What it gives a player that the others do not

This is the part that matters for this app more than any quality number.

- The library owns **source demand, startup, EOF, seeking, looping, output epochs and playback
  position** through `StreamSession`. Offline rendering, the CLI and the desktop all drive that
  one adapter.
- Latency is reported as two separate numbers: `control_to_audio_secs` and `pipeline_delay_secs`.
  The steady-state path is allocation-free and the streaming buffers preallocate.
- Native mono/stereo at 44.1/48/96 kHz; 32–192 kHz via an explicit bandlimited conversion through
  a 48 kHz core. Explicitly outside scope: **formant preservation** and coherent multichannel.

Rubber Band and Signalsmith are DSP libraries: the ring buffer, the preroll, the latency
compensation, the seek and the ratio changes are the application's problem. The bench already
paid that bill — "any engine choice must plan a measured alignment pass, not a constant offset".

## Quality: what evidence exists

- **Its own CI gate compares against Rubber Band.** `qa/rubberband_reference_gate.rs` decodes a
  pinned CC-BY track, invokes the `rubberband` CLI at 125→118 and 125→132 BPM, renders the same
  stretch through the session, and gates on spectral similarity and level integrity. Rubber Band
  is the bar the author holds himself to, not a straw man.
- **Nobody independent has measured it.** The Parabola Research comparison (Jan 2026) covers
  Signalsmith, Bungee, elastique, SoundTouch and others; `timestretch` is not in it. Version 0.16
  is from 2026.
- **This repo's bench**: at 0.1x it has the least added graininess of the four (+1.6 dB over its
  own 1.0x baseline), the best bass-side modulation (+8.1 dB against Signalsmith's +12.5) and
  7.0 cents of 110 Hz warble. Its weakness is attack placement: `attack_kept` 0.62 at 0.1x, i.e.
  38 % of attacks displaced or missed, the worst of the field, at 33x realtime.

## Where Signalsmith and Rubber Band stand, for contrast

- **Signalsmith Stretch** is **C++11, header-only, MIT** — vendored by the `signalsmith-stretch`
  crate and bound with bindgen, which is why a build needs `libclang` and a C++ compiler. Its
  measured spectral accuracy is the best in the independent comparison, it has real adoption
  (Qt Multimedia's `QMediaPlayer` pitch compensation, OpenMPT, a 54k-weekly npm/WASM package), and
  its pitch and formant stages are separate and adjustable (`set_transpose_factor_semitones`,
  `set_formant_factor` with pitch compensation).
- **Rubber Band 4.0.0** is the decade-old reference: Tenacity default, an option in Mixxx, used by
  Ardour and REAPER, sustained by a dual GPL/commercial licence. R3 offers the most knobs
  (formant preserved/shifted, transient and window flags, offline study pass) and the least added
  graininess at 0.1x, at 3x the CPU of Signalsmith, with attack loss and content-dependent latency.

All three are STFT-family stretchers. None is naive; they differ in tuning, maturity and in how
much of a player they hand you.

## Verdict

State of the art is a fair description of the *technique*, not of the *evidence*. `timestretch`
is a modern hybrid — multi-resolution phase vocoder, onset splitter, grain synthesis, explicit
latency accounting — aimed squarely at this app's use case (a player that seeks and loops), and
it is the only candidate that is pure Rust and MIT with the player plumbing inside. What it lacks
is the thing Rubber Band and Signalsmith have: years of field use and independent measurement.
At 0.1x its attack placement is measurably the weakest of the three.

So: not "a nicer SoundTouch", but not yet a proven equal either. The bench's job is unchanged —
the ear decides, and the ear now has three candidates instead of two.
