# The structure is a business object, not a layer of marks

*Amended by [ADR-0004](0004-the-file-stores-the-factored-structure.md): the structure tiles the
recording by group occurrences, each holding its part occurrences, rather than by bare part
occurrences.*

The recording is tiled by occurrences of parts, and the app also has general-purpose marker
layers for anything the user wants to flag. We keep the two apart: `Structure` owns its
occurrences, a `Layer` owns its marks, and the structure track is a view over the structure
object. The editing component is shared, so the gestures are identical in both, but the
models are not.

Making the structure a flagged marker layer was the tempting shortcut: it would have reused
the marker panel as is. It fails on three constraints that a layer cannot carry without
special cases: parts tile the whole file with no gap, each part has an identity reused by
every occurrence, and a part has a type (`Ignored`) that changes how playback and analysis
treat it. A layer allows overlapping spans, requires no tiling, and resolves "until the next
mark" locally, so all three would have become exceptions inside the layer code.
