# The player ships more than one time-stretch engine

*Amended by [ADR-0009](0009-the-default-engine-is-timestretch.md): the set and the licence
conclusion stand; the default engine, Rubber Band's place and formant preservation were settled by
the ear verdict ADR-0005 left open.*

The app slows a recording down to 0.1x to be transcribed, and the desktop bench measured four
engines at that factor: none of them dominates. Signalsmith keeps every attack and costs a third
of Rubber Band's CPU but wobbles the bass by 12.5 dB at 0.1x; timestretch is the least grainy and
the cleanest in the bass but misplaces 38 % of attacks; Rubber Band has the least added graininess
and loses 3.3 dB of attack level. Reading that vector as "pick a winner" would have thrown away
the ensemble, so v1 ships **more than one engine and lets the user choose in the preferences**,
one at a time.

The v1 set is **Signalsmith Stretch and timestretch**. SoundTouch is dropped: it is the grainiest
at every factor and it is the only LGPL dependency in the tree, with the relinking work that
implies. Rubber Band is declined for v1 and kept in the bench: it is the decade-old reference and
its one systematic edge is graininess at 0.1x, which does not justify GPL-2.0-or-later on the
whole binary by itself. Keeping it in the bench costs a cargo feature that is off by default;
re-adding it to the app would be one entry in the engine list plus that licence decision, taken
with the ear verdict in hand.

The licence consequence is therefore the opposite of what the first research note predicted: with
Signalsmith and timestretch both MIT, and no GPL engine linked, the app stays **MIT**. Nothing in
the distribution story has to change, and the GPL question becomes a decision that only returns if
Rubber Band returns.

Two things follow for the specification. The engine is a **user preference**, never a field of the
project file: a `.transcribe` must open and sound the same elsewhere, and the `Session` already
holds the playback state that does belong to the work. And the "what if an engine is abandoned
upstream" question dissolves rather than being answered: the set is a list, so a third engine is
an addition and a dead engine is a removal.

The factor is the user's to type. The slider runs from 0.1x to 2x and a field beside it accepts an
exact value; the `Session` holds hard bounds of 0.05x to 4x and rejects anything outside them
rather than clamping silently. Below 0.25x the app promises nothing about the sound: that band is
where the engines differ most and where the chosen engine's character decides.

> **Amended.** The paragraph above is superseded on the slider's range and on the unit of the
> number; the bounds and the promise below 0.25x stand. See *Amendment: the playback rate is one
> number, its unit is a view* below.

The bench keeps all four engines compiled, Rubber Band behind its feature, because it is where the
ear verdict is still taken. The spec states the engine set and the preference, not a winner.

## Amendment: the playback rate is one number, its unit is a view

[Ticket 20](https://github.com/cbenz/transcribe-app/issues/22) reopened the *Factor* paragraph on
its unit and its controls, not on its bounds.

**One number, stored.** The `Session` holds a single `playback_rate`, a ratio of tempo: `1.0` as
recorded, `0.5` half speed, larger faster. It is written as `session.playback_rate` — the schema of
ticket 05 said `rate`, and that word alone would sit in the same file as `media.sample_rate`,
meaning something else entirely. Nothing else about the speed is stored: the tempo the user hears is
that ratio applied to the tempo [ADR-0008](0008-musical-time-is-derived-from-the-structure.md)
derives, and the direction of the ratio is kept identical to `timestretch`'s `TempoRate`, so the
engine adapter is the identity. A stretch factor in the usual audio sense — output over input,
where 2 means twice as long — never appears in our code, our file or our interface; neither does
`DurationRatio`, its inverse.

**The unit is a view.** Ratio, percentage and beats per minute are three ways to read the same
number, and which one is shown is a *user preference*, for the reason already given above about the
engine: a project must read the same for whoever opens it, and the unit changes nothing about the
work. The percentage is the ratio times 100, so **50 % is half speed**. The other convention, where
a percentage applies to the duration and "50 % slower" means 0.667x, is rejected: it inverts at the
boundary between two units of the same control, and no reader can tell which frame they are in
without being told.

**Nothing is quantised.** The rate is an `f64`; the typed text is kept as typed and converted once;
the other units are derived and shown beside it. Snapping the stored value to the precision of the
displayed unit would betray the entry the moment the unit changes, and the file is not a place for
comfort. Tempo in BPM is a notation available only where a grid exists: no grid, no source tempo,
so the field falls back to the ratio and the percentage, and to the document's `tempo hint` where it
has one.

**The step is additive, in the displayed unit.** One ratio step is 0.05, one percentage step is 5,
one BPM step is 5, with a finer and a coarser variant behind modifiers and all three values stored
in settings. The same key therefore moves by different amounts depending on a preference; that is
accepted, because the field shows the unit it moves in. The commands that step the rate are never
conditional on a field having focus: changing the speed is the gesture this app exists for, and it
must not need a click first. `rate.reset` returns to `1.0`.

**One pair of bounds.** 0.05x to 4x everywhere, and no separate range for a drag control — a value
the field accepts must be a value the control can reach. If v1 keeps a drag control it is
logarithmic over those bounds, so that equal travel is equal ratio, but the shape of the control is
not settled here.

**The tap belongs to the transport.** A single `TempoPicker` carries a value and a tap, with the
algorithm ticket 19 settled; it is proposed once, for the playback rate. The tempo of a part stays a
derived readout, and its editor is the bar count: typing a BPM at a part would move a boundary, and
a boundary moves only when a command says so.

What the control **is** — a slider, a row of presets, plus and minus buttons, a vertical wheel — is
left to a prototype. This ADR fixes the number and its arithmetic, not the affordance.
