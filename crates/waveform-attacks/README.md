# waveform-attacks

Throwaway code that answers
[#16](https://github.com/cbenz/transcribe-app/issues/16) — what the waveform looks like once a beat grid is
drawn over it, and which of five drawings makes an attack legible when a bar or beat line
crosses it. Nothing here is promoted to `crates/`: the answers go into the spec, the code goes.

It is a GPUI Kit app, not egui: [#11](https://github.com/cbenz/transcribe-app/issues/11) made
`crates/waveform-prototype` an archive.

## Run

```sh
cargo run --release -p waveform-attacks                       # Erroll Garner – Like It Is (2:48)
cargo run --release -p waveform-attacks -- piece.m4a          # any file symphonia reads
cargo run --release -p waveform-attacks -- --info             # duration, rate, the guessed grid
cargo run --release -p waveform-attacks -- --zoom 240 --variant 2 --look plain
cargo test -p waveform-attacks                                # writes the screenshot matrix
```

The window opens on the kept drawing: envelope and body in two colours, on the plain dark
surface, grid over the signal. Every other candidate is one key away, and the header states the
state a screenshot is in — bpm, whose grid it is, zoom, and how many pixels a beat and a bar
take.

| Key | Effect |
|---|---|
| `1` `2` `3` `4` `5` | envelope · envelope + body · envelope + attack ink · follower · bands |
| `g` | grid: over the signal → under it → as a background band → off |
| `l` | look: Blocks (the #7 look) ↔ Plain (the reference look) |
| `[` `]` | zoom out, in |
| `j` `k` | scroll a line down, up |
| `f` | fit the piece |

There is no audio output and no playhead: the question is the drawing under the grid.

## The screenshot matrix

`cargo test -p waveform-attacks` renders every candidate offscreen with
`HeadlessAppContext::capture_screenshot`, the path [#14](https://github.com/cbenz/transcribe-app/issues/14)'s
spike proved: no `Xvfb`, no window on screen, no focus taken. The PNGs land in `shots/`, one per
state the header names, at 1200×420 — four lines, the width of the window — and in the logical
pixels the app drew, halved back from the renderer's device scale.

| Shot | Shows |
|---|---|
| `variant-envelope` | one silhouette, one colour: today's `waveform_peaks` |
| `variant-body` | the reference: outer peak envelope, inner RMS body, two colours |
| `variant-onsets` | the envelope plus a full-height mark wherever onset strength clears 60 % |
| `variant-follower` | a fast-attack, slow-release follower as the silhouette |
| `variant-bands` | energy over 2 kHz outside, under 200 Hz inside |
| `grid-under`, `grid-band`, `grid-off` | where a grid line can go; the over case is `variant-body` |
| `kept-240`, `kept-600` | the kept drawing at 240 and 600 px/s, where a bar is 439 and 1098 px |
| `blocks-60`, `blocks-240` | the #7 look beside it, same estimator |
| `envelope-240`, `follower-240` | the two estimators on the same note attack |

## What the shots say

The two colours that work are peak envelope outside, RMS body inside, and they must share one
normaliser. Both are filled silhouettes around the same midline, the envelope painted first, so
where the body peaks it covers the envelope. The first pass scaled each series by its own 99th
percentile; the body, a loudness figure several times smaller than a peak, was stretched back up
until it filled the envelope and left the orange a one-pixel fringe. On one scale (`peak_norm`)
the orange sits visibly outside the blue: a dense passage reads as a thick orange fringe over a
wide body, a sparse one as a thin ribbon. That is the reference's reading, and it survives the
beat grid.

120 buckets a second holds until roughly 250 px/s. At 60 and 240 px/s the left edge of a piano
note is a vertical wall one column wide (`kept-240`), which lets the eye check whether a bar line
lands on a rise. At 600 px/s a bucket is 4.8 px and the silhouette becomes a staircase with a
5 px run per step (`kept-600`): an attack smears over two or three buckets, and the finest zoom
the prototype offers (0.1 s over a 1200 px line, near 1200 px/s) is four times worse than that.
The table's resolution has to follow the finest zoom rather than the fit one: either more buckets
(500 a second) or per-column min/max off a finer envelope at paint time. Per-column min/max is
sharp enough as an estimator; its time resolution is what runs out.

Attack ink buys nothing. Full-height onset marks (`variant-onsets`) fire about once every 10 px at
fit zoom, denser than the beats they are meant to be compared with, so the result is a picket
fence over the signal. A 90 ms refractory and a 60 % threshold do not separate them from the
music's own texture. What they were to supply, "is this vertical line an attack or a grid beat",
the envelope already gives: an attack is a vertical front, a beat is a line over it, and both are
legible at once when the signal is in colour on a dark surface.

The follower loses what the ticket cares about. A fast-attack, slow-release contour is
one-pixel-tall at fit zoom and identical to the envelope there, so it earns nothing; at 240 px/s
(`follower-240`) it replaces the vertical front with a four-bucket ramp and rounds the tops of
fortissimo notes into plateaus, the "peak silhouette that smears a piano attack" the ticket names
as disqualifying.

The bands are the weakest of the five. On one shared scale the high band carries almost no energy
in solo piano and the drawing collapses to a thread (`variant-bands`); scaled per band it would
look healthy and mean nothing, since each band would be stretched to the same height. The two
colours have to be commensurable for the comparison to be worth drawing, and peak against RMS is.

The Blocks look cannot carry the second colour. Pastels take dark ink, so on a block the body can
only be a second weight of the same black (`blocks-60`): it reads as a darker core, and the
separation orange-against-blue gives is gone. The parts also compete with the signal for
attention, and the grid lines vanish over the pale backgrounds. Keep Blocks for the parts; the
signal wants a plain surface when it has to carry two meanings.

The grid reads best over the signal. Under the blocks it is invisible, since the blocks are
opaque, and as a background band it is a faint stripe that the signal covers exactly where the
eye needs it (`grid-under`, `grid-band`). Over the signal, bars at 27–36 % white and beats at
13–18 % read against black and against both signal colours without competing with them. Bars
appear from 10 px of spacing, beats from 26 px; below that the beat lines turn into texture and
only bars are drawn (`grid_lines`).

## The grid is a guess, and the drawing does not depend on it

No tempo model exists in the app yet, and
[ADR-0008](https://github.com/cbenz/transcribe-app/docs/adr/0008-musical-time-is-derived-from-the-structure.md)
says musical time is derived from the structure — part starts and bar counts — not detected. This
prototype cannot borrow that, so `src/grid.rs` guesses one tempo and phase by combing the onset
strength: 131.2 bpm, phase 0.076 s, 4/4, on the default recording. `--bpm` and `--offset` set it by
hand when the ear disagrees, and the header always says which grid is on screen. A wrong guess is
a fact about the guess, not about the drawing: every verdict above is about how a vertical line
sits on a rise, and is unchanged by where the lines come from.

## What this does not prove

- One recording, solo piano, 168 s. Not tested on dense ensembles, on rubato, or on a piece long
  enough to make the decode hurt.
- The colour pair is chosen by eye on a dark surface; contrast against the app's light theme, and
  against the parts palette, is untested.
- The RMS body is one number per 8 ms bucket from a one-pole average over the whole file, not the
  per-column RMS a real player would compute on the fly.
- Nothing here is measured for cost: the scene is rebuilt every frame from the whole table, which
  a real player would not do.
