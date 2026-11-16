# Transcribe App

A free software desktop app for transcribing music by ear. It plays a recording slowly and
in tune, shows the waveform and the structure of the piece, and lets the user annotate what
they hear.

## Language

**Layer**:
A named, ordered set of marks sharing one purpose, such as phrases to work on or passages
hard to transcribe. Layers are shown and hidden independently.
_Avoid_: track, group, category

**Mark**:
A single instant on the recording, belonging to one layer, placed by clicking.
_Avoid_: marker, cue, point, bookmark

**Span**:
The interval opened by a mark. Its end is either the next mark of the same layer or an
explicit timecode, and spans may overlap.
_Avoid_: range, region, segment

**Part**:
A named portion of the piece, "Intro", "A", "B", the vocabulary a chord chart uses. A part
carries a colour, a type and tags; renaming it renames every occurrence at once.
_Avoid_: section, structure, block

**Variation**:
A part that departs from another one while sharing most of it, written `A'`. It keeps a link
to the part it varies.
_Avoid_: variant, version, copy

**Occurrence**:
One actual pass of a part on the recording, anchored at a timecode. It ends where the next
occurrence begins.
_Avoid_: instance, copy, ghost copy

**Structure**:
The complete tiling of the recording by occurrences, from the start to the end of the file.
It is a business object in its own right, not a layer of marks.
_Avoid_: form, arrangement, segmentation

**Form**:
The summary of the structure as a sequence of part names, derived for display and never
stored.
_Avoid_: structure, chart

**Ignored**:
The type of a part that does not count for analysis or practice, such as applause, a
count-in, a speech or the presenter's voice.
_Avoid_: silent, skipped, filler

**Tag**:
A key-value annotation attached to a part or a mark.
_Avoid_: label, metadata
