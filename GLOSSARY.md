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
A named portion of the piece, "Intro", "A", "B", the vocabulary a chord grid uses. A part
carries a colour, a type and tags; renaming it renames every occurrence at once.
_Avoid_: section, structure, block

**Variation**:
A part that departs from another one while sharing most of it, written `A'`. It keeps a link
to the part it varies.
_Avoid_: variant, version, copy

**Group**:
A reusable sequence of parts: the pattern a group occurrence replays. It carries no timecode.
_Avoid_: section, block, motif, theme

**Group occurrence**:
One pass of the recording, anchored at a timecode: a group's parts in order, or, when it stands
alone, parts of its own. It is what bears a name.
_Avoid_: group instance, occurrence, ghost copy, section

**Part occurrence**:
One pass of a part on the recording, anchored at a timecode. It ends where the next part
occurrence begins.
_Avoid_: occurrence, instance, copy

**Structure**:
The complete tiling of the recording by group occurrences, from the start to the end of the
file. It is a business object in its own right, not a layer of marks, and it has no name.
_Avoid_: form, arrangement, segmentation, file structure

**Form**:
The sequence of part names a passage reads as — A A B A, A A B, a twelve-bar — derived for
display and for export, never stored.
_Avoid_: structure, chart

**Ignored**:
The type of a part that does not count for analysis or practice, such as applause, a
count-in, a speech or the presenter's voice.
_Avoid_: silent, skipped, filler

**Waveform canvas**:
The area where the piece is drawn, as stacked lines when the whole piece does not fit on one.
It is one surface, not a stack of tracks. Its horizontal scale is pixels per second, and one
line holds at most the span that scale allows.
_Avoid_: track area, editor, timeline

**Tag**:
A key-value annotation attached to a part or a mark.
_Avoid_: label, metadata

**Panel**:
The dock beside the waveform canvas that shows one view of the work at a time — the written form
of the parts, or the lists of marks. It can be shown on the right, at the bottom, or hidden, and
it is where those views are edited. It is not a mode: the canvas stays in sight.
_Avoid_: atelier, sidebar, pane, drawer

### Editing and history

**Document**:
The work itself — layers, marks and their spans, structure, occurrences, parts — as the single whole that undo and redo move.
_Avoid_: project, model, state

**Session**:
Where the user is in the document and in playback — playhead, playback rate, transposition, loop, selection, zoom, layer visibility. Saved with the project, never undone.
_Avoid_: state, view

**Project file**:
The saved artefact: the document, the session and a reference to the audio, written to disk.
_Avoid_: project, work file, save file

**Command**:
A named action the user triggers from a key, a button or the palette. It has an identity, a label, its shortcuts and its availability, and holds no state.
_Avoid_: action, operation, handler

**Edit**:
The record of one change to the document, as the history keeps it; undoing it restores the document to the state before it.
_Avoid_: command, transaction, changeset

### Playback

**Engine**:
The time-stretch implementation the player runs, chosen in the preferences, one at a time. It changes how the recording sounds when slowed or transposed, never what the project contains.
_Avoid_: algorithm, stretcher, backend, DSP
