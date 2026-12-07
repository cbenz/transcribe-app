# Desktop time-stretch bench — report

Code: `crates/engine` (decoding, engines, metrics) and `crates/stretch-bench` (egui UI, playback,
spectrogram, headless report). Generated numbers: `bench-results.md` and `bench-results.csv`.
Reproduce with:

```sh
cargo run --release -p stretch-bench --features rubberband -- \
  --report --starts 12,45,100 --duration 8 --speeds 0.1,0.25,0.5,1.0 --out bench-results.md
```

Material: `Erroll Garner - Like It Is.m4a`, 44.1 kHz stereo, three 8 s windows (12 s, 45 s,
100 s — RMS −17.8/−16.7/−16.8 dBFS, spectral centroid 389/381/450 Hz, dense stride piano). Numbers below are means over the three windows, at the file's own 44.1 kHz (the report does not
resample).

**This is not a listening test.** The agent that built the bench cannot hear; the ear verdict
belongs to the author. What follows is what the named vector and the CPU/latency measurements say,
with the artefacts each number is supposed to name. The verdict was taken on 2026-12-06 with
file-based listening sets ([#13](https://github.com/cbenz/transcribe-app/issues/13)) and is
recorded in [the ear verdict](#ear-verdict-2026-12-06) below; where the two disagree, the ear wins
and [ADR-0009](../../docs/adr/0009-the-default-engine-is-timestretch.md) carries the decision.

## What compiles and runs

All four engines built and ran unmodified on this machine (Arch, rustc 1.99, clang 23, libclang
present, no system Rubber Band/SoundTouch needed — both crates vendor their C/C++ source):

| Engine | Crate | Licence of what is actually linked | Build cost |
|---|---|---|---|
| Signalsmith | `signalsmith-stretch` 0.1.3 | MIT (crate and vendored C++ core) | bindgen → libclang + C++ compiler |
| Rubber Band R3 | `rubberband` 0.1.5 | **GPL-2.0-or-later**, vendored Rubber Band 4.0.0, statically linked | bindgen → libclang + C++ + meson-style build |
| SoundTouch | `soundtouch` 0.5.4 | **LGPL-2.1**, vendored SoundTouch 2.3.2 (`soundtouch-ffi`), static by default → relinking obligation | C++ only |
| timestretch | `timestretch` 0.16.0 | MIT, pure Rust | none |

Rubber Band sits behind the `rubberband` cargo feature, off by default. The default binary is
MIT + LGPL-2.1-static; enabling the feature makes the binary GPL-2.0-or-later.

Also working: file decode (m4a/AAC through symphonia), resampling to the device rate (rubato),
cpal push playback of the rendered excerpt, A/B buffer swap, spectrogram, and the headless report.
The GUI was run on this machine and the output was recorded from the monitor: audio flows.

## Measurements at a glance

Means over the three windows. `kept` = fraction of source attacks found within ±150 ms of where
they map; `transient` = onset peak-level ratio; `hpss` = percussive-energy ratio; `mod` = envelope
modulation excess over the source (dB, 0 = none introduced); `slope` = attack steepness ratio.

### 0.1x

| engine | realtime | kept | transient dB | hpss dB | grain dB | mod bass | mod mid | mod high | slope |
|---|---|---|---|---|---|---|---|---|---|
| Signalsmith | 37x | 1.00 | −0.20 | −2.17 | 14.3 | **+12.5** | +9.1 | +7.0 | 1.21 |
| Rubber Band R3 | 13x | 0.81 | **−3.28** | **−4.06** | 9.7 | +8.5 | **+11.5** | **+11.3** | 1.02 |
| SoundTouch | **1705x** | 1.00 | **+0.18** | −0.59 | **15.1** | +9.0 | +9.2 | +8.8 | 1.25 |
| timestretch | 33x | **0.62** | −0.23 | −2.74 | **8.3** | +8.1 | +9.4 | +8.8 | 1.03 |

The identity baseline for the graininess column is ~6.8 dB (all engines at 1.0x), so the added
graininess at 0.1x is roughly +7.6 dB signalsmith, +3 dB Rubber Band, +8.3 dB SoundTouch,
+1.6 dB timestretch.

### 0.5x

| engine | realtime | kept | transient dB | hpss dB | grain dB | mod bass | mod mid | slope |
|---|---|---|---|---|---|---|---|---|
| Signalsmith | 39x | 1.00 | −0.41 | −1.38 | 7.1 | +3.54 | +3.45 | 0.96 |
| Rubber Band R3 | 8x | 0.90 | −2.08 | −2.04 | 4.2 | +2.81 | +2.46 | 0.91 |
| SoundTouch | 888x | 0.99 | +0.09 | −0.47 | **11.6** | +2.57 | +2.71 | 0.98 |
| timestretch | 31x | 0.94 | −0.83 | −1.49 | 8.3 | +3.47 | +3.26 | 1.01 |

At 0.25x the ordering is the same as 0.5x with roughly doubled fluctuation excess; graininess
above baseline is +2.3 dB signalsmith, +0.6 Rubber Band, +7.2 SoundTouch, +2.3 timestretch.

At 1.0x every
engine is transparent on every self-referenced measure (0.00 dB, kept 1.00), except Rubber Band
R3, whose real-time mode is documented as not transparent at unity: attack slope 0.72, transient
ratio −0.43 dB.

### Tone battery (warble in cents, modulation peak in Hz)

3 s steady sines, static error calibrated against the same estimator on the input tone.

| 0.1x | 110 Hz | 440 Hz | 1760 Hz |
|---|---|---|---|
| Signalsmith | **76.3 c RMS / 164 c p95 @ 3.6 Hz** | 20.1 c @ 3.3 Hz | 5.1 c @ 2.2 Hz |
| Rubber Band R3 | 6.4 c (p95 4.3) @ 11 Hz | 6.9 c (p95 3.2) | 5.2 c @ 14 Hz |
| SoundTouch | 45.2 c @ 1.5 Hz | 4.0 c @ 12 Hz | 0.9 c |
| timestretch | 7.0 c | 3.9 c | 2.5 c |

At 0.25x Signalsmith's 110 Hz warble is 38 c @ 5.7 Hz, at 0.5x 1.6 c. The other engines stay
under ~15 c at 0.25x (Rubber Band worst at 9–15 c), and at 0.5x only Rubber Band's 110 Hz
reaches 14.6 c while everything else stays under 3.2 c.

## Reading the vector

- **At 0.1x nothing is clean.** Every engine adds 8–13 dB of fluctuation-band modulation and
  1.6–8 dB of graininess above its own 1.0x baseline. The differences that survive: Signalsmith
  puts most of its excess in the **bass** (12.5 dB, plus 76 cents of 110 Hz tone warble);
  Rubber Band puts it in the **mid/high** (11.5 dB) and keeps the least graininess (+3 dB);
  SoundTouch spreads ~9 dB evenly and adds the most graininess (+8.3 dB); timestretch is the
  least grainy (+1.6 dB) but loses attack position.
- **Transient preservation separates the field at 0.1x**: Rubber Band loses 3.3 dB of onset peak
  level and 4.1 dB of percussive energy with 19 % of attacks displaced or gone; timestretch keeps
  level but loses 38 % of attacks by position; Signalsmith and SoundTouch keep essentially all of
  them (+0.2 dB, kept 1.00). On the synthetic click train, all four keep every click at 0.5x;
  at 0.1x only Rubber Band and timestretch start losing position, so the real-music numbers are
  the harder test.
- **Warble on tones vs flutter on music disagree on purpose.** Signalsmith has by far the cleanest
  static pitch (0.0 cents) and the *largest* 110 Hz warble at 0.1x (76 c at 3.6 Hz) — a slow,
  deep wobble of the fundamental at the block rate, exactly the artefact the research note
  predicted at 0.1x. It is absent at 0.5x (1.6 c), so it is a 0.1x phenomenon, not a general
  weakness. Rubber Band's tone warble is small but glitchy (p95 below RMS at 110 Hz, peaks at
  11–14 Hz): sparse, fast events rather than a smooth wobble.
- **Graininess and fluctuation separate the engines differently.** On the 16–200 Hz band
  (absolute, unranked), SoundTouch is the grainiest at every slow factor and Rubber Band the
  least; on the 0.5–16 Hz fluctuation band the order reverses at 0.1x. Measuring only one of the
  two bands would have produced a false winner.
- **CPU headroom is ample for playback.** At 0.1x: 37x realtime (Signalsmith), 33x
  (timestretch), 13x (Rubber Band), 1705x (SoundTouch). Realtime only needs 1x. The offline render
  includes whole-excerpt setup; a streaming player at 5–10 ms buffers will cost more, but not
  enough to change the picture. Rubber Band R3 is 3x the cost of Signalsmith at every factor.
- **Reported latency is not what the audio does.** Signalsmith reports 120 ms at 1x but its
  `exact()` is already latency-compensated (an impulse lands within 8 ms). Rubber Band reports
  93 ms at 1x but leaves 46 ms; at 0.1x it leaves ~500 ms on an impulse and ~50 ms on a click
  train — the delay is content-dependent because the real-time engine adapts. SoundTouch reports
  nothing (~0 ms at 1x, −152 ms at 0.1x). The bench reports an estimate and measures with
  tolerance windows rather than pretending to sample-align.

## Which engine wins, on this evidence

No engine dominates the vector, which is the point of not reducing it to a score.

- **0.25x and 0.5x**: Signalsmith has the best attacks (kept 1.00, transient −0.4 dB, HPSS
  −1.4 dB), low graininess (+0.3/+2.3 dB above baseline) and its fluctuation excess is in the
  same range as the others. Rubber Band has the least fluctuation and graininess but loses
  attacks (−2.1 dB, kept 0.90) at 5x the CPU and GPL. SoundTouch keeps attacks and is very cheap
  but is the grainiest. On these factors the vector points to **Signalsmith**, with SoundTouch
  only as a CPU fallback.
- **0.1x**: Signalsmith keeps every attack and has the least percussive loss, but adds the most
  bass fluctuation (12.5 dB) and 76 cents of 3.6 Hz wobble on a 110 Hz tone; Rubber Band has
  less bass wobble and the least added graininess but the worst attacks (−3.3 dB, kept 0.81);
  timestretch is least grainy but loses 38 % of attacks by position; SoundTouch keeps attacks and
  is free but grainiest and flutters as much as anyone.
  **This is the factor the author has to audibly audition, and the order to audition in is
  Signalsmith, Rubber Band, timestretch.** The vector cannot say whether 12.5 dB of 3.6 Hz bass
  wobble is worse than 3.3 dB of lost attack level on stride piano.

Licence aside, Signalsmith is the recommendation this vector supports, with one named risk at
0.1x (bass wobble). **The ear did not agree**: it ranked timestretch first, Rubber Band second and
Signalsmith last on every window and factor, and the artefact it heard is not in the vector at all
(see below). The vector's attack columns rank the engines in the opposite order to the ear, so
nothing in this section should be read as a ranking now.

## Ear verdict (2026-12-06)

Taken by the author on file-based listening sets (`crates/engine/examples/audition_engines.rs`):
four-second windows at 12 s, 45 s and 100 s at `0.5x`, `0.25x` and `0.1x` for Signalsmith,
timestretch and Rubber Band R3, and eight-second windows transposed by `−3`, `+2` and `+5`
semitones through each engine's own pitch stage, with a formants-held variant where one exists.
Every pair shared the excerpt, the start sample and the level.

**Stretch.** The order is the same on every excerpt and every factor: **timestretch, then Rubber
Band R3, then Signalsmith.** Signalsmith is the one that sounds like harps — attacks read as
plucked rather than struck. [`attack_kept`](#01x) ranks them the other way round (Signalsmith
1.00, timestretch 0.62 at `0.1x`), so the column measures whether an attack is *in place*, not
whether it is *sharp*; a phase vocoder can leave every attack at its timecode and still turn each
one into a pluck. Nothing in the vector measures rise time, which is the quantity the ear is
reacting to.

**Pitch.** timestretch alone — it has no formant stage — is very good and among the clearest at
every transposition. Rubber Band with formants held is very good too. Signalsmith with formants
held is better than without, and still behind both. On the formant toggle itself the verdict is
weaker than the first pass suggested: **on piano the difference is very fine**, heard as a little
brighter or duller and nothing more — not a change of identity, not a change of attack clarity.
Measured, it agrees: holding the envelope at `+5` moves the average-spectrum centroid from 1512 Hz
to 1132 Hz, and at `−3` from 924 Hz to 1056 Hz, with upper-band energy moving by well under a
decibel. That is a spectral tilt, and a tilt is what the ear reports. Formant preservation is a
large effect on a voice, whose identity lives in narrow peaks; on a piano, whose envelope is broad,
it is nearly a no-op. Which is another point in timestretch's favour rather than against it: the
engine that has no formant stage was preferred.

**Rubber Band's stereo field is the artefact the ear named "vibrating, falsely spatialised".**
The bench drives it with Rubber Band's default `CHANNELS_APART` option, and the crate documents
that mode as "a more diffuse stereo image, an unnatural increase in width… mono mixes from stereo
can sound phasy". Measured on the stretch set (side/mid energy and L/R correlation, over the 12 s
window):

| | side/mid | L/R correlation |
|---|---|---|
| source | −7.0 dB | 0.665 |
| Signalsmith, `0.25x` | −7.0 dB | 0.665 |
| timestretch, `0.25x` | −7.0 dB | 0.668 |
| Rubber Band, `0.25x`, channels apart (the bench's mode) | **−2.0 dB** | **0.227** |
| Rubber Band, `0.25x`, channels together | −7.0 dB | 0.668 |

At `0.1x` one window reaches +0.4 dB side/mid — the difference channel louder than the sum. That is
a six-decibel decorrelation introduced by the stretcher, and it reads as air and width, not as a
brighter spectrum: Rubber Band's spectral centroid is in fact *lower* than the other two at every
factor. The effect is a one-flag artefact, which also means every Rubber Band number in this report,
and both ear verdicts, describe the channels-apart mode and not the engine's ceiling. With
channels together it returns to the source's own stereo image.

Measured beside the verdict, and not audible in it: timestretch and Rubber Band transpose a 220 Hz
tone exactly (0.0 cents of static error at `−3`, `+2` and `+5`); Signalsmith is 7.2 cents sharp at
`+2` and within a cent at the others. The formant toggle is bit-identical at zero transposition on
both engines that have one, so it acts on the pitch stage only.

Consequences in [ADR-0009](../../docs/adr/0009-the-default-engine-is-timestretch.md): the default engine
is timestretch, the set stays Signalsmith plus timestretch, Rubber Band stays out of v1, and
formants are engaged where an engine has a stage rather than exposed as a preference.

## What does not work, and what is shaky

- **No automatic sample alignment.** Engine delay varies with material (Rubber Band), so the A/B
  switch is at the same *output time* but not the same *musical event*. The reported
  `estimated_offset_ms` is the loudest-attack pairing, ±1 s search; it is informational only.
- **Graininess is reported absolutely, not against the source**: at 0.1x the source modulations
  that would map into 16–200 Hz sit above the envelope analysis' Nyquist, so only an output-only
  number is available. Compare it against the engine's own 1.0x value (all ≈6.8 dB on this file).
- **`attack_kept` conflates displaced and lost attacks** (±150 ms tolerance) and depends on onset
  detection in the output. Rubber Band's 0.1x output is smooth enough that the flux detector sees
  few onsets; the envelope fallback was added for that, but a score of 0.81 still means "some
  attacks are not where they should be", not necessarily "gone". The ear verdict showed the larger
  gap: **the column does not measure attack sharpness at all**, and it ranked the engines in the
  opposite order to the ear. An attack rise-time measure was implemented and dropped as unstable;
  the verdict says something of that shape is what the bench was missing.
- **One modulation band choice.** 0.5–16 Hz is a hypothesis from the research note; the data shows
  every engine's excess there at 0.1x, but whether 3 Hz wobble is worse than 12 Hz flutter is for
  the ear.
- **An attack rise-time measure was implemented and dropped**: "10–90 % of the first local
  maximum" depended on which later note defined 100 % and produced 0.0 values on flat envelopes.
  It is replaced by `attack_slope_ratio` (steepest 5 ms envelope rise), which is stable and whose
  identity value is exactly 1.0.
- **The GUI renders synchronously on the UI thread.** An 8 s excerpt at 0.1x costs 0.04–6 s
  depending on engine and factor; the window freezes for that long. Fine for a bench, not for the
  app.
- **Spectrogram** is a linear-frequency STFT sampled on a log axis, 40 Hz–8 kHz; it shows structure
  but is not a constant-Q transform.
- **No listening, no Android, no streaming path.** The bench renders offline and plays a buffer;
  it does not exercise the real-time push/pull path the player will need (that is where
  Rubber Band's ring-buffer latency and Signalsmith's 60 ms pre-roll actually matter).

## Surprises worth remembering

1. Every binding built on the first try; the only friction was Rubber Band's two-call API
   (`process`/`available`/`retrieve`) and the pad arithmetic, plus SoundTouch's flush injecting
   blank samples if called on an empty pipeline.
2. Signalsmith's `input_latency()`/`output_latency()` are misleading when using `exact()`.
3. Rubber Band's real-time delay is content-dependent (500 ms vs 50 ms on the same factor), so any
   engine choice must plan a measured alignment pass, not a constant offset.
4. The engines that keep attacks (Signalsmith, SoundTouch) are not the ones with the least tone
   warble (Rubber Band, timestretch). The vector has to be read artefact by artefact; a single
   score would have hidden exactly this trade.
5. `timestretch` is pure Rust, MIT, and competitive on CPU, tone warble and graininess; only its
   attack placement at 0.1x lets it down.
6. SoundTouch's reputation ("does not sound very good") shows up here as graininess and 110 Hz
   tone warble, not as fluctuation-band modulation — the two bands must be read together.
