# A span is an attribute of its opening mark

A mark is the source of truth. A span is not an entity of its own: it is an optional field on
the mark that opens it, whose end is either the next mark of the same layer or an explicit
timecode. Spans may therefore overlap.

Storing spans as first-class objects with their own start and end was the obvious
alternative, and a derived-only span (always the next mark in the layer) was the simplest
one. The first duplicates the position of a boundary in two places, so moving a boundary
breaks one of them; the second cannot express the ends that do not coincide with a marker,
and the author needs those for the "this passage ends here" case.
