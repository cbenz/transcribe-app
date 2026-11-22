# stretch-bench

A desktop time-stretch bench: open an audio file, slow it down with one of four engines, compare
two engines on the same excerpt with an instant A/B switch, and read a vector of objective
artefact measurements next to the sound. Throwaway code that is kept: it exists to choose the
time-stretch engine of v1, not to become the player.

## Build and run

```sh
cargo run -p stretch-bench                       # Signalsmith, SoundTouch, timestretch
cargo run --release -p stretch-bench             # same, usable at 0.1x
cargo run --release -p stretch-bench --features rubberband   # adds Rubber Band R3 (GPL)
```

`--features rubberband` links Rubber Band 4.0.0 through the `rubberband` crate, whose licence is
**GPL-2.0-or-later**. Everything else is MIT or LGPL-2.1 (see the licence column in the generated
report). Keep the feature off in any binary that must not be GPL.

Signalsmith's crate vendors a C++ core and needs `libclang` plus a C++ compiler. If that is
unavailable:

```sh
cargo run --release -p stretch-bench --no-default-features --features soundtouch,timestretch
```

The GUI opens `~/Music/Transcription/Erroll Garner - Like It Is.m4a` when it exists. Otherwise use
**Open audio…**, or pass a path as the first argument. Keyboard: `space` play/pause, `b` swap A/B,
`s` stop, `l` loop the excerpt. Every transport control shows its shortcut in a hover tooltip, and
the shortcuts are also printed at the right of the transport row. Shortcuts are ignored while a
text field has focus.

## What it does

- **One tab per engine**, each with the same excerpt and factor so the comparison is fair.
- **Speed slider 0.1x–4x** (playback speed: 0.5x is twice as long). Rendering is offline per
  excerpt and per factor, then played through cpal in push mode; re-rendering happens when the
  excerpt or factor changes.
- **Loop** replays the rendered excerpt instead of stopping at its end; it is a checkbox in the
  transport row and a `l` shortcut.
- **A/B**: pick two engines, the switch swaps the pre-rendered buffers at the current position.
  The two buffers are not sample-aligned: real-time stretchers carry different, content-dependent
  delays (Rubber Band moves an impulse by ~500 ms at 0.1x and a click train by ~50 ms).
- **Spectrogram** of the rendered excerpt, 40 Hz–8 kHz on a log axis, auto-scaled per excerpt.
- **Open audio** decodes with symphonia and resamples to the device rate with rubato when the file
  rate differs.

## Measurements

Every render produces a named vector. There is no score and nothing is ranked: the vector is the
result. Computed on the excerpt, after matching levels and before any playback.

| Name | Meaning |
|---|---|
| `realtime_factor` | output seconds rendered per wall-clock second (higher is cheaper) |
| `duration_ratio` | `output_duration × speed / input_duration`; 1.0 is exact |
| `level_gain_db` | peak-normalised RMS difference, diagnostic of level drift |
| `latency_ms` | engine-reported input + output latency, compensated for the factor |
| `env_mod_bass_db` … `env_mod_high_db` | envelope modulation in four bands, output vs source with the source's modulation axis scaled by the factor. 0 dB = no modulation introduced. Catches flutter and slow wobble on real piano. |
| `env_mod_grain_db` | absolute modulation depth in the 16–200 Hz band (graininess). Unranked: at slow factors the matching reference band sits above the envelope analysis' Nyquist, so compare against the engine's own 1.0x value. |
| `onset_rate_out_per_s`, `onset_rate_expected_per_s`, `onset_peak_delta_per_s` | Roberts & Paliwal's Peak Delta, onsets/s |
| `attack_kept` | fraction of the source's attacks with an output attack within ±150 ms of the mapped position |
| `transient_ratio_db` | mean onset-peak level ratio over the source's significant attacks |
| `hpss_percussive_ratio_db` | HPSS percussive-energy ratio (17×17 median filters) |
| `attack_slope_ratio` | output attack steepness over the source's; 1.0 keeps the attack's absolute sharpness, <1 is smearing |
| `pre_onset_db` | energy 50 ms before the mapped attack relative to after, minus the source's own value |
| `estimated_offset_ms` | loudest-attack pairing estimate of the engine's residual delay. Reported, never subtracted. |

The **tone battery** (`--report`, and the report's second half) renders steady sines at 110, 440
and 1760 Hz and reports, per engine and factor: static frequency error in cents (calibrated
against the same estimator on the input tone), warble RMS and p95 of the AC part after a 0.3 Hz
high-pass, and the frequency of the strongest modulation component between 0.3 and 20 Hz. This is
the only measure that names warble directly; the estimator is validated in tests against a known
FM depth.

## Headless report

```sh
cargo run --release -p stretch-bench --features rubberband -- \
  --report --starts 12,45,100 --duration 8 --speeds 0.1,0.25,0.5,1.0 \
  --out bench-results.md
```

Writes the Markdown report and a CSV next to it, and prints one line per render. `--no-tones`
skips the tone battery (which dominates the run time). Without `--file` it falls back to a
synthetic click train so it runs on any machine.

## Layout

```
crates/engine        decoding (symphonia), resampling (rubato), the TimeStretchEngine trait and
                     one implementation per engine, the metric vector, the tone battery
crates/stretch-bench eframe/egui UI, cpal playback, spectrogram, headless report CLI
crates/waveform-prototype
                     throwaway prototype of the multi-line waveform: three line breaks, one
                     global zoom, fit to screen, isolate, cross-line playhead/marks/loop/
                     selection, a whole-piece minimap; see its own README
```

Diagnostic examples in `crates/engine/examples/`: `impulse_latency` and `impulse_drift` measure
where an impulse really lands, `engines_on_clicks` runs the transient measures on a synthetic
click train, `inspect_onsets` dumps flux statistics for a real render.

Tests: `cargo test -p engine --features rubberband`. They cover the STFT peak, F0 tracking on a
pure tone and on a known FM tone, envelope modulation (identity and introduced AM), onset
detection, and the transient comparison on a lossless identity render.
