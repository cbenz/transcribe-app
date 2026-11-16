# Rust time-stretch engines survey

Type: research
Status: resolved
Blocked by: —

## Question

Which open-source time-stretching engines can be driven from Rust in a realtime desktop
player, under which licences, with what quality and what latency?

## Answer

See [research/rust-time-stretch-engines.md](../research/rust-time-stretch-engines.md).

Signalsmith Stretch (`signalsmith-stretch` 0.1.3, MIT) is the front runner: interleaved
`f32` API, pitch and formant separate, ~60 ms latency at the default preset, no allocation
in `process`. Rubber Band (`rubberband` 0.1.5) is second: GPL or commercial licence, and a
young single-maintainer binding. SoundTouch (LGPL-2.1) is a known quality ceiling. Sonic is
speech-only (89–91 cents of error on pure tones). Bungee is good but `bungee-rs` was
archived in March 2026. PaulStretch is GPL, offline and non-causal. `rodio::Source::speed()`
is varispeed, not time-stretch — do not use it for slowing down.
