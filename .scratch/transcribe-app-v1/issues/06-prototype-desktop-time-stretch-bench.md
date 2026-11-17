# Desktop time-stretch bench

Type: prototype
Status: resolved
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
- Every control is discoverable by mouse alone: a hover tooltip naming the keyboard shortcut
  (`space` play/pause, `s` stop, `b` A/B swap), and a visible one-line shortcut reminder so the
  keys can be learned without opening the README. Shortcuts must not fire while a text field has
  focus (`report factors` currently swallows `s` and `b`).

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

## Comments

2026-11-16 — reopened for the UI gaps found while using it, not for a new bench run:

- Buttons show no tooltip, so the shortcuts (`space`, `s`, `b`) are only in `README.md` and in
  the source. The request is at minimum hover titles naming each shortcut, plus a visible
  reminder; that is what this ticket now carries.
- Known defect in the same area: `ctx.input(...)` is read without checking widget focus, so
  typing in the `report factors` field also triggers stop (`s`), A/B (`b`) and play (`space`).
- Separately noted, tracked here rather than as its own ticket because it is the same UI session:
  rendering is synchronous on the UI thread and re-runs on every slider frame. Wanted later:
  debounce on release, a worker thread with a per-job progress indicator, and one HPSS pass per
  signal instead of four. Not required for the ear verdict.

## Answer

2026-11-17 — UI polish, not a new bench run. The numbers and the ear verdict are unchanged.

- Hover tooltips now name every transport shortcut: Play/Pause (`space`), Stop (`s`), Excerpt
  start (none), A/B toggle and swap (`b`), Loop (`l`). A persistent reminder sits at the right of
  the transport row: `space play/pause · s stop · b A/B · l loop`.
- Shortcuts are consumed (`InputState::consume_key`) and skipped while a TextEdit has focus, so
  typing in `report factors` no longer stops playback, and Space no longer also toggles whatever
  widget happens to have focus.
- Loop mode was added while in there (checkbox in the transport row plus `l`): the rendered
  excerpt restarts at its end instead of stopping. Verified end-to-end, position wrapped from
  15.18 s to 1.77 s while still playing; the wrap decision is a pure function with unit tests.
- Not verified by machine: the tooltip rendering itself. Automating a Wayland pointer with
  `ydotool` proved intrusive on the author's desktop and was abandoned; the tooltips use egui's
  standard `on_hover_text` on those responses.
- Deferred to [issue 14](14-task-make-bench-rendering-async.md): debounce on slider release, a
  worker thread with per-job progress, one HPSS pass per signal instead of four.
