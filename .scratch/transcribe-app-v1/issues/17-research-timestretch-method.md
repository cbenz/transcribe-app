# What `timestretch` computes and where it stands

Type: research
Status: resolved
Blocked by: —

## Question

The research note called `timestretch` "competitive on CPU, tone warble and graininess; only its
attack placement at 0.1x lets it down", which is thin for a candidate the author now wants to
consider on its own. What technique does it actually use — the demo page says "phase vocoder with
keylock" — is it implemented at the state of the art compared with Signalsmith Stretch and Rubber
Band, and is Signalsmith written in Rust?

## Answer

Findings in [the research note](../research/timestretch-method.md). In short:

- It is not a naive phase vocoder. `HybridCore` mixes a multi-resolution phase vocoder (Live FFT
  2048 / hop 512, Studio 16384), a three-band onset splitter and grain synthesis; two control
  paths exist, one being the DJ layout (varispeed resampler for tempo, phase vocoder for pitch
  correction only).
- Its real advantage for this app is not quality but **plumbing**: `StreamSession` owns source
  demand, EOF, seek, loop, position and a split latency report (`control_to_audio_secs`,
  `pipeline_delay_secs`), allocation-free in steady state. Rubber Band and Signalsmith are DSP
  libraries; the ring buffer, preroll, latency compensation and seek are the application's problem.
- Pure Rust, MIT, no C++ toolchain; 0.16.0 with 16 releases and breaking changes behind it.
  Explicitly out of scope upstream: **formant preservation** and coherent multichannel.
- Evidence, not proof: its own CI gates against the Rubber Band CLI on a real track at DJ ratios,
  so Rubber Band is its self-chosen bar; no independent measurement exists (Parabola's comparison
  does not include it). This repo's bench has it least grainy at 0.1x and best on bass modulation,
  but worst on attack placement (`attack_kept` 0.62).

Signalsmith Stretch is **C++11 header-only, MIT**, bound through bindgen — hence `libclang` and a
C++ compiler at build time. It is not Rust.
