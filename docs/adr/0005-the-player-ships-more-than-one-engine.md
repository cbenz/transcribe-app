# The player ships more than one time-stretch engine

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

The bench keeps all four engines compiled, Rubber Band behind its feature, because it is where the
ear verdict is still taken. The spec states the engine set and the preference, not a winner.
