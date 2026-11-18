# Internationalisation

Type: grilling
Status: open
Blocked by: 04

## Question

How is the interface localised, and what does shipping French and English in v1 require?

Ticket 04 settled three constraints and nothing else: a command's label is a translation key,
search operates on the translated label, the id and the binding, and a language switch takes
effect without a restart. Everything else is open:

- The catalogue format and the crate. Candidates: Project Fluent through `fluent` or
  `i18n-embed-fl`, whose `fl!` macro replaces the string at the call site and which is what egui
  users report using; a gettext `.po` workflow; or a small JSON catalogue of our own.
- The key strategy. Hierarchical slugs (`agentLaunch.connectSsh`), opaque ids, or the English
  string as the key. Orca's keys are slugs with the English string passed as a fallback at the
  call site, so a missing translation renders English rather than a blank or a key.
- Locale detection and the language setting: `DesktopLanguageRequester`-style system locale,
  an explicit setting, or both with the setting overriding.
- What the plural and gender story has to be. Fluent carries it, a flat catalogue does not, and
  the answer decides whether the format can be swapped later.
- Fonts and layout. egui ships no fallback font chain and French alone will not exercise it;
  the offered-locale list must not promise a language the interface cannot lay out.
- Where the strings live: compiled into the binary, or loaded from a directory so a translation
  can be added without rebuilding.

Facts already gathered:

- egui 0.37 and eframe have no i18n of their own; the question is entirely ours.
- `fluent-rs` is maintained (0.17.0, May 2025, Apache-2.0) and models plurals, gender and
  selection in the message itself.
- egui discussion emilk/egui#1751 recommends `i18n-embed` + `i18n-embed-fl`: a `fl!` macro at
  the call site, `DesktopLanguageRequester` for the system locale on Linux, Windows and macOS,
  catalogues embedded in the binary.
- `egui-i18n` exists and claims egui 0.37 compatibility with hot language switching, but it is
  young.

The command table is the first string set, so the mechanism is validated there before the
screens are touched.
