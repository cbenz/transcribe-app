# Transcribe App

A free software desktop app for transcribing music by ear. It plays a recording slowly and in
tune, draws the waveform as stacked lines, and lets the user annotate the structure of the piece
and the passages they work on.

Rust, desktop (Linux, macOS, Windows), MIT, no paid licence anywhere in the stack.

## Status

The app binary does not exist yet. `docs/spec/v1.md` is being assembled ([#26](https://github.com/cbenz/transcribe-app/issues/26)), steered by the
map issue ([#1](https://github.com/cbenz/transcribe-app/issues/1)). What runs today is the shared audio engine and four prototypes
built to settle decisions the spec depends on.

## Workspace

| Crate | What it is | Fate |
|---|---|---|
| `crates/engine` | decoding (symphonia), resampling (rubato), the time-stretch engines, their metrics and the tone battery | stays, shared by the app |
| `crates/stretch-bench` | egui bench that chose the engine lineup; also the headless report that produces the numbers quoted in the ADRs | throwaway |
| `crates/waveform-prototype` | egui prototype of the multi-line waveform and the workspace layout | throwaway |
| `crates/toolkit-spike-gpui` | the same screen ported to `gpui-kit` for the toolkit decision | throwaway |
| `crates/waveform-attacks` | `gpui-kit` prototype of the waveform under a beat grid, for the drawing decision | throwaway |

`crates/app` is where the application lands once the spec is published. `AGENTS.md` lists the rules
for working in the prototypes: no code is promoted out of them, and each crate's README is the
source for what it shows and how to run it.

The bench is egui only because it already ran; the app is built on `gpui-kit`
([ADR-0007](docs/adr/0007-the-app-is-built-on-gpui-kit.md)).

## Where to read

- [`GLOSSARY.md`](GLOSSARY.md) — the domain vocabulary (Layer, Mark, Part, Structure, tempo).
  Read it first; the ADRs use these words as names.
- [`docs/adr/`](docs/adr/) — the decisions, with the alternatives they rejected.
- [`docs/research/`](docs/research/) — the surveys behind those decisions: time-stretch engines,
  GUI toolkits, slowdown metrics, structure models.
- [`AGENTS.md`](AGENTS.md) — how an agent works here, and [`docs/agents/`](docs/agents/) for the
  issue tracker, triage labels and domain docs conventions.

Issues and the map live on GitHub, `cbenz/transcribe-app`.

## Building

```sh
cargo build                    # engine + the four prototypes
cargo test -p engine           # engine tests
```

Each prototype has its own README for the command that runs it. The bench can also be built
headless and asked for its report:

```sh
cargo run --release -p stretch-bench -- --report --out report.md
```

Rubber Band (GPL-2.0-or-later) stays behind the bench's `rubberband` feature and must not enter a
binary that is not GPL; see [`crates/stretch-bench/README.md`](crates/stretch-bench/README.md).
