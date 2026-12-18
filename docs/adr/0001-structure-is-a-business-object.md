# The structure is a business object, not a layer of marks

> **Amended by [ADR-0012](0012-the-structure-is-a-tree-over-occurrences.md).** The structure is a
> tree of groups over occurrences, with timecodes only on leaf part occurrences, and it no longer
> tiles the whole file: gaps are allowed. The separation between structure and marks stands.

*Amended by [ADR-0004](0004-the-file-stores-the-factored-structure.md): the structure groups
occurrences by group occurrences, each holding its part occurrences, rather than by bare part
occurrences.*

The recording is covered by occurrences of parts, and the app also has general-purpose marker
layers for anything the user wants to flag. We keep the two apart: `Structure` owns its
occurrences, a `Layer` owns its marks, and the structure track is a view over the structure
object. The editing component is shared, so the gestures are identical in both, but the
models are not.

Making the structure a flagged marker layer was the tempting shortcut: it would have reused
the marker panel as is. It fails on two constraints that a layer cannot carry without special
cases: each part has an identity reused by every occurrence, and a part has a type (`Ignored`)
that changes how playback and analysis treat it. Parts no longer tile the whole file with no
gap ([ADR-0012](0012-the-structure-is-a-tree-over-occurrences.md)); that constraint from the
original decision is gone. A layer allows overlapping spans, requires no tiling, and resolves
"until the next mark" locally, so the two remaining constraints would have become exceptions
inside the layer code.
