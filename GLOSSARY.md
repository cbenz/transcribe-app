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
A single instant on the recording, belonging to one layer, placed at the playhead.
_Avoid_: marker, cue, point, bookmark

**Mark handle**:
The small disc drawn on the waveform at a mark's timecode: what the pointer aims at, what a drag
moves, and what a click selects. Its label sits beside it — the handle is where the mark is, the
label is what it is called. One break the handle has to survive: a mark on a part boundary is drawn
as half a disc on each side of the break, so it stays visible whichever part you look at.
_Avoid_: bead, dot, pin, bubble

**Span**:
The interval opened by a mark. Its end is either the next mark of the same layer or an
explicit timecode, and spans may overlap.
_Avoid_: range, region, segment

**Part**:
A named portion of the piece, "Intro", "A", "B", the vocabulary a chord grid uses. A part
carries a colour, a type, tags and its **bar**s, each bar carrying its own **meter**; renaming it
renames every occurrence at once.
_Avoid_: section, structure, block

**Part variant**:
A part that departs from another one while sharing most of it. It keeps a link to the part it
varies and carries patches on ranges of that part's **bar**s. Not a *variation*: that word names a
classical form, theme and variations, not an offshoot of a pattern.
_Avoid_: variation, variant, version, copy

**Group**:
A reusable sequence of **part**s, **group**s or **repeat**s. It carries no timecode and belongs to
the **Structure**.
_Avoid_: section, block, motif, theme

**Repeat**:
A child of a **group** in the **Structure** that stands for several occurrences of its child in the
**Structure realisation**. The realisation stores no count.
_Avoid_: loop, iteration

**Group occurrence**:
One pass of the recording: a group's children in order, or, when it stands alone, children of its
own. It carries no timecode of its own; its span is bounded by its leaves. It is what bears a
name.
_Avoid_: group instance, occurrence, ghost copy, section

**Part occurrence**:
One pass of a **part** on the recording. It carries its start, an optional end that leaves a gap,
optional timecodes on later **bar**s and an optional **pickup**, and ends at its explicit end or
where the next **part occurrence** begins.
_Avoid_: occurrence, instance, copy

**Part start**:
The instant where a **part occurrence** begins.
_Avoid_: boundary, marker, cut

**Part end**:
The instant where a **part occurrence** stops when it is set before the next part occurrence; when
absent, the part ends where the next begins or at the end of the file.
_Avoid_: boundary, end marker

**Structure**:
The abstract structure of the piece: a set of **group**s, without timecodes, holding the patterns a
passage replays. It is optional; when no group has been defined it is inferred for display and
never written, and creating or adopting one makes it stored and authoritative. It is a business
object in its own right, not a layer of **marks**, and it has no name.
_Avoid_: form, arrangement, segmentation, file structure

**Structure realisation**:
The concrete reading of the **Structure** on a recording: the **group occurrence**s and their leaf
**part occurrence**s, which carry the timecodes. Gaps are allowed, and the realisation need not
cover the whole file.
_Avoid_: arrangement, form, execution, timeline

### Musical time

**Bar**:
One measure of a part, carrying its own **meter**. Each **part occurrence** may anchor the timecode
of a bar. A part with no bar has no **grid**.
_Avoid_: measure (in prose it is fine; as a name, use bar)

**Bar anchor**:
A **bar** of a **part occurrence** whose timecode is set explicitly. The start of the occurrence
anchors its first bar; an anchor on a later bar marks where the tempo or meter changes.
_Avoid_: tick, sync point

**Beat**:
The pulse inside a **bar**; how many a bar holds is its **meter**.
_Avoid_: pulse, count, tick

**Meter**:
How many **beat**s a **bar** holds, such as 4/4 or 3/4. Each bar of a part carries its own.
_Avoid_: time signature, tempo

**Tempo**:
The speed a passage is played at, as a number of beats per minute. It is never entered or stored:
it is what the **bar**s and the measured duration between two anchors say, so it belongs to the
performance rather than to the pattern. A part with an internal anchor has several tempos.
_Avoid_: speed, BPM as a field

**Grid**:
The comb of bars and beats drawn over a **part occurrence** from its **bar**s and their **meter**s.
A part with no bar has no grid, and its notes are placed by timecode alone.
_Avoid_: ruler, mesh, timeline

**Pickup**:
The lead-in of a part: the instant, earlier than the part's start, where the notes that announce it
begin. It moves no **part start** and joins no **grid** — a pickup is the tail of the previous bar,
and playback can start with it or without it.
_Avoid_: anacrusis, up-beat, lead-in, pre-roll

**Ignored**:
The type of a part that does not count for analysis or practice, such as applause, a
count-in, a speech or the presenter's voice.
_Avoid_: silent, skipped, filler

**Waveform canvas**:
The area where the piece is drawn, as stacked lines when the whole piece does not fit on one.
It is one surface, not a stack of tracks. Its horizontal scale is pixels per second, and one
line holds at most the span that scale allows.
_Avoid_: track area, editor, timeline

**Waveform envelope**:
The extremes the signal reaches in each drawn column, drawn as the filled silhouette that is
always there. It is the peak envelope, and it is what turns an attack into a vertical front.
_Avoid_: contour, outline, peak line

**Waveform body**:
The signal's sustained power in each drawn column, drawn inside the envelope in a second colour.
It is the RMS, it shows how loud a note stays while it lasts, and it can be switched off while
the envelope cannot.
_Avoid_: RMS band, loudness curve, inner waveform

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

**Shortcut**:
The keystroke that runs a `Command`. Its defaults are compiled in; a user's changes are overrides kept in a settings file, never in the project file.
_Avoid_: binding, keybinding, hotkey, keymap, raccourci

**Edit**:
The record of one change to the document, as the history keeps it; undoing it restores the document to the state before it.
_Avoid_: command, transaction, changeset

### Playback

**Engine**:
The time-stretch implementation the player runs, chosen in the preferences, one at a time. It changes how the recording sounds when slowed or transposed, never what the project contains.
_Avoid_: algorithm, stretcher, backend, DSP

**Playback rate**:
How fast the recording plays back, as a ratio of its recorded tempo: `1.0` is as recorded, `0.5` is half speed, and a larger number is faster. It is the stored truth of speed, and the tempo in the user's ears is that ratio applied to the tempo the structure derives. Whether it is shown as a ratio, a percentage or beats per minute is reading comfort, never stored.
_Avoid_: speed, factor, stretch ratio, duration ratio, tempo

**Transport**:
The set of controls that move playback — play, seek, the playback rate, the loop — and the bar that holds them. It commands the player and holds no document state.
_Avoid_: player bar, control bar, timeline, toolbar
