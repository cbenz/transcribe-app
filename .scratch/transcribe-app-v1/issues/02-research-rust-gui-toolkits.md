# Rust GUI toolkit survey

Type: research
Status: resolved
Blocked by: —

## Question

For a Rust desktop app that plays audio and draws a waveform (infinite horizontal scroll or
multi-line) then a spectrogram, which GUI toolkit? Criteria: custom-drawn timeline, drawing
performance, keyboard and IME, accessibility, Android target, ecosystem maturity.

## Answer

See [research/rust-gui-toolkits.md](../research/rust-gui-toolkits.md).

egui/eframe 0.37 is the recommendation: immediate mode, `Mesh`/`TextureHandle` for both the
waveform and the spectrogram, AccessKit on by default, an official Android target
(`hello_android` + `cargo-apk`), mobile IME reworked in 0.35–0.37. Costs: no native menu
bar, breaking changes at each minor release. Slint 1.18 is the fallback (Android and iOS
documented, native menus, GPLv3 or royalty-free with attribution). GPUI has no Android
target at all, is pre-1.0, and `paint_path` fills without stroke. iced has no upstream
accessibility and declares mobile out of scope.
