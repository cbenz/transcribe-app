# The playback rate: its unit, and how the user dictates it

Type: grilling
Status: open
Blocked by: 19

## Question

How does the user set the playback rate, and in what unit does the app state it?

[Ticket 07](07-grilling-choose-the-engine.md) settled the factor as a ratio only: a `0.1x`–`2x`
slider, an exact value typed in a field beside it, and hard bounds of `0.05x`–`4x` in the
`Session`. The desired behaviour is wider: the same rate readable and enterable as a **tempo in
BPM**, as a **percentage** (`50%`) or as a **ratio** (`0.5x`), plus a **tap button** like a
metronome's, for the user who does not know the number.

`timestretch` shows that the naming is not neutral. Its rate type is called `TempoRate` — source
time over output time, so 2 means twice as fast — and it can be built from two tempos,
`TempoRate::from_bpm(current, target)`. Its inverse is `DurationRatio`. Both are bounded
1/32–4 (`−96.875%` to `+300%`), so the two vocabularies disagree about which direction the number
grows: a slower playback is `0.5x` but also `50%` but also a *lower* BPM.

To settle:

1. **One value, three views, or three fields?** Is the `Session` rate a single number whose unit is
   a display preference (a `Session` or a preference field of its own), or does the unit belong to
   the control? What is the stored truth, and what does the project file write?
2. **The percent trap.** `50%` — half the speed, or a 50% *slowdown* (which is `0.667x`)? Metronomes
   and DAWs differ. Pick one and say it in the interface.
3. **Precision.** A `%` rounds to two or three significant digits, a BPM to one decimal; typing
   `100` BPM against a detected `128` gives `0.78125x`. What wins when the user switches units —
   does the value snap, and does the file keep the ratio or the pair of tempos? This is where
   [ticket 19](19-grilling-tempo-model.md)'s answer decides whether a bpm entry can even be stored.
4. **The slider's track.** In what unit does the track move — the current display unit, or always
   the ratio? Is `0.05x`–`4x` still the bound in every unit, and what happens at the ends?
5. **Tap tempo: what does the tap declare?** Tapping along with what you *hear* yields the target
   tempo; tapping along with what you *want* yields it directly; either way the divide by the source
   tempo gives the rate, and at `1.0x` the two coincide. Does the tap set the rate, or the piece's
   tempo, or does it depend on whether playback is running? The algorithm is a decision too: a
   median over the last N intervals, a timeout that starts a new session, the minimum number of
   taps before a value is published, and whether the last interval is weighted down.
6. **Typed BPM: shift the rate or retune the piece?** Typing `100` while a piece is said to be
   `128` either slows playback to `0.78125x` or re-declares the piece as `100` and leaves the rate.
   There is no third option, and the interface has to be unambiguous about which one it offers.
7. **Keyboard.** The existing rate commands step by what — one percent, one BPM, a fixed ratio? In
   which unit is the step defined?

Out of this comes an amendment to [ADR-0005](../../../docs/adr/0005-the-player-ships-more-than-one-engine.md)
or a new ADR, and the rate half of [the scope ticket](10-grilling-v1-scope-and-screens.md).

## What ticket 19 settled, before this one starts

- The **rate** is the stored truth, in the `Session`. The **target tempo** is a notation of it,
  available only where the part covering the playhead has a grid: there, typing a target tempo
  writes `rate = target / source`. Where it has none, there is no source tempo to divide, so the
  interface falls back to the rate alone. This answers the "pair of tempos" half of the precision
  question: the file keeps one rate.
- No tempo is stored anywhere (ADR-0008), so a typed BPM can never be written as a tempo field —
  it either writes the rate (this ticket) or moves a part boundary (ticket 19).
- The tap is already specified for the tempo side (median of the last 8 intervals, 2 s cold,
  20–300 BPM). If the rate also offers a tap, it reuses that one rather than growing a second.

## Comments
