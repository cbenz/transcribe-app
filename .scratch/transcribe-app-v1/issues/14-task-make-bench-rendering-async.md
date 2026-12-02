# Make the bench rendering asynchronous and cheap

Type: task
Status: open
Blocked by: 18

## Question

Why does the bench feel slow while dragging the speed slider, and what is the smallest change
that makes it responsive without changing any measurement?

Known causes, from reading the current `crates/stretch-bench/src/app.rs` and
`crates/engine/src/metrics/`:

- The speed and excerpt sliders set `needs_render`, and `ui()` renders the active tab
  synchronously in the same frame. Dragging triggers one full render per UI frame.
- The render includes the metrics: `measure_render` calls `estimate_offset` (which analyses both
  signals, HPSS included), then `measure` → `compare` (which analyses both again). Four HPSS
  passes per render, each a 17×17 median filter over the spectrogram.
- `Write measurements` renders every engine at every report factor in one blocking call.

Wanted, in this order:

- Debounce: render on slider release (`drag_stopped`) or after ~200 ms of inactivity.
- Worker thread: one job at a time is enough; the UI drains results with `try_recv`, drops
  results whose key no longer matches, and shows a spinner with jobs done / jobs queued, elapsed
  time and a cancel button. Same path for the batch report.
- Keep the last few renders in a cache keyed by `(engine, excerpt start, excerpt length, speed)`
  so tab switches and slider returns are instant.
- One HPSS analysis per signal per render; `compare` should accept pre-computed statistics.
- Graininess and envelope modulation already share the STFT; keep that.

Not in scope: intra-render progress (needs a chunked variant of `TimeStretchEngine::render`, the
same work as the streaming playback path) and the listening-time slowness of 0.1x rendering,
which is CPU-bound by the engines themselves.
