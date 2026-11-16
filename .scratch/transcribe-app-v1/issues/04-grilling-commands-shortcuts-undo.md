# Commands, shortcuts and undo/redo

Type: grilling
Status: open
Blocked by: —

## Question

What is the command model of v1?

The author wants the transcrinote pattern back: every user action is a command, each command
is reachable from a key binding, a button and a command palette, and each is undoable.
Decide:

- The shape of a command (name, key bindings, applicability, execute/undo) and whether undo
  is per-command snapshots or true inverse operations.
- Undo granularity for continuous gestures: dragging a marker, painting a loop boundary,
  adjusting playback rate.
- Whether moving the playhead or changing the playback rate is undoable at all.
- How shortcuts are stored and remapped (in the project file? in user settings?).
- What the command palette must cover, and how commands are discovered.
