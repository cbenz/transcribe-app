# waveform-attacks

Throwaway code that answers
[#16](https://github.com/cbenz/transcribe-app/issues/16) — what the waveform looks like once a beat grid is
drawn over it, and which drawing makes an attack legible when a bar or beat line crosses it.
The app always draws the signal's envelope and offers one switch beside it: with or without the
RMS body. This crate draws those two next to three experiments that lost — attack ink, a
follower, two bands — kept in the code so a later reader can test them again before forgetting
them. Nothing here is promoted to `crates/`: the answers go into the spec, the code goes.

It is a GPUI Kit app, not egui: [#11](https://github.com/cbenz/transcribe-app/issues/11) made
`crates/waveform-prototype` an archive.

## Run

```sh
cargo run --release -p waveform-attacks                       # Erroll Garner – Like It Is (2:48), ticks, numbers on hover
cargo run --release -p waveform-attacks -- piece.m4a          # any file symphonia reads
cargo run --release -p waveform-attacks -- --info             # duration, rate, the guessed grid
cargo run --release -p waveform-attacks -- --zoom 240 --grid over --numbers always
cargo test -p waveform-attacks                                # writes the screenshot matrix
```

The window opens on the kept drawing: envelope and body in two colours, on the plain dark surface,
the grid as ticks in each card's top margin, the bar number written on hover. Every other
candidate is one key away, including the rejected ones, which stay in the crate so a reader can
see why they lost; the header states the state a screenshot is in — bpm, whose grid it is, zoom,
numbering, and how many pixels a beat and a bar take.

| Key | Effect |
|---|---|
| `1` `2` | envelope · envelope + body — with the body switch off, then on |
| `3` `4` `5` | attack ink · follower · bands — the rejected experiments |
| `g` | grid: over the signal → under it → as a background band → as ticks in the top margin → off |
| `n` | bar numbers: always → on hover → never |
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
| `variant-envelope` | the switch off: today's `waveform_peaks`, one silhouette, one colour |
| `variant-both` | the switch on: outer peak envelope, inner RMS body, two colours |
| `variant-onsets` | rejected: the envelope plus a full-height mark wherever onset strength clears 60 % |
| `variant-follower` | rejected: a fast-attack, slow-release follower as the silhouette |
| `variant-bands` | rejected: energy over 2 kHz outside, under 200 Hz inside |
| `grid-over`, `grid-under`, `grid-band`, `grid-off` | the other four places the grid can go; ticks is what `variant-*` shows |
| `ticks-240` | ticks at 240 px/s, where a bar is 439 px and a beat 110 px |
| `numbers-always`, `numbers-hover`, `numbers-never` | the three values of the numbering setting |
| `kept-240`, `kept-600` | the kept drawing at 240 and 600 px/s, where a bar is 439 and 1098 px |
| `blocks-60`, `blocks-240` | the #7 look beside it, same estimator |
| `envelope-240`, `follower-240` | the two estimators on the same note attack |

## What the shots say

The switch on is what the shots argue for: peak envelope outside, RMS body inside, on one shared
normaliser. Both are filled silhouettes around the same midline, the envelope painted first, so
where the body peaks it covers the envelope. The first pass scaled each series by its own 99th
percentile; the body, a loudness figure several times smaller than a peak, was stretched back up
until it filled the envelope and left the orange a one-pixel fringe. On one scale (`peak_norm`,
the 99.5th percentile of `|max|` over the file) the orange sits visibly outside the blue: a dense
passage reads as a thick orange fringe over a wide body, a sparse one as a thin ribbon. That is
the reference's reading, and it survives the beat grid.

What the two carry is worth stating, since the heights alone say nothing about why there are two.
Orange is `min`/`max` per bucket, aggregated over the buckets a drawn column spans, so it shows
the extremes of the waveform: what an attack does in one or two oscillations. Blue is `rms` over
the same span, symmetric around the midline, so it shows sustained power: how loud the note is
while it lasts. A legato chord is a wide blue band with a thin orange rim; an ff staccato is a
thin blue core inside a fat orange fringe. One colour draws both at the same height, which is why
a held chord and a struck one read alike in today's `waveform_peaks`. Because RMS is bounded by
the peak in every bucket, the body always sits inside the envelope by construction.

120 buckets a second holds until roughly 250 px/s. At 60 and 240 px/s the left edge of a piano
note is a vertical wall one column wide (`kept-240`), which lets the eye check whether a bar line
lands on a rise. At 600 px/s a bucket is 4.8 px and the silhouette becomes a staircase with a
5 px run per step (`kept-600`): an attack smears over two or three buckets, and the finest zoom
the prototype offers (0.1 s over a 1200 px line, near 1200 px/s) is four times worse than that.
The table's resolution has to follow the finest zoom rather than the fit one: either more buckets
(500 a second) or per-column min/max off a finer envelope at paint time. Per-column min/max is
sharp enough as an estimator; its time resolution is what runs out.

Attack ink is dropped, as a drawing and as an idea. Full-height marks (`variant-onsets`) fire
about once every 10 px at fit zoom, denser than the beats they would be compared with, so the
result is a picket fence over the signal; a 90 ms refractory and a 60 % threshold do not separate
them from the music's own texture, and nothing in the shot tells the eye where a beat should land
that the envelope's vertical front does not already say. It was also tried as an aid while placing
a mark; that goes with it, and what the canvas shows during a placement is a different question
this crate does not answer.

The body is drawn inside the envelope, never on its own: a shape that carries no reference cannot
say how close the loudness comes to the peak, which is the only thing it is there to say.

The follower loses what the ticket cares about. A fast-attack, slow-release contour is
one-pixel-tall at fit zoom and identical to the envelope there, so it earns nothing; at 240 px/s
(`follower-240`) it replaces the vertical front with a four-bucket ramp and rounds the tops of
fortissimo notes into plateaus, the "peak silhouette that smears a piano attack" the ticket names
as disqualifying.

The bands are the weakest of the five, and the confusing one. Outer is the signal above 2 kHz from
a one-pole high-pass, inner the signal below 200 Hz from a one-pole low-pass, both on one scale.
Solo piano keeps most of its energy below 2 kHz, so the outer band is close to the broadband
envelope and the inner one tracks loudness much as the RMS body does: the shot reads as the inside
of `variant-body` with different filters, and says less. On one shared scale the high band also
collapses to a thread; scaled per band it would look healthy and mean nothing, since each band
would be stretched to the same height. The two colours have to be commensurable for the comparison
to be worth drawing, and peak against RMS is.

The Blocks look cannot carry the second colour. Pastels take dark ink, so on a block the body can
only be a second weight of the same black (`blocks-60`): it reads as a darker core, and the
separation orange-against-blue gives is gone. The parts also compete with the signal for
attention, and the grid lines vanish over the pale backgrounds. Keep Blocks for the parts; the
signal wants a plain surface when it has to carry two meanings.

The grid goes in the top margin. A bar keeps a 9 px mark and a beat 4 px, both at the top of each
card, so the only vertical lines that cross the waveform are the attacks themselves. That is the
comparison the ticket is about, made unambiguous: an attack and a beat cannot be mistaken for one
another when only one of them is a full-height line. It costs a travel: to read whether a beat
lands on a rise, the eye goes from the margin down through a 96 px card, where a line over the
signal runs into the attack and the judgement is immediate.

Over the signal is the other good placement (`grid-over`), and the one to reach for when that
immediate reading matters more than the clean picture: bars at 27–36 % white and beats at 13–18 %
read against black and against both signal colours. Under the blocks the grid is invisible, since
the blocks are opaque; as a background band it is a faint stripe that the signal covers exactly
where the eye needs it. Both are kept as modes and neither is the default.

Bars appear from 10 px of spacing, beats from 26; below that the beat lines turn into texture and
only bars are drawn (`grid_lines`). Bar numbers sit in the margin beside their tick: `always`
writes one per bar and halves the step while a bar is narrower than 34 px, so labels stop
colliding; `on hover` writes the bar the pointer is over and nothing else, which needs no room at
all and is the default; `never` leaves the margin to the ticks. At 60 px/s a bar is 110 px, so
`always` is readable there and only gets crowded on a short line or far out.

## The grid is a guess, and the drawing does not depend on it

No tempo model exists in the app yet, and
[ADR-0008](https://github.com/cbenz/transcribe-app/docs/adr/0008-musical-time-is-derived-from-the-structure.md)
says musical time is derived from the structure — part starts and bar counts — not detected. This
prototype cannot borrow that, so `src/grid.rs` guesses one tempo and phase by combing the onset
strength: 131.2 bpm, phase 0.076 s, 4/4, on the default recording. `--bpm` and `--offset` set it by
hand when the ear disagrees, and the header always says which grid is on screen. A wrong guess is
a fact about the guess, not about the drawing: every verdict above is about how a vertical line
sits on a rise, and is unchanged by where the lines come from.

## The switch, and what it touches

The body is a user preference, not a property of the project: the rate unit follows the same rule
([#22](https://github.com/cbenz/transcribe-app/issues/22): a view, chosen once in the preferences),
and nothing derived is written to the `.transcribe` file
([#17](https://github.com/cbenz/transcribe-app/issues/17)).

The look and the switch interact, and no shot here settles it. On the Blocks surface the body
cannot have a second hue, since pastels take dark ink, so either the body is offered on the plain
surface only, or the look and the switch become one choice.

## Two surfaces, not one winner

The plain dark surface with the signal in colour is the one to reach for when the work is the
signal itself: placing a mark, listening for an attack, following the loudness of a passage. The
Blocks look keeps its use where the parts are the subject. Whether the app ever lets the user
switch between those two readings as two workspaces, one hiding the structure, is hypothetical
and not decided here; if it becomes real it belongs with
[#34](https://github.com/cbenz/transcribe-app/issues/34) (named layouts) or
[#24](https://github.com/cbenz/transcribe-app/issues/24) (screen inventory), not with this
ticket.

## What this does not prove

- One recording, solo piano, 168 s. Not tested on dense ensembles, on rubato, or on a piece long
  enough to make the decode hurt.
- The colour pair is chosen by eye on a dark surface; contrast against the app's light theme, and
  against the parts palette, is untested.
- The RMS body is one number per 8 ms bucket from a one-pole average over the whole file, not the
  per-column RMS a real player would compute on the fly.
- Nothing here is measured for cost: the scene is rebuilt every frame from the whole table, which
  a real player would not do.
