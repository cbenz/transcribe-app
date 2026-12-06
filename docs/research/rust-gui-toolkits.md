# Rust GUI toolkit for an audio player with waveform + spectrogram views

Research note, 2026-11-14. Versions and issue states checked on that date.

## The question

A desktop Rust application that plays audio, draws a waveform (horizontally scrolling /
infinite, possibly several lanes), then a spectrogram, with overlays on top of both
(playhead, markers, selections). Requirements to weigh:

- immediate vs retained mode, for a UI that is mostly hand-drawn;
- drawing throughput with lots of geometry (waveform peaks, spectrogram texture);
- text input/IME, remappable shortcuts, accessibility;
- Android today, and at what cost;
- ecosystem (audio, plotting, file drag & drop, native menus, multiple windows);
- how easy it is for an AI agent to work in the API: stability, boilerplate, docs.

Audio itself is toolkit-neutral: `cpal`/`rodio`/`symphonia` are the same crates whichever
UI framework wins. What differs is the drawing model, the platform reach and the
integration surface.

## Short answer

**eframe/egui** for the timeline-and-spectrogram core: immediate mode is a natural fit for
"draw the whole view from state every frame", custom painting is a first-class API, Android
works today, and the ecosystem (`egui_plot`, `rfd`, AccessKit) is the largest of the
native-Rust options. Cost: no native menu bar, per-release breaking changes, and a CPU
tessellation step you have to keep bounded.

**Slint** is the runner-up if the app should look native, ship on Android *and* iOS, and
give menus and accessibility "for free" — at the price of writing the timeline in a
declarative DSL plus `Path`/`Image` elements, and a non-MIT licence.

**GPUI is not a candidate today** (pre-1.0, no Android, fill-only paths, crates.io release
a year behind the repo). **iced** is viable for a desktop-only, mouse-and-keyboard app but
brings no accessibility and no supported mobile. **Tauri** is the right answer only if you
want the drawing done in HTML canvas/WebGL.

## egui / eframe

