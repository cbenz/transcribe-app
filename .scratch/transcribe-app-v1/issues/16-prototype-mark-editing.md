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

2026-11-21 — the presentation half was prototyped in ticket 09 (`crates/waveform-prototype`): a
mark draws its label beside the bead, the markers panel lists one mark per line with its label,
each layer has a `shown`/`hidden` switch and an `only` that hides the others, and `part colours`
mutes the parts so the marks stand out. Reading only — nothing there edits a mark.

The author's intent for this ticket, stated when ticket 09 was resolved: **the Panel is the
editor**. Marks are entered, deleted, renamed and navigated from the panel, and so is the
structure — a part is renamed from the panel, or from the canvas with the right button. The
canvas keeps its gestures (place, drag, delete) and the panel gives the same operations a list
view. The panel of ticket 09 already reads both; nothing in it edits yet.

Left for this ticket, in addition to the gestures above: entering a mark's label, and whether a
mark carries tags. A label is a name on the mark; a tag is a key-value annotation, which the map
keeps in its phrase-tag fog. Settle whether the label is required when a mark is placed, whether
it is edited in place on the canvas or in the markers panel, and whether the layer's `only` mode
is also an editing mode (one layer active, the others not hit-testable).
