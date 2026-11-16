# Desktop time-stretch bench

Type: prototype
Status: claimed
Blocked by: —

## Question

How good is each candidate engine at slowing a solo piano recording down without warble,
smeared transients or graininess — and at what CPU cost?

Build the throwaway-but-kept bench the Android SPEC.md sketched, in Rust with egui, inside
this repo's cargo workspace:

- `crates/engine`: decoding (symphonia) and a `TimeStretchEngine` trait, with one
  implementation per candidate: Signalsmith, Rubber Band, SoundTouch, `timestretch`.
- `crates/stretch-bench`: open a file, one tab per engine, a slider over the stretch factor,
  play/pause, A/B against another engine on the same excerpt, and a spectrogram view.
- Objective measurements per engine and factor: realtime factor, output duration vs
  `f × input`, and a spectral comparison against the source.

The point of the exercise is the author's ear, at 0.25x, 0.5x and 0.1x. Record how each
engine sounds on the artefacts that matter: warble on sustained notes, attacks, bass.

The metric set is decided by [Objective metrics for slowdown quality](11-research-objective-slowdown-metrics.md):
warble as cents of periodic FM, three transient ratios, and a named vector rather than a score.

Deliver a short report next to the code: which engine wins, at which factors it degrades,
and the CPU headroom that leaves.

## Progress

2026-11-14 — built. Cargo workspace with `crates/engine` (symphonia decoding, rubato, four
engines, named-metric vector) and `crates/stretch-bench` (egui UI, cpal playback, spectrogram,
headless report). All four engines build unmodified; Rubber Band behind a cargo feature, off by
default because it makes the binary GPL-2.0-or-later. Numbers in `bench-results.md`, short
write-up in `BENCH-REPORT.md`.

Measured at 0.1x on three stride-piano windows: CPU headroom is comfortable (37x realtime for
Signalsmith, 33x for `timestretch`, 13x for Rubber Band, 1705x for SoundTouch). The vector
contradicts itself usefully: Rubber Band has the least graininess but loses 3.3 dB of attack
level and moves 19 % of attacks; SoundTouch keeps every attack and is the grainiest;
Signalsmith keeps everything but adds 12.5 dB of low-band modulation and 76 cents of warble at
3.6 Hz on a 110 Hz tone at 0.1x, absent at 0.5x.

Still open: the author's ear. Nothing in this report is a listening test.
