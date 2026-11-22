# Mark editing gestures

Type: prototype
Status: claimed
Blocked by: —

## Question

How do you place, move and delete a mark when the waveform already assigns the left button to
seeking, dragging to a selection, a double click to selecting a part, and the loop and selection
edges to boundary dragging?

To settle by hand in `crates/waveform-prototype` (same crate, no second app):

- What a click hits first: a mark, a loop or selection edge, the waveform.
- How layers coexist with editing: an active layer, a modifier, or the mark under the pointer.
- What deletes a mark: a key on the selected mark, `alt`-click, a context menu.
- Whether a mark snaps to the structure, to the playhead, or to nothing.
- When an undo step is taken on a drag: at press or at release.

## Progress

2026-11-19 — first pass built into the waveform prototype: an active layer picked by clicking
its name in the top bar, a selected mark shown by a ring, `m` places at the playhead,
`alt`-click places under the pointer, dragging a mark moves it, `delete` removes the selected
mark, and marks are the first document state the prototype can undo (`ctrl+z`, `ctrl+shift+z`).
The undo step of a drag opens on the first real move, so selecting a mark does not fill the
history with no-ops. One screenshot (`12-mark-editing`) shows the selected mark, the ring, and the
layer readout.

Left for the author:

- Is `alt`+click the right placement gesture, or should plain click place a mark when a layer is
  armed for it?
- Should a moved or placed mark snap to the structure boundaries, to the playhead, or to nothing?
- Does a mark need its own selection separate from the range selection, or is the ring enough?
- Is "click a layer name to make it active" enough, or does the active layer need a keyboard
  cycle?
