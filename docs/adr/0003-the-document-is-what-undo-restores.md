# The document is what undo restores

The app holds two kinds of state and keeps them apart: the `Document`, which is the work
(layers, marks and spans, structure, occurrences, parts), and the `Session`, which is where the
user stands (playhead, playback rate, transposition, loop, selection, zoom, layer visibility).
Undo and redo move the document only. The session is saved in the project file because losing
it on reopen would be a nuisance, but it never enters the history.

Making every state change undoable was the tempting shortcut, and it is what the previous app
did in spirit by treating playback commands like any other. It fails on three counts: `Ctrl+Z`
would then rewind the playhead or the speed instead of the work, the history would fill with
noise that has nothing to do with transcribing, and the entries would no longer be snapshots of
a value that the project file also has to hold — the session would have to be versioned twice,
once in the file and once inside each `Edit`.

The cost is that the history cannot be used to travel back to "where I was listening", which
the author accepted: the playhead is cheap to move, the work is not cheap to redo.
