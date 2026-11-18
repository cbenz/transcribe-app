# Commands, shortcuts and undo/redo

Type: grilling
Status: resolved
Blocked by: —

## Question

What is the command model of v1?

The author wants the transcrinote pattern back: every user action is a command, each command
is reachable from a key binding, a button and a command palette, and each is undoable.
Decide:

- The shape of a command (name, key bindings, applicability, execute/undo) and whether undo
  is per-command snapshots or true inverse operations.
- Undo granularity for continuous gestures: dragging a Mark, painting a loop boundary,
  adjusting playback rate.
- Whether moving the playhead or changing the playback rate is undoable at all.
- How shortcuts are stored and remapped (in the project file? in user settings?).
- What the command palette must cover, and how commands are discovered.

## Answer

The command model is one table, one dispatcher, and a history of document snapshots. Playback
navigation is made of commands too; being undoable is a property of the effect, not of the
command.

### Shape

```rust
pub struct Command {
    pub id: CommandId,
    pub label_key: &'static str,          // i18n key; never a literal, never the id
    pub category: Category,               // Transport, Marks, Structure, File, View, App
    pub default_bindings: &'static [Binding],
    pub is_enabled: fn(&Document, &Session) -> bool,
}

pub fn execute(id: CommandId, doc: &mut Document, session: &mut Session) -> Option<Edit>;
```

`CommandId` is a Rust enum; its serialised form is a dotted lowerCamel string
(`transport.toggleLoop`, `mark.addAtPlayhead`). A published id is never renamed: a command
whose meaning changes gets a new id, and reading a settings file turns an unknown id into a
diagnostic rather than an error.

`execute` returns `Option<Edit>`: `None` for commands that leave the document alone (transport,
selection, zoom), `Some` for those that change it.

Every command affordance in the UI is created by one helper, `command_button(ui, id)`, which
renders the button, its tooltip (label and effective binding) and its context menu. Hand-rolled
`ui.button("Play")` calling a command directly is out of bounds: the helper is what makes the
tooltip, the menu and, later, the command inspector free.

### Document and Session

The **document** is the work: layers, marks and their spans, structure, occurrences, parts.
Undo and redo move the document and nothing else. The **session** is where the user is:
playhead, playback rate, transposition, current loop, selection, zoom, layer visibility. It is
saved in the project file — it is comfort, not work — but it never enters the history.

Consequences, stated so they are not rediscovered as bugs: undoing a mark deletion does not
move the playhead back; dragging a loop boundary and changing the playback rate create no
`Edit`; opening or closing a project clears the history; saving creates no `Edit` but moves the
baseline of the modified flag, so undoing past a save makes the project modified again.

### History

An `Edit` is `{ command, label_key, before: Document, after: Document }`. Snapshots, not
inverse operations: tiling means that deleting an occurrence moves the boundary of its
neighbours, and renaming a `Part` touches every occurrence, so a hand-written inverse would be
a bug farm, while the document is small enough (hundreds of occurrences) that copying it costs
nothing. The undo label comes from `label_key`, giving "Undo Add mark at playhead".

Continuous gestures — dragging a `Mark`, dragging an occurrence boundary — record one `Edit`
per gesture: `before` captured at `drag_started`, committed at `drag_stopped`, skipped when the
value came back to where it started. The document holds the new value during the gesture; only
the capture is deferred. This lives in the shared editing component of ADR-0001, so it behaves
identically for marks and occurrences.

### Key bindings

Stored in a user settings file, never in the project: `~/.config/transcribe/keybindings.json`.

```json
{
  "version": 1,
  "keybindings": {
    "transport.toggleLoop": "ctrl-l",
    "app.commandPalette": ["f1", "ctrl-shift-p"],
    "mark.addAtPlayhead": null
  },
  "platforms": { "linux": {}, "macos": {}, "windows": {} }
}
```

- The file holds **overrides only**; defaults are compiled into the command table. `Reset` is
  the deletion of a key; `null` or `[]` disables a command.
