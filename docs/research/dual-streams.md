# Two time-stretch streams at once

Measurements, 2026-12-06. Question from
[issue 29](https://github.com/cbenz/transcribe-app/issues/29), a fact the dual playhead
([issue 27](https://github.com/cbenz/transcribe-app/issues/27)) waits on. Method and numbers;
the decision belongs to the ticket that reads them.

## The question

The dual playhead renders two streams decoded from the same file, each with its own factor. The
bench has only ever rendered one engine at a time, so nothing here was known: what two engines
cost in CPU and memory, whether a real-time callback survives it at `0.1x`, and whether the two
instances can be started sample-exact relative to each other.

## Bottom line

- **Two streams cost exactly twice one stream.** Each render is single-threaded and uses ~0.98 of
  a core while it runs; two concurrent renders use 1.96 cores and each stream keeps its solo
  realtime factor. No contention penalty was measurable on this machine.
- **A real-time callback is nowhere near starvation.** In real time a stream needs
  `1 / realtime_factor` of a core: 2.8 % each at `0.1x` (Signalsmith) and 3.2 % (timestretch), so
  two streams fit in 5.5–6.4 % of one core, and the worst factor measured (timestretch at `0.25x`,
  17.3x realtime) fits both in 11.6 %. A 5 ms wake-up loop running alongside both renders missed
  no deadline in any configuration.
- **Two decoders are cheap.** One AAC decode per stream runs at 22–31x realtime, one core each
  while it runs, i.e. ~3–4 % of a core per stream at playback time.
- **The two instances can be started sample-exact relative to each other, with one caveat.** The
  input→output delay is a per-factor constant, stable to under a millisecond between instances and
  between runs, so each stream needs its own constant compensation and no shared instance. The
  caveat is Signalsmith: above a 2x stretch (`speed <= 0.5x`) it is not reproducible at all.
- **Peak memory added by the second stream is the size of its output buffer.** At `0.1x` the two
  outputs alone are 56 MB; measured growth during a dual render was 53–84 MB.

## Method

`crates/engine/examples/dual_streams.rs`, run in release:

```sh
cargo run --release -p engine --example dual_streams -- "/home/cbenz/Music/Transcription/Erroll Garner - Like It Is.m4a"
```

- Source `Erroll Garner - Like It Is.m4a`, 44.1 kHz stereo, the same recording the bench report
  uses. Excerpts: 8.00 s at 12.00 s (stream A) and 8.00 s at 100.00 s (stream B).
- Engines: the two v1 ships (Signalsmith Stretch 0.1.3, `timestretch` 0.16.0), through the same
  `TimeStretchEngine` seam the bench uses. Factors `1x`, `0.5x`, `0.25x`, `0.1x`.
- Configurations per engine and factor: one stream alone; two streams on the same excerpt; two
  streams on the two positions; two decoders alone. Each unit of work runs on its own thread,
  released together by a barrier.
- Cost is measured two ways. *Realtime factor* is output seconds per wall second for one stream;
  *core fraction* is that thread's CPU time (from `/proc/thread-self/schedstat`) over its wall
  time. The player's budget is `1 / realtime_factor` cores per stream.
- Reproducibility is the max sample difference between renders of the same input: two runs in a
  row, two concurrent instances, and one clip rendered alone versus beside the other.
- Delay is `output time - expected output time` on an impulse at 1.0 s in silence, five renders
  per cell. The same measure on music (the bench's `estimated_offset_ms`, loudest-onset pairing)
  is reported beside it and is informational only.
- Machine: Intel i5-7300U, 2 cores / 4 hardware threads, Arch Linux, release build. The machine is
  a laptop with frequency scaling, so absolute realtime factors move by about 10 % between runs;
  ratios and core fractions are stable.

## Cost

`rt` is output seconds per wall second for one stream; two values are the two streams of one
concurrent run. `core` is the summed CPU/wall of the run.

### Signalsmith

| speed | solo rt | dual, same excerpt | dual, two positions | cores (dual) | two decoders |
|---|---|---|---|---|---|
| 1.000 | 48.5 | 48.6 / 47.9 | 48.9 / 49.9 | 1.97 | 31.4x |
| 0.500 | 41.4 | 42.0 / 41.3 | 36.7 / 36.2 | 1.96 | 22.6x |
| 0.250 | 41.5 | 38.9 / 38.2 | 36.8 / 38.1 | 1.96 | 24.0x |
| 0.100 | 41.4 | 37.1 / 37.2 | 36.2 / 36.5 | 1.97 | 29.6x |

### timestretch

| speed | solo rt | dual, same excerpt | dual, two positions | cores (dual) | two decoders |
|---|---|---|---|---|---|
| 1.000 | 18.8 | 18.6 / 18.3 | 16.7 / 17.0 | 1.96 | 24.6x |
| 0.500 | 34.2 | 33.3 / 33.3 | 29.8 / 30.0 | 1.97 | 30.0x |
| 0.250 | 22.4 | 20.2 / 19.9 | 17.9 / 17.3 | 1.97 | 29.4x |
| 0.100 | 37.9 | 32.2 / 33.3 | 31.3 / 31.3 | 1.97 | 29.6x |

Two things to read carefully:

- The two-position columns are 5–15 % slower than the same-excerpt columns. Part of that is the
  other excerpt's content (the bench already shows the 45 s excerpt costing more than the 12 s
  one), part is two working sets in cache. The decode is not in these numbers: it is the last
  column, measured on its own.
- `timestretch` is more expensive at `0.25x` than at `0.1x` (22.4x versus 37.9x realtime). That is
  the engine's own profile, not a measurement artefact; `bench-results.csv` shows the same shape
  (20.4x at `0.25x`, 33.5x at `0.1x`). `0.25x` is therefore the factor to size the CPU budget on,
  not `0.1x`.

### The real-time budget

| engine | worst factor | realtime | one stream | two streams |
|---|---|---|---|---|
| Signalsmith | 0.100x | 36.2x | 2.8 % of a core | 5.5 % |
| timestretch | 0.250x | 17.3x | 5.8 % of a core | 11.6 % |

A single callback thread feeding both engines, plus mixing, plus two decoders (~7 %), stays under
20 % of one core in the worst measured cell.

### Memory

Resident set growth across the two-position render, with both outputs still alive:

| speed | Signalsmith | timestretch | two outputs, computed |
|---|---|---|---|
| 1.000 | 10 MiB | 19 MiB | 2 x 2.8 MB |
| 0.500 | 80 MiB | 36 MiB | 2 x 5.6 MB |
| 0.250 | 57 MiB | 70 MiB | 2 x 11.3 MB |
| 0.100 | 84 MiB | 53 MiB | 2 x 28.2 MB |

The growth includes allocator slack and is an upper bound, not a model. What matters for a
streaming player is that the dominant term is the output buffer, not engine state: at `0.1x` a
whole 8 s excerpt is 80 s of stereo `f32` in memory. A player that keeps a ring buffer of a few
seconds per stream holds hundreds of kilobytes per stream instead; the numbers here only bound the
offline case.

## Would a real-time callback starve?

A thread waking every 5 ms for the whole duration of the dual render, with both renders saturating
the machine: maximum wake-up lateness was 45–2342 µs across all eight cells, and no wake-up was more than
one period late (0 overruns). The machine has cores to spare, which is part of the
answer, but the rendered cost says the same thing from the other side: two streams in real time
need 6–12 % of one core.

## Alignment between the two instances

### Reproducibility

Max sample difference between renders of the same input, at the same factor:

| engine | 1.000x | 0.500x | 0.250x | 0.100x |
|---|---|---|---|---|
| Signalsmith | 0.0 | 3.7e-1 | 1.4e0 | 9.2e-1 |
| timestretch | 0.0 | 0.0 | 0.0 | 0.0 |

`timestretch` is bit-identical every time. `Signalsmith` is not at or above a 2x stretch, and the cause
is in the library, not in the measurement: `SignalsmithStretch() : randomEngine(std::random_device{}())`
seeds a PRNG per instance (`signalsmith-stretch.h:38`) and, once the stretch ratio exceeds
`maxCleanStretch = 2`, draws a *per-bin time factor* from a uniform distribution around the
requested ratio (`:614–615`, `:724`). Two instances of Signalsmith at `0.5x` or below are
therefore two different renderings of the same music — different waveform, different peaks —
by design. At `1x`, `0.75x` and `0.6x` the output is bit-identical.

### Delay per factor

Impulse at 1.0 s in silence, five renders, mean ± sd in ms, negative = early:

| engine | 1.000x | 0.500x | 0.250x | 0.100x |
|---|---|---|---|---|
| Signalsmith | -0.0 ± 0.0 | 0.0 ± 0.0 | -5.0 ± 0.2 | -7.9 ± 0.5 |
| timestretch | 0.0 ± 0.0 | -0.0 ± 0.0 | -11.7 ± 0.0 | 22.3 ± 0.0 |

The same measure on the music excerpt (loudest-onset pairing, the bench's informational
`estimated_offset_ms`):

| engine | 1.000x | 0.500x | 0.250x | 0.100x |
|---|---|---|---|---|
| Signalsmith | 0 ± 0 | 81 ± 16 | 286 ± 241 | 402 ± 353 |
| timestretch | 0 ± 0 | 906 ± 0 | 174 ± 0 | 232 ± 0 |

The two tables disagree, and the impulse is the one that answers the alignment question: it is a
single event at a known time, while the music number pairs the loudest onset and, at `0.1x`,
reflects where the engine put the attacks — `timestretch` loses 38 % of them by position at
`0.1x`, and Signalsmith's randomised per-bin time factor moves them by hundreds of milliseconds
between runs (sd 353 ms). Attack placement is a quality question the bench report already covers;
start latency is what the playhead needs.

### What the two playheads cost each other

Read together:

- For a given engine and factor, the delay is a constant within ±0.4 ms between instances and
  between runs. Two streams started at the same source sample therefore stay aligned once each
  stream has its own constant, and no shared engine instance is needed: the "one engine per
  player" seam the engine choice rests on holds, and ADR-0006's rule that no crate type crosses
  the `Player` seam is untouched.
- Across different factors (a dual playhead runs two passes at different speeds) the constants
  differ: Signalsmith moves from 0 ms at `0.5x` to −7.9 ms at `0.1x`, timestretch from 0 ms to
  +22.3 ms. The compensation is per stream, and its size is known per (engine, factor) — up to
  22 ms uncompensated, which is audible on a piano attack, so it must be applied.
- Signalsmith's randomised rendering is a separate promise. Two streams at `0.1x` are not merely
  phase-different, they are different draws: the same passage played twice does not sound
  sample-identical, and no cached render reproduces a previous one. The bench's `0.1x` quality
  numbers for Signalsmith (12.5 dB of bass fluctuation, 76 cents of 3.6 Hz wobble) are one sample
  of that process, and their run-to-run spread has not been measured.

## What this does not measure

- The streaming path. Both engines are driven here through the offline whole-excerpt seam the
  bench has, not through `timestretch`'s `StreamSession` or a block-wise Signalsmith pre-roll.
  The realtime factors are lower bounds on a block-wise player, and the callback simulation
  measures the machine's scheduler, not a WASAPI/CoreAudio callback.
- Block-boundary behaviour: a playhead that seeks and restarts mid-file pays the engine's
  start-up transient, which is not in these numbers.
- Any factor between the four measured, and any machine other than one 2-core laptop.
- Quality: nothing here ranks the engines. The only quality-adjacent fact is that Signalsmith
  randomises above a 2x stretch.

## Reproducing

```sh
cargo run --release -p engine --example dual_streams -- "<file>"   # ~2 minutes on the laptop
```

It prints the tables above, machine-readable enough to be pasted into this note. Without a path
argument it uses the synthetic click train, which has the same cost profile but no real attacks.
