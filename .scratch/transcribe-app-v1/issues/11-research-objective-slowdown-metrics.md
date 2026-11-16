# Objective metrics for slowdown quality

Type: research
Status: resolved
Blocked by: —

## Question

Which objective measurements actually predict the artefacts the ear hears when audio is
slowed down — warble, smeared transients, graininess — and which of them are cheap enough to
run inside the bench?

Cover: what the literature and existing tools use (spectral flux, transient preservation,
log-spectral distance, PEAQ/ViSQOL/ODG, modulation-domain measures), what "waRble" is measured
as, what freely usable implementations and Rust crates exist, and which numbers are
meaningless without a reference alignment. Conclude with a short list of measures worth
implementing in the bench, and what to skip.

## Answer

See [research/objective-slowdown-metrics.md](../research/objective-slowdown-metrics.md).

No published scalar predicts perceived quality: SER and Laroche & Dolson's phasiness correlate
at ρ = 0.14 and 0.03 on the only public TSM dataset. The bench therefore reports a *named
vector* per artefact, never a single score.

- Warble: measure periodic frequency modulation. A sine bank, per-frame F0 tracking, static
  error in cents *plus* the AC part (RMS/p95 in cents, modulation spectrum 0.3–20 Hz). Static
  cents alone, which is what Parabola publishes, misses a ±15 cents warble at 3 Hz.
- Transients, without alignment: the three Roberts & Paliwal features (Peak Delta, Transient
  Ratio, HPSS Transient Ratio), normalised per second so factors compare.
- Graininess: spectral kurtosis (Torcoli) degraded the model on the dataset — print it as a
  diagnostic, never rank on it.
- Anything aligned (LSD, SER, PEAQ, ViSQOL) is meaningless without level matching, latency
  trim and interpolation of the *magnitude* spectra of the reference. ViSQOL tolerates ±1/5 %
  of warp (unusable at 2x), Zimtohrli penalises time distortion by construction, PESQ is out
  of domain.
- Crates: `rustfft`/`realfft` cover the whole feature set; `sori-metrics` (MIT/Apache) if a
  citable number is wanted. Avoid `aubio-rs` (GPLv3) — the spectral-flux detector it wraps is
  30 lines.
