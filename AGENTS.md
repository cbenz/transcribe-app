# AGENTS.md

## Agent skills

### Issue tracker

Issues live as markdown files under `.scratch/<feature>/`. See `docs/agents/issue-tracker.md`.

### Triage labels

Five canonical roles, label strings identical to their names. See `docs/agents/triage-labels.md`.

### Domain docs

Single-context layout: `GLOSSARY.md` plus `docs/adr/` at the repo root. See `docs/agents/domain.md`.

### Prototypes

`crates/stretch-bench`, `crates/waveform-prototype` and `crates/toolkit-spike-gpui` are throwaway:
no code is promoted to `crates/`, and each crate's README is the source for what it shows and how
to run it.

`--shots` opens a real window. Run it under `Xvfb` with `WAYLAND_DISPLAY` unset, or the app takes
the user's focus — winit prefers the session's Wayland over the `DISPLAY` you set. The command is
in `crates/waveform-prototype/README.md`.