- **Model**: "Pure immediate mode: no callbacks" — the app rebuilds its UI from state every
  frame. Custom painting is the normal path: `Painter`, `Shape`, `Mesh`, `TextureHandle`
  (`set` / `set_partial` to re-upload). `epaint` turns the emitted shapes into textured
  triangles, tessellated on the CPU each frame
  ([README](https://github.com/emilk/egui/blob/main/README.md),
  [ARCHITECTURE](https://github.com/emilk/egui/blob/main/ARCHITECTURE.md),
  [texture_handle.rs](https://github.com/emilk/egui/blob/main/crates/epaint/src/texture_handle.rs)).
- **Performance**: thousands of line segments per frame are fine; beyond that, pre-build a
  `Mesh` yourself or bake to a texture. A spectrogram is one RGBA texture plus a colormap
  upload — trivial for `egui-wgpu`/`egui_glow`. Watch the tessellation cost in debug builds.
- **Text/IME/keys/accessibility**: AccessKit is on by default under `eframe`, with a
  documented path for custom widgets ([docs/accessibility.md](https://github.com/emilk/egui/blob/main/docs/accessibility.md)).
  IME was reworked in 0.35–0.37 ([CHANGELOG](https://github.com/emilk/egui/blob/main/CHANGELOG.md)),
  mobile autocorrect/IME fixed in 0.36
  ([release notes](https://github.com/emilk/egui/releases/tag/0.36.0)). Shortcuts are
  ordinary key state, so remapping is app code; no built-in keymap file.
- **Mobile**: `eframe` targets "Web, Linux, Mac, Windows, and Android"
  ([eframe README](https://github.com/emilk/egui/blob/main/crates/eframe/README.md)),
  with an official `hello_android` example built via `cargo-apk`
  ([examples/hello_android](https://github.com/emilk/egui/tree/main/examples/hello_android)).
  iOS works through `eframe`'s winit path (safe-area support merged in
  [#7578](https://github.com/emilk/egui/pull/7578)) but there is no official template — only
  community `cargo-mobile` setups.
- **Ecosystem**: `egui_plot` (0.38, 9.2M downloads), `rfd` for file dialogs, `egui_extras`,
  `egui_kittest` for AccessKit-driven UI tests, a large third-party widget list. Multiple
  viewports ship as an example (`multiple_viewports`). No native menu bar: menus are drawn
  inside the window.
- **Agent fit**: small API surface, one function to render a frame, docs.rs is complete;
  the counterweight is churn ("if you want something that doesn't break when you upgrade
  it, egui isn't for you (yet)", README) — 0.37 alone renamed `WidgetType` → `accesskit::Role`
  and deprecated `Id::new`.

## iced

- **Model**: retained, Elm-style (`State` / `Message` / `view` / `update`). Custom drawing
  goes through `canvas::Program::draw`, which builds a `Frame` of meshes — rebuilt on draw,
  no `canvas::Cache` in 0.14. For GPU work there is `widget::shader::Shader`: you implement a
  `Program` with your own wgpu `Primitive`, `Pipeline` and bindings — the cleanest path of
  any toolkit here for a colormapped spectrogram texture.
- **Performance**: `iced_wgpu` (Vulkan/Metal/DX12) with `iced_tiny_skia` as fallback; the
  renderer is the same wgpu stack as egui's, plus a real custom-shader escape hatch.
- **Text/IME/keys/accessibility**: IME support landed in 0.14
  ([release notes](https://github.com/iced-rs/iced/releases/tag/0.14.0)). Accessibility is
  **not** in iced: [#552](https://github.com/iced-rs/iced/issues/552) and
  [#1849](https://github.com/iced-rs/iced/pull/1849) are still open; the working AccessKit
  integration lives in the pop-os/COSMIC fork. Shortcuts are per-widget subscriptions.
- **Mobile**: issue [#302](https://github.com/iced-rs/iced/issues/302) is labelled
  *out of scope*; the maintainer stated no interest in maintaining Android/iOS. Community
  forks (`iced_android`, Oct 2026 comment in that thread; `iced_mobile`) run real apps, but
  that is a fork you would own.
- **Ecosystem**: `iced_aw` (0.14.1) for extra widgets; `plotters-iced` last released for
  iced 0.13 (2024-09) — a typical sign of the ecosystem lagging the framework. Multiple
  windows via `iced::daemon` + `window::open`. Menus are drawn overlays, not native.
- **Agent fit**: very regular API shape (messages + update), good book, but the type
  gymnastics for custom widgets and the 0.13→0.14 gap make it rougher than egui in practice.

## GPUI (Zed) — platforms and project status

Stated plainly, because it matters:

- **Targets, from `gpui_platform` itself**: macOS (Metal), Linux and FreeBSD (Wayland and/or
  X11, Blade/Vulkan), Windows (Win32 + DirectWrite), iOS (`gpui_ios`: UIKit/CoreText/Metal,
  safe areas, keyboard insets, touch), and WebAssembly (`gpui_web`). **There is no Android
  crate** — `gpui_platform`'s `cfg_select!` has no Android arm
  ([gpui_platform.rs](https://github.com/zed-industries/zed/blob/main/crates/gpui_platform/src/gpui_platform.rs),
  [gpui_platform/Cargo.toml](https://github.com/zed-industries/zed/blob/main/crates/gpui_platform/Cargo.toml)).
  The README still only documents macOS/Linux/Windows setup.
- **Status**: pre-1.0, "There will often be breaking changes between versions", and "the
  best way to learn these APIs is to read the Zed source code"
  ([gpui README](https://github.com/zed-industries/zed/blob/main/crates/gpui/README.md)).
  The crate on crates.io is **0.2.2, published 2025-10-22** while the repo has moved on to
  `gpui_platform`/`gpui_ios`/`gpui_windows`/`gpui_web`. The ecosystem filled the gap with
  mirrors and forks — `gpui-unofficial`, `gpui-ce`, `bite-gpui`, `gpui-box`, Longbridge's
  `gpui-component`/`gpui-fast` ([gpui-archipelago manifest](https://gpui-archipelago.github.io/manifest/)).
  That fragmentation is the real measure of maturity.
- **Drawing**: hybrid immediate/retained, GPU-first. The scene is a fixed set of primitives —
  shadow, quad, path, underline, monochrome/subpixel/polychrome sprites, surface — each with
  its own shader
  ([scene.rs](https://github.com/zed-industries/zed/blob/main/crates/gpui/src/scene.rs),
  [Zed blog](https://zed.dev/blog/videogame)). `paint_path` fills a path with a single
  `Background` colour plus an even-odd flag: **no stroke width, no gradient, no per-pixel
  effect**. A waveform polyline is therefore either a closed filled polygon or a quad per
  column. Images come from the asset/image cache (`img()`, `ImageSource`), so streaming a new
  texture per frame fights the caching model.
- **The rest**: native app menus (`platform::app_menu`), `Action` + keymap system (the most
  explicit of the five, it is what Zed's user keymaps are built on), AccessKit plumbing with
  an `examples/a11y` ([_accessibility.rs](https://github.com/zed-industries/zed/blob/main/crates/gpui/src/_accessibility.rs)),
  multiple windows by construction.
- **Agent fit**: attractive primitives, unhelpful documentation, and an API that moves under
  you. For an agent-written app that is the worst combination.

## Slint

- **Model**: retained, declarative `.slint` DSL compiled into Rust (also C++/JS/Python).
  Custom drawing is `Path` (SVG commands or `MoveTo`/`LineTo`/`ArcTo` elements) and `Image`
  built from a `SharedPixelBuffer`; a wgpu texture can be imported, but only behind the
  `unstable-wgpu-29/30` feature flags with `set_rendering_notifier`
  ([Path](https://docs.slint.dev/latest/docs/slint/reference/elements/path/),
  [Image](https://docs.slint.dev/latest/docs/rust/slint/struct.Image),
  [slint::wgpu_30](https://docs.slint.dev/latest/docs/rust/slint/wgpu_30/)).
- **Performance**: renderer choice is explicit (Skia, FemtoVG, FemtoVG-on-wgpu, Vello
  experimental, software). FemtoVG and the software renderer rebuild path data while drawing
  and Skia caches per item, so a waveform made of many `Path` items is the wrong shape —
  bake it into an `Image` instead
  ([backends & renderers](https://docs.slint.dev/latest/docs/slint/guide/backends-and-renderers/backends_and_renderers/)).
- **Accessibility/menus**: AccessKit-backed accessible roles since 1.7; `MenuBar` is native
  on macOS/Windows (via muda) and drawn elsewhere
  ([Window docs](https://docs.slint.dev/latest/docs/slint/reference/window/window/)) — the
  only toolkit here that gives you a native menu bar without extra plumbing.
- **Mobile**: officially supported on Android (`android-activity` backend) and iOS
  (winit + Skia), with documented setup and safe-area/keyboard-inset APIs
  ([Android](https://docs.slint.dev/latest/docs/slint/guide/platforms/mobile/android/),
  [iOS](https://docs.slint.dev/latest/docs/slint/guide/platforms/mobile/ios/)).
  This is the only mature Rust-native option that covers both mobile platforms today.
- **Licence**: GPLv3, commercial, or the royalty-free desktop/mobile/web licence that
  requires an "About Slint" attribution ([licensing](https://slint.dev/pricing)).
- **Agent fit**: the DSL is the friction. Every custom visual is two edits (`.slint` +
  Rust property plumbing), the compiler catches less than Rust does, and the docs split
  between DSL reference and per-language API.

## Tauri (if the frontend is web)

- **Model**: Rust backend, webview frontend. Rendering is HTML/canvas/WebGL, so the
  immediate-vs-retained question becomes "canvas 2D or a WebGL shader". Mature waveform
  components already exist and expose exactly the primitives this app needs: wavesurfer.js
  `renderFunction(peaks, ctx)` for custom drawing, BBC `peaks.js` with zoom views and point
  and segment markers ([wavesurfer styling](https://wavesurfer.xyz/docs/styling/),
  [peaks.js](https://github.com/bbc/peaks.js/)).
- **Mobile**: Android and iOS have been part of Tauri since 2.0 (Oct 2024), with
  `tauri android/ios dev|build` and native plugin bridging
  ([Tauri 2.0 release](https://v2.tauri.app/blog/tauri-20/),
  [CLI](https://v2.tauri.app/reference/cli/)).
- **The catch**: five different webview engines depending on target, and the Linux one
  (`webkit2gtk`) is whatever the distro ships — Tauri documents the version spread explicitly
  ([webview versions](https://v2.tauri.app/reference/webview-versions/)). A 60 fps scrolling
  spectrogram plus a large waveform is the kind of workload where that variance shows up.
- **Menus/windows/a11y/IME**: native menus, tray and multiple windows are first-class;
  text input and accessibility come from the webview, which is a genuine advantage.
- **Agent fit**: two languages and an IPC boundary, but the largest documentation corpus and
  a stable (2.x) API.

## Comparison

| | egui/eframe | iced | GPUI | Slint | Tauri |
|---|---|---|---|---|---|
| UI model | immediate | retained (Elm) | hybrid immediate/retained | retained (DSL) | web frontend |
| Custom timeline drawing | `Painter`/`Mesh`/`Shape`, best fit | `canvas::Program`, or custom wgpu `Shader` | quads + fill-only paths; no strokes | `.slint` `Path`/`Image`, no imperative canvas | canvas 2D / WebGL |
| Spectrogram texture | `TextureHandle::set` | wgpu `Primitive` (best control) | image asset cache (awkward) | `Image` from pixel buffer; raw wgpu behind `unstable-*` | WebGL/2D canvas |
| Text input / IME | good, mobile IME reworked 0.35–0.37 | good since 0.14 | native text system, IME used by Zed | good, virtual-keyboard events | native webview (best) |
| Remappable shortcuts | app-level key state | per-widget subscriptions | `Action` + keymap (best) | `MenuItem.shortcut`, `KeyBinding` | web key handling / JS libs |
| Accessibility | AccessKit on by default | none in-tree (COSMIC fork) | AccessKit plumbing, young | AccessKit since 1.7 | webview semantics |
| Android | yes (`hello_android` + cargo-apk) | no official; community fork | **no** | yes, documented | yes, documented |
| iOS | works, no official template | no | `gpui_ios` exists | yes, documented | yes, documented |
| Native menus | no (drawn) | no (drawn overlay) | yes | yes on macOS/Windows (muda) | yes |
| Multiple windows | viewports example | `daemon` + `window::open` | first-class | `Window` per component | yes |
| Plotting ecosystem | `egui_plot` 0.38 | `plotters-iced` (stale) | `plotters-gpui` (community) | none first-party | everything on npm |
| Stability | 0.37, breaking per release | 0.14, "experimental" | 0.2.2 on crates.io, pre-1.0 | 1.18.1, semver | 2.12 stable, 3.0 alpha |
| Licence | MIT/Apache-2.0 | MIT | Apache-2.0 | GPLv3 / royalty-free / commercial | MIT/Apache-2.0 |
| Agent fit | high (docs.rs, tiny API) | medium | low | medium-low (DSL) | medium-high |

## Recommendation

1. **Build on `eframe`/`egui`.** The waveform and spectrogram are exactly what immediate mode
   is good at: the whole view is a pure function of `(samples, viewport, playhead, markers)`,
   and overlays are just draw calls in z-order. Concretely: min/max envelope per pixel column
   as a `Mesh`; spectrogram as one RGBA `TextureHandle` updated only when the analysis window
   moves; markers and playhead as `Shape`s. Keep the tessellated geometry under a few
   thousand shapes per frame and it stays well inside 16 ms.
2. **Accept the two known gaps**: draw your own menu bar (or ship no menu bar and expose a
   command palette — which also gives you the remappable-shortcut feature for free), and pin
   the egui version during active development, upgrading deliberately.
3. **Keep Slint as the switch target** if a native-looking shell, both mobile platforms, and
   out-of-the-box accessibility become more important than drawing freedom. The migration
   cost is a `.slint` rewrite of the shell — the drawing code would become `Image`-baking,
   which is the same work you would do in egui anyway.
4. **Rule out GPUI** for this project: no Android, fill-only paths for a line-based waveform,
   an unstable API, and a published crate that trails the repository by a year.
5. **Rule out iced unless the app stays desktop-only and accessibility is out of scope**; its
   wgpu `Shader` widget is the best tool in this list for the spectrogram, but you would be
   adopting two known gaps rather than one.
6. **Choose Tauri only if you want the UI in TypeScript.** It wins on IME, accessibility,
   menus and mobile breadth; it loses on rendering consistency across webviews and on
   keeping the whole app in Rust.

## What would change this recommendation

- Android becomes the primary target before the desktop app ships → Slint or Tauri.
- Accessibility becomes a hard requirement with a native menu bar → Slint.
- The spectrogram must be GPU-computed with a custom pipeline today → re-evaluate iced's
  `Shader` widget, or run a wgpu surface under an egui overlay (`egui-wgpu` gives you the
  device and queue).

## Sources

Primary, checked 2026-11-14:

- egui: [README](https://github.com/emilk/egui/blob/main/README.md),
  [ARCHITECTURE](https://github.com/emilk/egui/blob/main/ARCHITECTURE.md),
  [CHANGELOG](https://github.com/emilk/egui/blob/main/CHANGELOG.md),
  [accessibility docs](https://github.com/emilk/egui/blob/main/docs/accessibility.md),
  [eframe README](https://github.com/emilk/egui/blob/main/crates/eframe/README.md),
  [hello_android](https://github.com/emilk/egui/tree/main/examples/hello_android),
  [PR #7578 (iOS safe area)](https://github.com/emilk/egui/pull/7578),
  [epaint texture handle](https://github.com/emilk/egui/blob/main/crates/epaint/src/texture_handle.rs)
- iced: [README](https://github.com/iced-rs/iced/blob/master/README.md),
  [0.14 release](https://github.com/iced-rs/iced/releases/tag/0.14.0),
  [canvas](https://github.com/iced-rs/iced/blob/master/widget/src/canvas.rs),
  [shader widget](https://github.com/iced-rs/iced/blob/master/widget/src/shader.rs),
  [mobile issue #302](https://github.com/iced-rs/iced/issues/302),
  [a11y issue #552](https://github.com/iced-rs/iced/issues/552),
  [a11y PR #1849](https://github.com/iced-rs/iced/pull/1849)
- GPUI: [README](https://github.com/zed-industries/zed/blob/main/crates/gpui/README.md),
  [gpui_platform.rs](https://github.com/zed-industries/zed/blob/main/crates/gpui_platform/src/gpui_platform.rs),
  [gpui_platform/Cargo.toml](https://github.com/zed-industries/zed/blob/main/crates/gpui_platform/Cargo.toml),
  [gpui_ios](https://github.com/zed-industries/zed/tree/main/crates/gpui_ios),
  [scene.rs primitives](https://github.com/zed-industries/zed/blob/main/crates/gpui/src/scene.rs),
  [_accessibility.rs](https://github.com/zed-industries/zed/blob/main/crates/gpui/src/_accessibility.rs),
  [rendering blog post](https://zed.dev/blog/videogame),
  [crates.io gpui](https://crates.io/crates/gpui),
  [ecosystem manifest](https://gpui-archipelago.github.io/manifest/)
- Slint: [backends & renderers](https://docs.slint.dev/latest/docs/slint/guide/backends-and-renderers/backends_and_renderers/),
  [Path element](https://docs.slint.dev/latest/docs/slint/reference/elements/path/),
  [Window/MenuBar](https://docs.slint.dev/latest/docs/slint/reference/window/window/),
  [Image](https://docs.slint.dev/latest/docs/rust/slint/struct.Image),
  [slint::wgpu_30](https://docs.slint.dev/latest/docs/rust/slint/wgpu_30/),
  [Android](https://docs.slint.dev/latest/docs/slint/guide/platforms/mobile/android/),
  [iOS](https://docs.slint.dev/latest/docs/slint/guide/platforms/mobile/ios/),
  [licensing](https://slint.dev/pricing)
- Tauri: [Tauri 2.0 announcement](https://v2.tauri.app/blog/tauri-20/),
  [CLI](https://v2.tauri.app/reference/cli/),
  [webview versions](https://v2.tauri.app/reference/webview-versions/),
  [window menu](https://v2.tauri.app/learn/window-menu/)
- Rendering references for the waveform/spectrogram work:
  [wavesurfer.js custom render](https://wavesurfer.xyz/docs/styling/),
  [peaks.js](https://github.com/bbc/peaks.js/)

Not verified here: whether Slint's `MenuBar` covers every Linux GTK menu convention;
measured frame times on any of these stacks for a real 1-hour 48 kHz file. Both are worth a
one-day spike before committing.
