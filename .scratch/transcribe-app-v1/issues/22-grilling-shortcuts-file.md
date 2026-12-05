# What the shortcuts file means across versions

Type: grilling
Status: open
Blocked by: —

## Question

[ADR-0003](../../docs/adr/0003-the-document-is-what-undo-restores.md) and [ticket
04](04-grilling-commands-shortcuts-undo.md) settled that commands are dispatched by one table and
that shortcuts live in a user settings file holding **overrides only**: the defaults stay in the
code, so a later release that changes a default reaches a user who never touched that key.

[ADR-0007](../../docs/adr/0007-the-app-is-built-on-gpui-kit.md) moves the app to `gpui-kit`, where
a binding is a `Box<dyn Action>` handed to GPUI, and the only file-driven path is
`KeyBinding::load` with a JSON of action names. The spike took the shortest route: it writes a file
holding **every** binding and matches action names to action values in code
(`crates/toolkit-spike-gpui/src/workspace.rs`). That works, and it quietly replaces "overrides
only" with "the file is the keymap".

The two models are not equivalent, and the difference is what a user's file means at the next
release:

- **Overrides only (ADR-0003).** The app builds the default `KeyBinding`s in code, then applies the
  user's deltas. A changed default reaches everyone who did not override that key. Cost: the file
  format needs to express "this action, this key" without carrying the full table, and the app has
  to merge two sources into one `Vec<KeyBinding>` before GPUI sees it.
- **The file is the keymap.** The file starts as a copy of the defaults and is theirs from then on.
  Simple to load, simple to explain. Cost: a release that changes a default never reaches an
  existing user, and the defaults exist twice — in the Rust table and in every file ever written.

## What the answer must cover

- Which model wins, and why, in the vocabulary of `Document` / `Session` that ADR-0003 set.
- Where the defaults live, and what happens to a user file written by an older release: unknown
  action names, actions that no longer exist, keys that now collide.
- Whether the command palette, menus and the keymap keep dispatching the same `Action` (the spike
  proved they can; the question is whether the file names that action or an app-level command id —
  ticket 04's `Command`).
- What the interface offers for remapping: a settings screen, a conflict report, or the command
  inspector that the map lists as out of v1.

## Notes

- `KeyBinding::load` takes a JSON keyed by keystroke string with a GPUI action name as the value;
  the name→value table is the app's, so the file is not decoupled from the action enum.
- gpui-kit ships its own keymap conventions for components (the palette binds `↑↓`, `enter`, `esc`
  itself). The app's file must not fight those.
- If the answer contradicts ADR-0003, say so there rather than leaving two ADRs that disagree.
