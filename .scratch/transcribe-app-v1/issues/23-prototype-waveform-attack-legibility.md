# Draw the waveform so attacks and beats are legible

Type: prototype
Status: open
Blocked by: —

## Question

What does the waveform look like, now that a beat grid will be drawn over it?

[Ticket 08](08-prototype-multi-line-waveform.md) settled the stack, the zoom, the selection and the
playhead, and chose a "Blocks" look with Sorbet part colours. It said nothing about how the signal
itself is drawn, because nothing depended on reading attacks off it. Tempo changes that: once bars
and beats are vertical lines over the waveform, the eye judges the grid by whether each line lands
on a rise of the signal. A peak silhouette that smears a piano attack into a plateau defeats that
judgement, and so does a single-colour fill that hides where the energy sits.

The reference: the waveform on <https://robmorgan.github.io/timestretch-rs/>, which draws two
colours over the same columns — an outer envelope in orange and an inner body in blue, the two
separated rather than stacked, so a dense passage and a sparse one read differently at a glance.

To settle by hand in `crates/waveform-prototype` (no second app):

- What the two colours mean, if there are two: peak envelope against RMS, band energy against
  broadband, one band against another. What the inner body must show for an attack to be legible
  when a beat line crosses it.
- Whether one bucket per pixel column (today's `waveform_peaks`) is enough, or whether attacks need
  a sharper estimator than per-column min/max: rectified derivative, onset strength, or an envelope
  follower with a short attack and long release.
- How the beat and bar lines sit on top: drawn over the signal, under it, or as a change of the
  background band, and at which zoom they appear (bars only, then beats as well).
- Whether the Blocks look from ticket 08 survives unbroken, or the signal drawing replaces it.

A screenshot per candidate, plus the one the prototype keeps, as ticket 08 and the workspace
prototype do. Nothing is promoted to `crates/`: the prototype crate is throwaway.