- A command may hold several bindings.
- The textual form is lowercase and `-`-separated, printable keys written as themselves (`[`,
  `,`, `1`) and other keys written as the lowercased egui name (`space`, `enter`, `escape`,
  `left`, `f1`, `pageup`), so `ctrl-shift-a`, `ctrl-[`, `shift-space`. `mod` is accepted in the
  common section (Ctrl on Linux and Windows, Cmd on macOS) and refused in a platform section.
- An unreadable file, an unknown id or a conflicting override is a diagnostic shown in the
  settings screen; the defaults still load. The app never fails to start over this file.
- Linux is the target platform for v1. The macOS and Windows sections and their glyph rendering
  (`⌘`, `⌥`) are in the schema but untested until the port.

Remapping happens in the interface, not by editing the file.

### Conflicts

A binding is refused at capture time when another enabled command already owns it, naming that
command and offering to take the binding from it. On load, a conflicting override is dropped
with a diagnostic: "last one wins" is replaced by an explicit report. A test asserts that the
compiled defaults contain no duplicate, so the "first command by name silently wins" bug of the
old app cannot come back.

### Dispatch

One dispatcher reads the frame's key events. A command runs only when no text field has focus;
egui supplies the rule rather than us: `KeyboardShortcut::conflicts_with_text_editing()` and
`Context::egui_wants_keyboard_input()`. A small set of keys is reserved and not remappable:
`Escape`, `Enter`, `Tab`, and typing inside the palette. Bare letters are allowed as bindings —
they are what work at the piano needs.

### Palette

`F1` and `Ctrl+Shift+P`. It lists every command, including the unavailable ones (dimmed, with
the reason), grouped by category. Each row shows the localised label and the effective binding,
and carries a `⋯` button: focusable by `Tab`, activated by `Enter`, revealed on hover, the same
menu on right-click or `Shift+F10`. The menu holds `Copy command ID`, `Set keyboard shortcut`,
`Reset shortcut`.

`Set keyboard shortcut` navigates: it opens the key binding settings with the search field
pre-filled with the command id, the row focused, and an obvious way to clear the filter. The
entry is named for its destination rather than as an in-place change, because it is the only
one of the three that leaves the palette.

The search matches the localised label, the command id and the binding tokens, so `ctrl`, a
hand-typed `ctrl-shift-a` and `mark.add` all narrow the list. Changing the language changes what
the label search finds, and nothing else.

### Key binding settings screen

The list of all commands with id, label and effective bindings; a search on the same three
fields; `Modified` and `Conflicts` filters; a recorder per binding ("Press a shortcut… Esc
cancels"); `Reset` per binding and per command; disabling a command; a diagnostics banner;
`Open configuration file` and `Reload`. The recorder widget lives here only — the palette
redirects to it rather than duplicating it.

Out of v1: chorded and double-tap bindings (`Shift Shift`), and multiple binding scopes. The
schema reserves a `scope` field, but v1 has a single value, `global`. Where this screen lives —
a modal, a settings panel, a workshop — belongs to the workspace layout ticket.

### Labels are localised

v1 ships English and French. The command table is the first string set, which validates the
mechanism on a bounded corpus. Three constraints follow; the internationalisation itself is
ticketed separately.

- A command's label is a translation key. The id is never translated and never used as a key.
- Search operates on the translated label, the id and the binding, never on an English string
  stored elsewhere.
- Switching language takes effect without a restart, so nothing may cache a translated label.

### Not in v1

A command inspector — the colour-picker eyedropper that would let the user click any control,
learn which command it runs and set its shortcut there. The `command_button` helper already
records `(Rect, CommandId)` every frame, which is the whole prerequisite; the mode is a later
ticket.

### Handed to other tickets

- **Project file schema (05)**: the project file stores session state — playhead, rate,
  transposition, loop, zoom, layer visibility — beside the document, and stores no key binding.
  Settings files are user-scoped.
- **Scope and screens (10)**: the command palette, the key binding settings screen and the
  redirect between them are in v1.
- **Internationalisation (15)**: the mechanism — catalogue format, locale detection, hot
  switching, French and English.
