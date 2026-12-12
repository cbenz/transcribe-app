# The shortcuts file holds overrides over a compiled table

[ADR-0003](0003-the-document-is-what-undo-restores.md) keeps the `Document` apart from the
`Session` and says nothing about shortcuts. [#5](https://github.com/cbenz/transcribe-app/issues/5)
settled them: one command table dispatched by a single function, and a user settings file holding
**overrides only**, so a release that changes a default reaches a user who never touched that
key. [#14](https://github.com/cbenz/transcribe-app/issues/14) moved the app to `gpui-kit`, where
a binding is a `Box<dyn Action>` handed to GPUI and the only file-driven path is
`KeyBinding::load`, a JSON keyed by keystroke with an action name as the value. The spike took the
shortest route and wrote a file holding every binding, which quietly replaced "overrides only"
with "the file is the keymap". [#15](https://github.com/cbenz/transcribe-app/issues/15) settled
which of the two survives, and what a file means at the next release.

## Decision

**The compiled table is the keymap; the file holds deltas.** Defaults live in the command table in
`crates/app`, the file records only what the user changed. It is user configuration: it belongs to
neither the `Document` nor the `Session`, it is never written into the project file, and undo
never touches it.

GPUI settles collisions by context depth and then by load order, the later binding winning, so the
merge is two `cx.bind_keys` calls in order — defaults first, overrides after. Nothing is sorted,
nothing is merged by hand, and a rebind is `cx.clear_key_bindings()` followed by the same two
calls. Disabling a command is GPUI's own `Unbind`, which needs no special case.

## Consequences

**The file names the `Command`, not the `Action`.** Its keys are command ids — `mark.addAtPlayhead`
— which are stable, untranslated and shown in the palette. A macro derives the name-to-`Box<dyn
Action>` table from the command declaration, so an action name never appears in a user's file and
the mapping exists once. This is the only place the toolkit enters the shortcut model.

**Keys are written with their real names, one canonical form per OS.** `ctrl`, `alt`, `shift`,
`super` on Linux, `cmd` on macOS, `win` on Windows, `fn`, then the key. The `mod` and `secondary`
aliases are gone: `mod` already means something else under X11, and `secondary` is GPUI's word.
Nothing else is accepted — no `control`, no `esc`, no `⌘` — because the application is the only
writer, so the vocabulary it writes is the only one it reads. `mod4` and `mod5` and `meta` are
refused: the platform modifier already has a name, and AltGr is text input, not a binding.

```json
{
  "version": 1,
  "platform": "linux",
  "keybindings": {
    "mark.addAtPlayhead": ["super-shift-m"],
    "transport.play": null,
    "app.commandPalette": ["f1", "ctrl-shift-p"]
  }
}
```

Fewer than the four per-OS names would force a reader to know that `super` means `cmd` on macOS;
more, an alias table nobody can verify. A file written on another OS loads, and `platform` is what
lets the interface say so once. The defaults are still per-OS in code: `ctrl-shift-z` on Linux,
`cmd-shift-z` on macOS.

**The interface writes the file, and only for a reason.** A captured keystroke, a `Reset`, a
disabled command, a migration. Pretty-printed, keys sorted, replaced atomically through a temporary
file. Never on exit, never as a side effect of loading.

**A file from another version is migrated, never guessed.** `version` and a list of migrations, one
per destination version, each of which renames an id, removes a command that no longer exists, or
rewrites a keystroke token. Two commands split in two is not a migration: the entry stays inert
with a diagnostic. A file newer than the binary has every entry quarantined — the app runs on
defaults and writes nothing until the user decides. Anything unreadable, unknown or conflicting
loads as a diagnostic in the shortcut settings and never stops the app, and what could not be
applied is preserved as written so a downgrade or a shared configuration loses nothing.

**A keystroke belongs to the deepest surface that claims it.** Components of `gpui-kit` bind their
own keys in their own key context, so `↑↓`, `enter` and `escape` inside a list, popup or dialog
shadow the app for as long as the component is open; the app does not reserve them and does not
warn about them. `escape`, `enter` and `tab` outside a component are refused at capture, as the way
out of any overlay. Everything else, including the palette chord and bare letters, is a command
like any other.

GPUI dispatches key bindings before text input, so #5's "a command runs only when no text field has
focus" is not free: an interceptor suspends the app's bindings while a text field accepts text
input, `escape` excepted. A surface that wants bare keys as something other than commands — the
piano keyboard that plays notes — handles them itself on the focused element and never enters this
file.

**The application does not explain the system.** No advice about which chord a desktop environment
may have taken. A preferences screen listing the keystrokes the app actually received, and the
command each one ran, lets a user see for themselves whether a chord arrives; where that screen
lives belongs to the screen inventory
([#24](https://github.com/cbenz/transcribe-app/issues/24)).

## Considered options

**The file is the keymap.** Simpler to load and to explain, and it was what the spike did. It costs
a changed default never reaching an existing user, and the defaults existing twice, in the Rust
table and in every file ever written.

**Overrides merged into one `Vec<KeyBinding>` by hand.** What the ticket assumed the overrides-only
model would cost. It does not: load order does the work, and `Unbind` covers disabling.
