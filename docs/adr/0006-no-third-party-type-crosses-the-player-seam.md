# No third-party type crosses the player seam

With several engines selectable, the transport has to be one thing regardless of which engine
runs: position, seek, loop, playback rate, transposition, and the latency compensation each engine
needs before "the playhead is here" means anything. `timestretch` hands exactly that over —
`StreamSession` owns source demand, EOF, seek, loop, position and a split latency report, and it
is allocation-free in steady state. Adopting it as the seam would have written less code today.

It is declined as the seam. The `Document` and the `Session` are the app's domain, and a 0.x crate
API that has already renamed and removed its surface once (0.16 collapsed the old engine graphs
into `StreamSession`) must not be able to reshape them. The other engine would also have had to
pretend to be `timestretch`'s session, which is the seam leaking in the other direction.

The app therefore defines a **thin `Player` seam**: position, seek, loop, rate, pitch, and the
engine's measured latency offset. Each engine is an adapter behind it, and no crate type reaches
the `Document`, the `Session` or the project file.

The cost is real and paid per adapter: the ring buffer, the preroll and the latency compensation
are the app's. The bench established that latency is content-dependent rather than constant, so
those offsets are measured at adapter time, not assumed from the engine's reported figures.
