# AGENTS.md

## Agent skills

### Issue tracker

Issues live in GitHub Issues (`cbenz/transcribe-app`), driven by the `gh` CLI. See `docs/agents/issue-tracker.md`.

### Triage labels

Five canonical roles, label strings identical to their names. See `docs/agents/triage-labels.md`.

### Domain docs

Single-context layout: `GLOSSARY.md` plus `docs/adr/` at the repo root. See `docs/agents/domain.md`.

### GPUI Kit skills

The app is built on **gpui-kit** — [#14](https://github.com/cbenz/transcribe-app/issues/14)'s verdict, to be recorded as ADR-0007. GPUI Kit ships
its normative guides as agent skills: the Coding Guides (architecture, `RenderOnce` vs `Entity<T>`,
state ownership, stable identity, naming, testing) and the Design Guides (layout, spacing,
hierarchy, interaction states, overlays, copy). They are requirements, not inspiration, and they
are not in the crate.

They are installed **globally**, at user level, like the other skills:

```sh
npx skills add longbridge/gpui-kit -g     # -> ~/.agents/skills/{gpui-kit,gpui-kit-design-guides}
```

If `~/.agents/skills/gpui-kit` is missing, install it before touching UI. The guides describe the
API of the release they ship with, so they are only right for a project on that release: the
skills on `main` track the latest gpui-kit, this crate is on **0.11** until it says otherwise. When
`Cargo.toml` moves to 0.12, re-run the command in the same change — the version here is the only
pin there is, a global install has no lock file.

Read the relevant skill before any UI work, and again before reviewing it:

| Skill | Read before |
|---|---|
| `gpui-kit` (`references/coding-guides.md`) | architecture, state ownership, public API, naming, testing — any non-trivial change |
| `gpui-kit-design-guides` (`references/design-guides.md`) | choosing or changing a screen, layout, component, interaction state, overlay, or interface copy |

Skipping them is how a codebase ends up with literal hex colours, index-based `ElementId`s and
custom clickable `div`s where the kit already has the behaviour.

### Prototypes

`crates/stretch-bench`, `crates/waveform-prototype` and `crates/toolkit-spike-gpui` are throwaway:
no code is promoted to `crates/`, and each crate's README is the source for what it shows and how
to run it.

`--shots` opens a real window. Run it under `Xvfb` with `WAYLAND_DISPLAY` unset, or the app takes
the user's focus — winit prefers the session's Wayland over the `DISPLAY` you set. The command is
in `crates/waveform-prototype/README.md`.
