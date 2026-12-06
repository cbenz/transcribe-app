# Time-stretching engines usable from Rust (desktop real-time player)

Research note, written 2026-11. Facts taken from crates.io/docs.rs, the upstream
repositories and vendor documentation; licence and version data as of that date.
Context assumed: decode with `symphonia`, output with `cpal`/`rodio`, optional
resampling with `rubato`. Requirements implied: streaming push/pull in the audio
callback, changeable ratio, pitch independent from tempo, low and *reported*
latency, no allocation or locking in the callback.

## Summary of the field

Three engines are credible for a music player (Signalsmith Stretch, Rubber Band,
Bungee). Two are speech-only or offline-only (Sonic, PaulStretch). Two are legacy
choices with quality ceilings (SoundTouch, FFmpeg `atempo`). The Rust bindings are
thinner than the C/C++ libraries they wrap in every case — the engine choice is
mostly a licence + quality decision, and the binding is something you may end up
owning yourself.

## Engines

### Signalsmith Stretch — `signalsmith-stretch` 0.1.3

- **Crate**: [`signalsmith-stretch`](https://crates.io/crates/signalsmith-stretch)
  0.1.3 (published 2025-09-18), MIT, by colinmarc.
  [repo](https://github.com/colinmarc/signalsmith-stretch-rs) — 14 stars, 192k
  all-time downloads, last commit 2026-06-11
  ([commits](https://api.github.com/repos/colinmarc/signalsmith-stretch-rs/commits)).
  Vendors the C++ core as a git submodule and generates bindings with bindgen, so
  the crate build needs `libclang` and a C++ compiler.
- **Engine**: [Signalsmith Stretch](https://signalsmith-audio.co.uk/code/stretch/),
  header-only C++11, **MIT**
  ([GitHub mirror](https://github.com/Signalsmith-Audio/signalsmith-stretch), 580
  stars, pushed 2026-10-22).
- **Alternative crate**: [`ssstretch`](https://crates.io/crates/ssstretch) 0.1.0
  (2026-10-07, MIT, [`cxx`](https://cxx.rs) based, no libclang needed) — single
  owner, repository link is dead, effectively unmaintained. Ignore unless
  `cxx`-only builds matter.
- **API shape**: interleaved `f32` slices. `process(&input, &mut output)` where the
  two frame counts differ — the stretch ratio *is* `out_frames / in_frames`, there
  is no tempo setter. Pitch is set separately
  (`set_transpose_factor_semitones`), formant shift too, and
  `input_latency()`/`output_latency()` are reported in frames
  ([docs](https://docs.rs/signalsmith-stretch/latest/signalsmith_stretch/struct.Stretch.html)).
- **Real-time behaviour**: `process` copies straight into the core
  ([wrapper.cpp](https://github.com/colinmarc/signalsmith-stretch-rs/blob/main/src/wrapper.cpp)),
  no allocation per call; allocation happens in construct/configure/reset.
  Default preset is an STFT with 0.12 s block and 0.03 s hop
  ([signalsmith-stretch.h](https://github.com/Signalsmith-Audio/signalsmith-stretch/blob/master/signalsmith-stretch.h)),
  i.e. reported input latency around 60 ms at 48 kHz — users report running
  it with 5 ms device buffers comfortably
  ([Mixxx PR #15902](https://github.com/mixxxdj/mixxx/pull/15902) — still **open**,
  not merged, so treat as one developer's comparison, not product adoption).
  Caveat: `seek()` (used for pre-roll) allocates internally — call it off the
  audio thread.
- **Quality**: best-in-class in the vendor-independent measurements published by
  Parabola Research (the Bungee author) in January 2026: near-zero frequency
  error and a low noise floor on synthetic tones
  ([comparison page](https://bungee.parabolaresearch.com/compare-audio-stretch-tempo-pitch-change.html)).
  Same source, listening samples: it is in the top group with Bungee Pro and
  elastique. The Mixxx and JUCE-forum reports describe it as equal to or better
  than Rubber Band 3 on vocals, at several times less CPU
  ([JUCE thread](https://forum.juce.com/t/realtime-rubberband-pitchshifter-working-example/46874/19),
  [KVR thread](https://www.kvraudio.com/forum/viewtopic.php?t=623537)).

### Rubber Band — `rubberband` 0.1.5

- **Crate**: [`rubberband`](https://crates.io/crates/rubberband) 0.1.5
  (2026-09-18), **GPL-2.0-or-later**, by jefflongo,
  [repo](https://github.com/jefflongo/rubberband-rs) — brand new (Sept 2026),
  0 stars, one owner, 5 releases in 9 days. Vendors Rubber Band v4.0.0 through
  `rubberband-sys` + bindgen (Clang ≥ 9 required, no system install)
  ([crate docs](https://docs.rs/crate/rubberband/latest)).
- **Engine**: [Rubber Band Library](https://breakfastquay.com/rubberband/) 4.0.0
  (tag [v4.0.0](https://github.com/breakfastquay/rubberband/tags), Oct 2024;
  mirror last pushed 2025-03). Dual licence: **GPL**, or a paid commercial
  licence for proprietary apps ([licence page](https://breakfastquay.com/rubberband/license.html)).
- **API shape**: de-interleaved planar `&[&[f32]]`. Push/pull:
  `process(input, is_final)`, then `available()` / `retrieve(out)`; time ratio
  and pitch scale are independent (`set_time_ratio` is a *duration* ratio,
  `set_pitch_scale` a frequency ratio). Two engines, R2 (faster) and R3 (finer),
  plus formant preserve/shift, transient and window flags, and `PROCESS_REALTIME`
  vs `PROCESS_OFFLINE` (offline needs a `study` pass and cannot change ratios)
  ([docs](https://docs.rs/rubberband/latest/rubberband/struct.Stretcher.html)).
  Two-call API means a ring buffer you own, and the real-time mode does no
  automatic latency compensation — look at `preferred_start_pad`,
  `samples_required`, `set_max_process_size`.
- **Real-time**: v4 real-time mode is lock-free streaming and both ratios can
  move live ([vendor claim](https://breakfastquay.com/rubberband/why.html)), but
  R3 is deliberately *not* transparent at ratio 1.0 in real-time mode, and only
  44.1/48 kHz are advised — the maintainer explains both in
  [issue #84](https://github.com/breakfastquay/rubberband/issues/84). A player
  must bypass the stretcher at 1.0× and resample odd rates.
- **Quality**: the reference implementation of the last decade — default in
  Tenacity ([issue #361](https://codeberg.org/tenacityteam/tenacity/issues/361)),
  an option in Mixxx alongside SoundTouch, used by Ardour and REAPER. Vendor
  quotes on their own site are marketing; the independent measurement shows a
  consistent ~−2.5 dB secondary component on tones, i.e. slightly less clean
  than Signalsmith on synthetic material but well ahead of SoundTouch.

### SoundTouch — `soundtouch` 0.5.4

- **Crate**: [`soundtouch`](https://crates.io/crates/soundtouch) 0.5.4
  (2026-03-23), **LGPL-2.1**, [repo](https://github.com/Cyanistic/soundtouch)
  (3 stars), wraps SoundTouch 2.3.3 through `soundtouch-ffi` with static or
  dynamic linking ([crate docs](https://docs.rs/crate/soundtouch/latest)).
- **Engine**: [SoundTouch](https://www.surina.net/soundtouch/) 2.3.3 (Windows
  binaries Mar 2024), **LGPL-2.1** with a paid royalty-free licence on request.
- **API shape**: FIFO push/pull — `put_samples` / `receive_samples`, with
  `num_unprocessed_samples`, `receive_samples` must be drained between pushes.
  **Mono or stereo only.** Tempo, pitch and rate are three separate setters;
  latency is "max ~100 ms" by the vendor's own description
  ([features](https://www.surina.net/soundtouch/),
  [docs](https://docs.rs/soundtouch/latest/soundtouch/struct.SoundTouch.html)).
- **Quality**: the weak point. Tenacity's tracking issue states plainly that
  SoundTouch "does not sound very good" and only kept it as a cheap option; Mixxx
  keeps it for the same reason (low CPU). Tonal/transient measurements place it
  below Rubber Band and Signalsmith at every ratio.
- **Licence friction**: LGPL-2.1 with static linking requires giving the user a
  way to relink against a modified library. For a closed-source desktop binary
  that is real work (ship object files or the `.so`/`.dylib`).

### Sonic — `libsonic` 0.1.0 (Rust port) / `sonic-sys` 1.0.0 (dead packaging)

- **Crates**: [`libsonic`](https://crates.io/crates/libsonic) 0.1.0 (2026-10-14),
  **Apache-2.0**, [repo](https://github.com/ZirekHQ/libsonic-rs) — 1 star, safe
  pure-Rust port, behaviour-matched to `sonic.c`. Also
  [`sonic-sys`](https://crates.io/crates/sonic-sys) 1.0.0, which bizarrely
  declares **GPL-3.0-or-later** while wrapping an Apache-2.0 C library (packaging
  from a TTS side project, 29 downloads) — do not use it.
- **Engine**: [Sonic](https://github.com/waywardgeek/sonic), ANSI C, **Apache-2.0**,
  Bill Cox, 703 stars, still pushed 2026-03.
- **API shape**: streaming `write`/`read` with `speed`, `pitch`, `rate`, `volume`,
  `quality`; pitch-synchronous (AMDF), tuned for 65–400 Hz voices, speed-ups up to
  6× ([sonic.h](https://github.com/waywardgeek/sonic/blob/master/sonic.h)). Very
  cheap, tiny fixed latency, no FFT.
- **Quality**: excellent for speech, unusable for music — the Parabola tone test
  shows frequency errors of 89–91 cents and a −20 dB fundamental at some
  settings. Only an option if the product ever needs 3–6× audiobook speed.

### Bungee — `bungee-rs` 0.1.1 (abandoned binding)

- **Engine**: [Bungee](https://github.com/bungee-audio-stretch/bungee) v2.4.39
  (2026-10-30), **MPL-2.0**, 363 stars, active. MPL is file-level copyleft: fine
  to embed in a proprietary app as long as you publish changes to Bungee's own
  files. "Bungee Pro" is the paid version.
- **API shape**: two modes, both real-time capable —
  *granular* (you drive each ~10 ms grain with `position`, `speed`, `pitch`;
  supports reverse and zero speed) and *streaming* (chunk push/pull, forward
  only, built for JUCE/FFmpeg-style pipelines)
  ([README](https://github.com/bungee-audio-stretch/bungee)).
- **Quality**: strong on slow-motion and scrub, competitive on tones with
  elastique/Bungee Pro in its author's own comparison (self-published, so
  discounted, but the measurement methodology is documented and reproducible).
- **Rust binding**: [`bungee-rs`](https://crates.io/crates/bungee-rs) 0.1.1
  (2025-09-28; 0.2.0 published 2026-02 and **yanked**), MPL-2.0,
  [repo **archived** 2026-03](https://github.com/emuell/bungee-rs), docs.rs build
  failed, needs `--recurse-submodules` and CMake. Treat as unmaintained: use
  Bungee only if you are willing to write the ~200 line FFI yourself.

### PaulStretch — no crate

- **Engine**: [paulstretch_cpp](https://github.com/paulnasca/paulstretch_cpp),
  **GPL-2.0**, 838 stars, last push 2024-05. No Rust binding on crates.io (the
  `paulstretch` name does not exist there; the closest things are unrelated
  phase-vocoder crates).
- **Why it is out**: it is an *offline* algorithm — huge FFT windows (seconds),
  phase randomisation, non-causal, so latency is measured in seconds and the
  output is deliberately smeared. Measurements show the fundamental attenuated
  by ~20–30 dB with a noise floor near −5 dB, i.e. pitch content is destroyed.
  GPL plus these properties rule it out for a player. Sound-design use only.

### FFmpeg `atempo`

- Not a crate: an `libavfilter` filter (`af_atempo.c`, LGPL-2.1+ inside FFmpeg).
  Reachable from Rust through [`ffmpeg-next`](https://crates.io/crates/ffmpeg-next)
  9.1.0 (crate licence WTFPL, but it links LGPL/GPL FFmpeg).
- **Algorithm**: WSOLA, window `sample_rate / 24` (≈ 41 ms at 48 kHz), with an FFT
  cross-correlation search ([source](https://github.com/FFmpeg/FFmpeg/blob/master/libavfilter/af_atempo.c)).
- **API/limits**: `atempo` accepts only a tempo, range **[0.5, 100.0]**, no pitch
  control at all, and above 2× "will skip some samples rather than blend them"
  ([FFmpeg filters docs](https://ffmpeg.org/ffmpeg-filters.html#atempo)). Changing
  the tempo reinitialises the filter and clears its buffers.
- **Fit**: dragging in libavfilter (plus swresample, plus dynamic libs, plus a
  C build) to get a mid-quality WSOLA with no pitch shift is a poor trade when a
  decoder is already `symphonia` and the output is `cpal`.

### The `stretch` crate is a false lead

`stretch` on crates.io is **vislyhq/stretch**, a Flexbox layout engine. There is
no audio crate by that name. The pure-Rust alternatives worth knowing are:

| Crate | Version | Licence | Notes |
|---|---|---|---|
| [`timestretch`](https://crates.io/crates/timestretch) | 0.16.0 | MIT | [robmorgan/timestretch-rs](https://github.com/robmorgan/timestretch-rs), 28 stars, first release 2026-02, last push 2026-10-31. Phase-vocoder with keylock, prepare-then-process with **no allocation or locking** in processing, explicit `TempoRate`/`PitchRatio`/`DurationRatio` types, host-driven `StreamSession`. Claims EDM focus; quality evidence is self-published (`benchmarks/QUALIFICATION.md`), no independent measurement. |
| [`wsola`](https://crates.io/crates/wsola) | 0.3.0 | MIT | Pure-Rust WSOLA, tempo only ([jhheider/pdcst](https://github.com/jhheider/pdcst)). |
| [`rodio-wsola`](https://crates.io/crates/rodio-wsola) | 0.2.0 | — | WSOLA exposed as a `rodio` `Source`; tempo only, no pitch. |

## Comparative table

| Engine / crate | Version (date) | Licence | Last activity | API | Pitch separate | Real-time fit | Quality reputation |
|---|---|---|---|---|---|---|---|
| **signalsmith-stretch** | 0.1.3 (2025-09) | MIT (crate + engine) | commit 2026-06; C++ core 2026-10 | interleaved `f32`, `process(in, out)`, ratio = frame ratio, latencies reported | yes (+ formant) | good: no alloc in `process`, ~60 ms reported latency at 48 k, ratio free per block | top group (independent tone test); ≥ RB3 on vocals per 2 dev reports |
| **rubberband** | 0.1.5 (2026-09) | **GPL-2.0-or-later** (or paid) | binding 2026-09 (0 stars); engine v4.0.0 Oct 2024 | planar `&[&[f32]]`, `process` + `available`/`retrieve`, R2/R3 engines | yes (+ formant) | good: lock-free RT mode; must bypass at 1.0×, 44.1/48 k advised, own ring buffer | reference quality, widely shipped (Ardour, Mixxx, Tenacity) |
| **soundtouch** | 0.5.4 (2026-03) | **LGPL-2.1** | 2026-03 | FIFO `put`/`receive`, mono/stereo only | yes (tempo/pitch/rate) | OK: ~100 ms latency, cheap CPU, batch internal buffering | weakest of the maintained set; kept for CPU cost |
| **libsonic** (Sonic) | 0.1.0 (2026-10) | Apache-2.0 (C lib + port) | C lib 2026-03 | `write`/`read` stream, speed/pitch/rate | yes | excellent (no FFT, tiny latency) | speech only; 89–91 cent tone error, unusable for music |
| **bungee** (via `bungee-rs`) | 0.1.1 (2025-09); engine 2.4.39 (2026-10) | **MPL-2.0** | binding repo archived 2026-03; engine active | granular (position/speed/pitch, reverse) or streaming push/pull | yes | excellent: grain-based, lowest latency, scrub/reverse | good, close to elastique/Bungee Pro on tones (self-published) |
| **paulstretch** | — | **GPL-2.0** | 2024-05 | offline buffer only | n/a | none: seconds of latency, non-causal | destroys tonal content by design |
| **ffmpeg atempo** | inside FFmpeg, via `ffmpeg-next` 9.1.0 | LGPL-2.1+ (FFmpeg) | active | filter graph, tempo only, [0.5, 100] | **no** | poor: buffer reset on change, >2× sample skipping | mid WSOLA |
| **timestretch** (pure Rust) | 0.16.0 (2026-10) | MIT | 2026-10 | host-driven session, no alloc in process | yes (keylock) | good by design, unproven in the field | unknown; self-published only |

## Recommendation

**Ship Signalsmith Stretch through the `signalsmith-stretch` crate.**

1. **Licence is decided, not negotiated.** MIT on both sides. Rubber Band's
   GPL-2.0 forces either a GPL product or a commercial licence purchase;
   SoundTouch's LGPL forces relinking work for a static Rust binary.
2. **Quality is at the top of the available set** in the only public
   cross-implementation measurement (tones, transients, listening samples), and
   independent developers report it ahead of Rubber Band 3 on vocals with less
   CPU.
3. **The API is the shape this app needs**: interleaved `f32`, the ratio expressed
   by the frame counts you push and pull, pitch and formant as separate setters,
   and latency reported in frames so `cpal`/`rodio` buffers can be compensated.
4. **The Rust wrapper is thin and safe enough for now**: no allocation per
   `process`, explicit `Drop`, `Send + Sync`. You pay a build-time dependency on
   `libclang` and a C++ toolchain; that is a CI cost, not an architecture choice.

Keep these conditions:

- Run the stretcher at the device rate (48 kHz typically) and wrap the decoded
  `symphonia` output through `rubato` when the file rate differs.
- Do the pre-roll with `seek()` on a control thread, never in the callback — it
  allocates.
- Compensate latency as `input_latency + ratio * output_latency` and start output
  only after the pre-roll, or the first seconds drift.
- Don't use `rodio::Source::speed()` for tempo: it changes the sample rate, i.e.
  it is varispeed and shifts pitch
  ([rodio source](https://github.com/RustAudio/rodio/blob/master/src/source/speed.rs)).
  Wrap the stretcher in a custom `Source` (or drive `cpal` directly) instead.

**Second choice: Rubber Band R3**, if the product can live with GPL (or the
licence fee) and you want the most battle-tested engine. Then do not depend on
the 4-month-old, single-maintainer `rubberband` crate blindly; it vendors v4.0.0
and builds with bindgen, so vendoring it or writing your own thin FFI over the
stable C API is a reasonable hedge. Bypass the stretcher at 1.0× (R3 real-time is
not transparent at unity) and stick to 44.1/48 kHz.

**Not recommended**: SoundTouch (quality ceiling + LGPL static-link work),
Sonic (speech only), PaulStretch (offline, GPL, destroys timbre), FFmpeg `atempo`
(no pitch control, filter-graph weight, buffer resets), `bungee-rs` (archived
binding; the engine is good and worth revisiting only if you need scrub or
reverse playback, in which case bind it directly). The pure-Rust `timestretch`
crate is the fallback if shipping a C++ toolchain is impossible, but it has no
independent quality evidence and one author — pilot it, don't commit to it.

## What is still unverified

- No public CPU or allocation benchmark per engine at fixed block sizes; the
  numbers circulating (5 ms vs 10–20 ms buffers) come from individual developers
  in forum threads, not measurements.
- The Parabola comparison is the best public data, but it is run by the author of
  one of the engines being compared, on rendered files, and cannot say anything
  about live latency or CPU.
- All three viable Rust bindings are young (0.1.x, single maintainer). Budget for
  the possibility of owning the FFI layer.
- A one-day spike should settle it: 2 minutes of 48 kHz stereo, ratios 0.8×/1.0×/
  1.25×, 128-frame callback budget, allocation counter around `process`, and an
  A/B against Rubber Band R3 on the same excerpts.

## Sources

- Signalsmith Stretch (engine, MIT, usage/latency): <https://signalsmith-audio.co.uk/code/stretch/>
- Signalsmith core defaults and latency maths: <https://github.com/Signalsmith-Audio/signalsmith-stretch/blob/master/signalsmith-stretch.h>
- `signalsmith-stretch` crate: <https://crates.io/crates/signalsmith-stretch> · <https://docs.rs/signalsmith-stretch/latest/signalsmith_stretch/struct.Stretch.html> · <https://github.com/colinmarc/signalsmith-stretch-rs>
- `ssstretch` crate: <https://crates.io/crates/ssstretch>
- Rubber Band (engine, licensing, real-time claims): <https://breakfastquay.com/rubberband/> · <https://breakfastquay.com/rubberband/why.html> · <https://breakfastquay.com/rubberband/license.html>
- Rubber Band v4.0.0 tag: <https://github.com/breakfastquay/rubberband/tags>
- Rubber Band R3 real-time caveats: <https://github.com/breakfastquay/rubberband/issues/84>
- `rubberband` crate + API: <https://crates.io/crates/rubberband> · <https://docs.rs/rubberband/latest/rubberband/struct.Stretcher.html> · <https://docs.rs/rubberband/latest/rubberband/struct.Options.html>
- SoundTouch: <https://www.surina.net/soundtouch/> · <https://www.surina.net/soundtouch/download.html> · <https://docs.rs/soundtouch/latest/soundtouch/struct.SoundTouch.html> · <https://crates.io/crates/soundtouch>
- Sonic: <https://github.com/waywardgeek/sonic> · <https://crates.io/crates/libsonic> · <https://crates.io/crates/sonic-sys>
- Bungee: <https://github.com/bungee-audio-stretch/bungee> · <https://crates.io/crates/bungee-rs> · <https://docs.rs/bungee-rs/latest/bungee_rs/>
- PaulStretch: <https://github.com/paulnasca/paulstretch_cpp>
- FFmpeg `atempo`: <https://ffmpeg.org/ffmpeg-filters.html#atempo> · <https://github.com/FFmpeg/FFmpeg/blob/master/libavfilter/af_atempo.c> · <https://crates.io/crates/ffmpeg-next>
- Cross-implementation measurements and listening samples (Jan 2026): <https://bungee.parabolaresearch.com/compare-audio-stretch-tempo-pitch-change.html>
- Independent developer reports: <https://github.com/mixxxdj/mixxx/pull/15902> · <https://forum.juce.com/t/realtime-rubberband-pitchshifter-working-example/46874/19> · <https://www.kvraudio.com/forum/viewtopic.php?t=623537> · <https://codeberg.org/tenacityteam/tenacity/issues/361>
- Pure-Rust alternatives: <https://crates.io/crates/timestretch> · <https://github.com/robmorgan/timestretch-rs> · <https://crates.io/crates/wsola>
- `rodio` speed semantics (varispeed, not time-stretch): <https://github.com/RustAudio/rodio/blob/master/src/source/speed.rs>
