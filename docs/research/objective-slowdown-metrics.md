# Objective metrics for slowdown quality

Research note, written 2026-11. Question from
[issue 11](../issues/11-research-objective-slowdown-metrics.md), context from
[rust-time-stretch-engines.md](rust-time-stretch-engines.md) and the
[bench prototype ticket](../issues/06-prototype-desktop-time-stretch-bench.md).

Context assumed: a Rust bench that renders a solo-piano (and a few synthetic) excerpts through
four engines at 0.25×, 0.5× and 0.1×, and has to rank them without pretending to replace the
author's ear. Everything below is judged on two axes: does the number track a heard artefact,
and does it cost less than the engine it is measuring.

## Bottom line

No published scalar predicts slowdown quality well. The best double-ended result in the
literature reaches ρ ≈ 0.86 against subjective scores, and it is a regression over ~25 cheap
per-artefact features, not a single distance
([Roberts & Paliwal 2021](https://arxiv.org/abs/2006.06153)). Two of the classic distances,
signal-to-error ratio and Laroche & Dolson's phasiness measure, correlate at ρ = 0.14 and 0.03
on the same dataset, i.e. they rank nothing.

So the bench should report a **vector of named, per-artefact numbers** plus a per-β ordering,
never a single "quality score":

| Artefact | What to measure | Needs alignment? |
|---|---|---|
| Warble (periodic FM) | F0 deviation, RMS and p95 in cents, on synthetic steady tones; its modulation spectrum in 0.5–16 Hz | no (self-referenced) |
| Warble (envelope) | band-wise envelope modulation depth in 0.5–16 Hz, compared to the reference with its modulation axis scaled by β | no |
| Smearing | onset count per second, ratio of mean onset-peak levels, HPSS percussive-energy ratio | no |
| Smearing (onset shape) | attack rise-time distribution, pre-onset energy | partial (× envelope cross-correlation only) |
| Graininess | spectral-kurtosis musical-noise measure on the residual, if at all; see §5 for why it may hurt | weak |
| Gross failure only | log-spectral distance against a time-interpolated reference | yes |

Everything in that table except the last two lines shares one STFT and one median-filter pass.
Cheap enough.

## 1. What the artefacts are, in measurable terms

Warble is not one thing. The name covers at least three mechanisms that the ear groups:

- **Periodic frequency modulation** of partials, which Laroche and Dolson define as the
  characteristic phase-vocoder artefact: "warbling (a type of periodic frequency modulation
  observed in processed polyphonic signals)"
  ([Improved phase vocoder time-scale modification of audio, 1999](https://seniordesign.cs.tcu.edu/1516Ribbit/resources/ImprovedPhaseVocoder.pdf)).
  It comes from phase advance errors when the stretch factor is not an integer.
- **Amplitude flutter** at the block or grain rate, from overlap-add crossfades landing out of
  phase. The TSM user study reports listeners complaining about exactly this as "fluttering",
  and attributes it to phase jumps between synthesis frames
  ([Artifact Perception in Algorithms for Audio Time Stretching, 2025](https://www.diva-portal.org/smash/get/diva2:1985503/FULLTEXT01.pdf)).
- **Pitch wobble from discrete decisions**: a peak bin flipping between neighbours, so a
  sustained partial's estimated frequency alternates. Discussed as a concrete mechanism in the
  Signalsmith author's forum explanations
  ([KVR thread](https://www.kvraudio.com/forum/viewtopic.php?start=15&t=607012)).

All three produce low-rate modulation of a partial that should be steady. That is what makes a
modulation-domain measurement the natural one: it does not care whether the wobble is FM or AM,
it cares at which rate and how deep.

Smearing is transient energy redistributed in time: a piano attack spread over several
analysis frames, or duplicated, or skipped
([Driedger, Müller & Ewert 2014](https://doi.org/10.1109/lsp.2013.2294023),
[Roebel 2003](https://nagasm.org/ASL/icmc2003/closed/CR1074.PDF)).
It shows up as fewer, weaker, or later onsets per unit of stretched time, and as percussive
energy leaking into the harmonic component or into noise.

Graininess / musical noise is broadband, sparse time-frequency energy: bins dropped or
duplicated so that stationary noise turns into a chirping pattern. Torcoli's spectral-kurtosis
measure was built for exactly this artefact in coding and source separation
([arXiv 2105.13079](https://arxiv.org/abs/2105.13079)).

## 2. What the literature measures, and how well each thing works

The only public dataset with subjective labels for time-scaled audio is Roberts & Paliwal's:
88 source files × 6 TSM methods × 10 factors, plus a test set with 3 further methods at 4
factors, 42 529 ratings
([JASA 2020](https://arxiv.org/html/2006.00848)).

Numbers worth remembering from that work:

- **Signal-to-error ratio (SER)** and **Laroche & Dolson's phasiness `D_M`**, both applied to a
  time-interpolated reference, correlate with subjective MOS at **ρ = 0.1445 and 0.0274**.
- **PEAQ Basic**, original ITU neural network, driven with time-interpolated features: **ρ =
  0.719**.
- **The same features re-trained through their own network**: ρ = 0.865, RMSE 0.487.
- **Their nine TSM-specific features alone** land in the same range as PEAQ Basic.
- **Spectral kurtosis features "reduced neural network performance and as a result were removed"**.
- Feature family that survived: 4 phasiness features (weighted, unwrapped phase-progression
  difference), 2 spectral-similarity features (third-order polynomial fit to the normalized
  magnitude spectrum, intercept removed), 3 transient features (see §4).

The authors also state plainly that applied directly to time-scaled signals, PEAQ "is not
possible ... due to a loss of alignment during TSM". Their six alignment strategies are ranked
in §6.

The second useful result set is Fierro & Välimäki's fuzzy-decomposition study: split the
spectrogram into tonal, transient and noise components with median filters, plot the energy
deviation per component between source and output, then try to regress MOS out of the three
deviations. The pictures identify smearing and tonality loss cleanly; the regression "is still
insufficient to replace the listening test"
([Zenodo 3898935](https://doi.org/10.5281/zenodo.3898935)).
Useful as a diagnostic, honest about its predictive power.

Third, a measurement that contradicts an intuition: PESQ on time-scaled signals underestimates
MOS, reaches only ρ = 0.685, and — with listeners — a 105 % stretch scored *worse* than a 95 %
compression while PESQ treated both the same
([DAFx 2008](https://www.dafx.de/paper-archive/2008/papers/dafx08_07.pdf)).
Preference is asymmetric around β = 1; do not average metrics across β.

## 3. Modulation-domain measures, and how to measure warble concretely

PEAQ's modulation MOVs are the standardised version of this idea. The Recommendation defines
`WinModDiffB` as "windowed averaged difference in modulation (envelopes) between Reference
Signal and Signal Under Test", and `AvgModDiff1B`/`AvgModDiff2B` as averaged modulation
differences, the second emphasising *introduced* modulations where the reference had none
([ITU-R BS.1387-2, Table 4 and §4.2](https://www.itu.int/dms_pubrec/itu-r/rec/bs/R-REC-BS.1387-2-202305-I%21%21PDF-E.pdf)).
That is a warble detector in the standard's own vocabulary. Two catches: the MOVs are computed
per audio frame against an aligned reference (so they need §6), and the numbers are
implementation-dependent — AudioLabs ships two parameter sets for the 2f model precisely
because their in-house PEAQ and Kabal's `PQevalAudio` give different MOVs
([SEBASS-DB page](https://www.audiolabs-erlangen.de/resources/2019-WASPAA-SEBASS)).

For a bench, three direct recipes, in increasing cost:

**(a) Synthetic tone battery — the warble number.** Render a steady sine (or a small set: 110,
440, 1760 Hz), stretch it, then track instantaneous frequency per frame (STFT peak with
parabolic interpolation, or phase-difference per bin) and report:

- static frequency error in cents (this is what Parabola Research publishes: "frequency error in
  cents ... should be close to zero", alongside expected-tone amplitude in dB and noise amplitude
  in dB, [comparison page](https://bungee.parabolaresearch.com/compare-audio-stretch-tempo-pitch-change.html));
- the *AC* part of that error: high-pass the F0 track above ~0.3 Hz, report RMS and p95 in cents,
  and the modulation spectrum of the deviation over 0.3–20 Hz. The peak tells you the wobble rate
  (block rate, grain rate, or peak-flip rate), the area tells you how audible it is.

Note that Parabola's published number is the static error only. A warble of ±15 cents at 3 Hz can
sit next to a static error of 0.0 cents, so publishing the static error alone would miss the
artefact the ticket is about.

**(b) Envelope modulation on real material.** Square-law envelope per ERB or third-octave band,
1–2 s Hann windows, FFT along time, giving a modulation spectrogram in Hz per band. Warble lives
at 0.5–16 Hz (the band where the ear integrates modulation into a slow fluctuation rather than a
roughness), graininess at tens of Hz up to a few hundred. To compare source and output, **scale
the reference's modulation-frequency axis by β**: a source modulation at f Hz reappears at β·f in
a stretch by 1/β. Excess energy in the 0.5–16 Hz band after that rescaling is introduced warble.
This is the cheapest measure in the whole document — one extra FFT per band over an already
computed spectrogram.

**(c) Calibrated fluctuation strength.** The psychoacoustic quantity for slow loudness
fluctuation is fluctuation strength, in vacil, defined as 1 vacil for a 1 kHz tone at 60 dB
amplitude-modulated at 4 Hz with 100 % depth, band-pass over modulation frequency peaking at
4 Hz ([Fastl & Zwicker ch. 10 summary](https://docs.jmrp.io/phonometry/perception/psychoacoustics/psychoacoustic-annoyance/index.md),
[Fastl 1982](https://pubmed.ncbi.nlm.nih.gov/7142033/)). It also responds to FM stimuli, which
is exactly our case. Costs a loudness front-end (≈47 auditory filters) and has no ISO standard,
so treat it as optional: the 4 Hz-weighted band energy from (b) is the cheap surrogate.

For the FM side there is a mature measurement tradition in a different field: wow and flutter in
archival audio is defined as parasitic FM, characterised by a pitch variation curve
`PVC(t) = V(t)/V_nom` obtained by tracking a tonal component, with documented modulation-frequency
limits per tracker (COG tracker ≈ 20 Hz, bias tracker full band)
([Archives of Acoustics](https://acoustics.ippt.pan.pl/index.php/aa/article/download/639/558/)).
The method transfers verbatim to a stretcher: pick a sustained partial in the output, track it,
report the PVC deviation.

One hypothesis to test rather than assume: at 0.1× a 0.12 s block moves at ~1 Hz, which lands in
the fluctuation band, while at 0.5× the same engine's wobble is at a few Hz; engines with short
grains will wobble faster. Recording the modulation *frequency* as well as the depth is what makes
these numbers explainable to a human.

## 4. Transient preservation without alignment

Roberts & Paliwal's three transient features are the ones to copy, because none of them needs the
reference and output to be sample-aligned
([paper §II.B](https://arxiv.org/abs/2006.06153)):

- **Peak Delta** — onsets per second in output minus onsets per second in reference. Onset
  detection by spectral flux with a frequency weighting `W[k] = |k|`, first backward difference of
  the log power, peak picking over ±2 frames.
- **Transient Ratio** — ratio of mean onset-peak level, restricted to peaks more than one standard
  deviation above the mean, between reference and output.
- **HPSS Transient Ratio** — separate harmonic and percussive components by median filtering
  (Driedger et al.), compare RMS of the percussive parts.

All three are normalised per second or as a ratio, so they are comparable across β. Add two
distribution measures computed on the output alone, against the source's distribution:
**attack rise time** (10–90 % of the onset envelope) and **crest factor** per onset, as
distributions rather than paired samples. A smeared transient keeps its energy but loses its
slope, which a per-onset count will not see.

The pre-echo side is worth one cheap number: energy in the 50 ms before a detected onset, in the
output only. Long-window phase vocoders put energy there, and it is audible as a soft "swish"
before the attack.

## 5. Graininess: the weak spot

Two candidates, both with caveats.

**Spectral kurtosis** (Torcoli's `Δkurt^PI`) is the state of the art for musical noise: change in
kurtosis of the power spectrum, computed on A-weighted dB with a lower limiter and a multi-band
selection, correlation |r| = 0.95 on a coding test and 0.71 on a separation test, at two orders of
magnitude less cost than PEASS's APS ([arXiv](https://arxiv.org/abs/2105.13079)).
But when Roberts & Paliwal fed spectral-kurtosis features into their TSM model, the prediction got
*worse* and the features were dropped. That is one negative result on the only public TSM dataset;
enough to keep the measure out of the ranking and in the report as a diagnostic.

**Spectral flatness / noisiness in the residual** (output minus time-warped reference) was not
tried in the literature I found, which means it carries no evidence either way.

Recommendation: report graininess as an unranked diagnostic, and rely on the 16–200 Hz modulation
band plus the author's ear for the actual verdict.

## 6. What is meaningless without alignment

Anything frame-synchronous. Concretely: log-spectral distance, SER, `D_M`, every PEAQ MOV,
ViSQOL's patch comparison. A 10× slowdown compared frame-to-frame against its source measures
frame 1 of the output against frame 1 of a 10 s longer reference — the number is a measure of the
stretch factor, not of quality. Roberts & Paliwal call this out as the reason PEAQ cannot be
applied to time-scaled signals at all.

The alignment that does *not* work: resampling either signal to the other's duration. They say it
explicitly — re-sampling the waveform "is not suitable, due to resulting changes in pitch". That is
varispeed, which would hide every artefact under a pitch shift.

What does work, in their measured order of quality (best first):

1. interpolate the reference magnitude spectrum to the test's length — best of the six;
2. interpolate up to the longer signal;
3. down to the shorter;
4. anchor frame locations to the test signal;
5. interpolate to the reference length;
6. anchor to the reference.

Interpolating *features* (magnitude spectra, MOV inputs) is fine; interpolating the waveform is not.

Two other preconditions, both cheap and both easy to forget:

- **Level.** Match loudness (or at least RMS) before any double-ended measure. PEAQ's noise-loudness
  and distorted-block MOVs, and every LSD variant, respond to a gain difference first.
- **Latency.** Each engine reports or implies a different input/output delay. Estimate the offset by
  cross-correlating broadband envelopes, trim it, then measure. Skipping this attributes a constant
  delay as smearing and shifts every frame-wise number.

If a reference alignment is not worth the code, stay on the left-hand column of the table in
"Bottom line": per-second onset statistics, HPSS ratios, envelope modulation statistics, tone-battery
F0 deviation. Those are self-normalising.

## 7. Existing tools and crates

**ViSQOL v3** (Apache-2.0, [paper](https://arxiv.org/html/2004.09584v1)) compares gammatone
spectrograms patch by patch with NSIM, after global cross-correlation alignment, per-patch search,
and per-patch sample-accurate realignment. Its warp handling creates reference patches only 1 % and
5 % longer or shorter; the global step pads or truncates to equal length
([alignment source](https://docs.rs/crate/visqol-rs/latest/source/src/alignment.rs)). A 2× or 10×
stretch is outside what it can absorb, so ViSQOL on raw TSM output is measuring truncation. Useful
for codec regressions, not for this bench.

**PEAQ (ITU-R BS.1387-2)** is freely downloadable from the ITU
([rec page](https://www.itu.int/rec/R-REC-BS.1387-2-202305-I/en)), Basic = FFT ear model and 11 MOVs,
Advanced = adds a filter bank at ~4× the cost. Free implementations: `peaqb` (C, GPLv2, "has not
been validated with ITU data",
[SourceForge](https://sourceforge.net/projects/peaqb/)), `PQevalAudio` (Kabal's MATLAB, the one
Roberts used), a Python port in [AQUA-Tk](https://github.com/ashvala/AQUA-tk) (GPLv3).

**The 2f model** reduces PEAQ Basic to two MOVs, `AvgModDiff1B` and `ADBB`, and maps them to an
estimated MUSHRA score with one rational function
([Kastner & Herre, WASPAA 2019](https://doi.org/10.1109/waspaa.2019.8937179);
formula on the [AudioLabs page](https://www.audiolabs-erlangen.de/resources/2019-WASPAA-SEBASS)).
Torcoli et al. found it the best aggregated measure in both coding and separation domains
([arXiv 2110.11438](https://arxiv.org/pdf/2110.11438)). `AvgModDiff1B` is a modulation difference,
so 2f carries some warble sensitivity. It still needs an aligned reference.

**Zimtohrli** (Google, C++, [repo](https://github.com/google/zimtohrli)) is the modern alternative:
128-band complex gammatone, loudness transform, DTW alignment with a temporal-distortion penalty,
NSIM on the aligned spectrogram, ~70 s of audio per core-second. The DTW could in principle follow
a 10× stretch, but the temporal penalty exists to *punish* time distortion, so it will charge a
slowdown for being slow. Not a fair judge here; also C++ + cmake.

**Rust crates**, checked on crates.io:

| Crate | Version | Licence | Use |
|---|---|---|---|
| [`rustfft`](https://crates.io/crates/rustfft) / [`realfft`](https://crates.io/crates/realfft) | 6.4.1 / 3.5.1 | MIT OR Apache-2.0 / MIT | the only dependency the feature set needs |
| [`sori-metrics`](https://crates.io/crates/sori-metrics) | 0.2.0 | MIT OR Apache-2.0 | pure-Rust BS.1387 Basic FFT ear model (subset), 2f score, ViSQOL v3 **audio mode**. 48 kHz, "already time aligned with the reference". One author, no users yet — read the source before trusting it |
| [`visqol-rs`](https://crates.io/crates/visqol-rs) | 0.4.1 | Apache-2.0 | ViSQOL v3 **speech** mode; wrong domain |
| [`pesq`](https://crates.io/crates/pesq) | 0.2.0 | MIT OR Apache-2.0 | P.862; telephony speech; skip |
| [`zimtohrli-sys`](https://crates.io/crates/zimtohrli-sys) | 0.2.0 | — | FFI to Zimtohrli; cmake + ninja build; skip |
| [`aubio-rs`](https://crates.io/crates/aubio-rs) | 0.2.0 | wrapper over **GPLv3** libaubio | onset detection. GPL contaminates the bench if it ever ships; the spectral-flux detector it wraps is 30 lines of `rustfft` (see the [aubio onset source](https://github.com/aubio/aubio/blob/master/src/onset/onset.c) for the parameter set: flux, 0.3 threshold, 50 ms minimum inter-onset, −70 dB silence) |

## 8. Cost model

One STFT at 48 kHz, N = 2048, hop 512 (~43 ms window, 10.7 ms hop) gives ~94 frames per second of
audio and is enough for every measure above: onset flux, envelope modulation up to ~47 Hz,
per-band energy, and F0 tracking on tones. A 30 s excerpt at four engines and three factors is 12
renders; the analysis is milliseconds per render.

The only heavy item is the harmonic/percussive median filter, which is a 2-D median over a
17 × 17 spectrogram neighbourhood in the reference implementation. Run it on a magnitude
spectrogram at hop 512 and it is fine; run it at hop 128 and it dominates the bench. Torcoli's
kurtosis measure and PEAQ's ear model are each a few times the cost of the STFT; ViSQOL's patch
search is the expensive one. All of it is offline, none of it belongs in the audio callback.

A practical rule: for each excerpt and factor, the bench should print the metric vector next to the
realtime factor, and compute two reference points the same way — the source through an identity
stretch (β = 1, so the metric floors are visible) and a deliberately bad engine (SoundTouch), so a
metric that fails to separate the two drops out of the ranking.

## 9. Verdict

**Implement, in this order.**

1. **Tone battery: F0 deviation in cents.** Static error, RMS and p95 of the AC part after a 0.3 Hz
   high-pass, and the modulation spectrum of the deviation over 0.3–20 Hz. Three sines, four
   engines, three factors: 36 renders of 1 s audio. This is the only measure that names warble
   directly.
2. **Envelope modulation depth, 0.5–16 Hz per band**, source vs output with the reference's
   modulation axis scaled by β. Catches flutter and slow wobble on real piano notes, costs one
   extra FFT. Report the 16–200 Hz band separately for graininess.
3. **Onset statistics**: Peak Delta (onsets/s), Transient Ratio, HPSS percussive RMS ratio.
   Alignment-free, β-comparable, already validated as useful features in the only TSM dataset.
4. **Attack rise time and crest factor distributions**, plus pre-onset energy in the output.
   Distribution comparison only; no pairing.
5. **A loudness-matched, latency-trimmed log-spectral distance against the spectrogram-interpolated
   reference**, as a regression guard for gross failures (dropouts, DC, level, channel swap). Do not
   rank on it: ρ ≈ 0.14.
6. **Optional, if the dependency is acceptable**: 2f via `sori-metrics` on aligned features, for one
   number to quote next to the artefacts. Expect it to rank engines roughly, not finely.

**Skip.**

- **ViSQOL** on raw TSM output: its warp tolerance is ±5 %, everything else gets truncated or
  padded. Revisit only if the bench ever warps the reference itself.
- **PESQ / P.862 and STOI**: telephony speech measures, empirically poor on time-scale distortion.
- **Zimtohrli**: DTW plus a temporal-distortion penalty argues against slow playback by
  construction.
- **SER, `D_M`, plain spectral flux as a quality number**: they detect that something changed, not
  that it sounds worse.
- **Spectral kurtosis as a ranking feature**: the only TSM evidence says it hurt the prediction.
  Keep it as a printed diagnostic if the code is already there.
- **Fluctuation strength as a calibrated vacil value** unless a physical unit is genuinely wanted;
  the weighted band energy is enough and needs no loudness front-end.

Two disciplines matter more than the choice of metrics:

- **Never average across β.** Preference is asymmetric around 1.0 and the artefacts exchange
  dominance; report per factor, and compare engines only within a factor.
- **Report per material class.** Warble needs sustained harmonic content to be audible, smearing
  needs attacks. A single score over a mixed excerpt averages the two away. The bench's three
  excerpts — sustained note, attack-dense passage, bass — map onto the measures one to one.

## Sources

- Roberts & Paliwal, *A Time-Scale Modification Dataset with Subjective Quality Labels*, JASA 148(1), 2020: <https://arxiv.org/html/2006.00848> · <https://doi.org/10.1121/10.0001567>
- Roberts & Paliwal, *An Objective Measure of Quality for Time-Scale Modification of Audio*, JASA 149(3), 2021: <https://arxiv.org/abs/2006.06153> · <https://doi.org/10.1121/10.0003753>
- Roberts, Nicolson & Paliwal, *Deep Learning-Based Single-Ended Quality Prediction for TSM Audio*, JAES 69(9), 2021: <https://arxiv.org/pdf/2009.02940>
- Roberts' TSM MATLAB reference implementation and OMOQ code: <https://github.com/zygurt/TSM>
- Fierro & Välimäki, *Towards objective evaluation of audio time-scale modification methods*, 2020: <https://doi.org/10.5281/zenodo.3898935>
- Laroche & Dolson, *Improved phase vocoder time-scale modification of audio*, IEEE TSAP 7(3), 1999: <https://seniordesign.cs.tcu.edu/1516Ribbit/resources/ImprovedPhaseVocoder.pdf>
- *Quality estimation of time-scale modified signals* (PESQ vs subjective on TSM), DAFx 2008: <https://www.dafx.de/paper-archive/2008/papers/dafx08_07.pdf>
- Driedger, Müller & Ewert, *Improving TSM of Music Signals Using Harmonic-Percussive Separation*: <https://doi.org/10.1109/lsp.2013.2294023>
- Roebel, *Transient detection and preservation in the phase vocoder*, ICMC 2003: <https://nagasm.org/ASL/icmc2003/closed/CR1074.PDF>
- *Artifact Perception in Algorithms for Audio Time Stretching* (listening study, fluttering/phasiness): <https://www.diva-portal.org/smash/get/diva2:1985503/FULLTEXT01.pdf>
- ITU-R BS.1387-2, *Method for objective measurements of perceived audio quality* (MOV table, modulation difference): <https://www.itu.int/rec/R-REC-BS.1387-2-202305-I/en> · <https://www.itu.int/dms_pubrec/itu-r/rec/bs/R-REC-BS.1387-2-202305-I%21%21PDF-E.pdf>
- Kastner & Herre, 2f model, WASPAA 2019: <https://doi.org/10.1109/waspaa.2019.8937179> · parameter sets and MOV caveat: <https://www.audiolabs-erlangen.de/resources/2019-WASPAA-SEBASS>
- Torcoli, Kastner & Herre, *Objective Measures of Perceptual Audio Quality Reviewed*: <https://arxiv.org/pdf/2110.11438>
- Torcoli, *An Improved Measure of Musical Noise Based on Spectral Kurtosis*, WASPAA 2019: <https://arxiv.org/abs/2105.13079>
- `peaqb`, free PEAQ Basic implementation (GPLv2, unvalidated): <https://sourceforge.net/projects/peaqb/> · <https://github.com/akinori-ito/peaqb-fast>
- AQUA-Tk, Python PEAQb port plus other metrics (GPLv3): <https://github.com/ashvala/AQUA-tk>
- ViSQOL v3: <https://arxiv.org/html/2004.09584v1> · warp/patch alignment: <https://link.springer.com/article/10.1186/s13636-015-0054-9> · alignment code: <https://docs.rs/crate/visqol-rs/latest/source/src/alignment.rs>
- Zimtohrli (gammatone + DTW + NSIM, ~70 s audio per core-second): <https://github.com/google/zimtohrli>
- Parabola Research cross-implementation measurement (cents error, tone/noise level, aubioonset transient analysis): <https://bungee.parabolaresearch.com/compare-audio-stretch-tempo-pitch-change.html>
- Fluctuation strength (1 vacil definition, 4 Hz band-pass, FM stimuli): <https://docs.jmrp.io/phonometry/perception/psychoacoustics/psychoacoustic-annoyance/index.md> · <https://pubmed.ncbi.nlm.nih.gov/7142033/> · <https://mediatum.ub.tum.de/doc/1138486/729841.pdf>
- Wow/flutter as parasitic FM, pitch variation curve, tracker modulation-frequency limits: <https://acoustics.ippt.pan.pl/index.php/aa/article/download/639/558/>
- crates.io: <https://crates.io/crates/rustfft> · <https://crates.io/crates/realfft> · <https://crates.io/crates/sori-metrics> · <https://docs.rs/sori-metrics/latest/sori_metrics/> · <https://crates.io/crates/visqol-rs> · <https://crates.io/crates/pesq> · <https://crates.io/crates/zimtohrli-sys> · <https://crates.io/crates/aubio-rs>
- aubio onset detector defaults (GPLv3 library): <https://github.com/aubio/aubio/blob/master/src/onset/onset.c> · <https://aubio.org/>

## What is still unverified

- No public work measures warble *as a modulation spectrum of the F0 track* for stretchers. The
  recipe in §3(a) is assembled from the wow/flutter literature and from Parabola's static cents
  error; it has not been validated against listening tests for TSM specifically.
- Whether the 0.5–16 Hz band is the right window at 0.1× is a hypothesis. A first pass with real
  renders may show graininess-dominated output whose modulation sits higher than the band suggests.
- Every correlation number quoted comes from Roberts & Paliwal's corpus: 44.1 kHz excerpts of a
  few seconds, factors 0.5–2 in most of it, plus 0.25–0.4 in the extreme set. Nothing in the
  literature covers 0.1×, which is the bench's hardest case, on a full piano recording.
- `sori-metrics` claims ViSQOL-audio and PEAQ-Basic compatibility checked against
  `seabass-2f`/`visqol-python` on outputs only. Not verified here, and it is a young crate
  (0.2.0, published 2026-11).
