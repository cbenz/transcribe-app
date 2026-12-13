# Localisation runs on the kit's catalogue, and plurals on CLDR

[#20](https://github.com/cbenz/transcribe-app/issues/20) asked how the interface is localised. The
question was written in the egui era, and it shrank when
[#14](https://github.com/cbenz/transcribe-app/issues/14) moved the app to gpui-kit: `gpui-component`
already calls `rust_i18n::i18n!("locales", fallback = "en")`, ships its own strings in
`locales/ui.yml`, and reads them with `t!("Dialog.ok")`. The crate was chosen by the toolkit before
we had a say.

So the decision is not which string mechanism to adopt, but how many to accept, and what to provide
that no catalogue format in the stack provides.

## Decision

**One string mechanism, the kit's.** `rust-i18n` 4.2, catalogues at `crates/app/locales/ui.yml`,
`_version: 2`, embedded in the binary at compile time. No second mechanism: the kit's 122 strings go
through `t!` and can only be overridden through the same path, so anything else would sit beside
`rust-i18n` and not replace it.

**Three key namespaces.** `command.<command id>` for a command's label, `app.` for everything else we
write, `gpui_component.` for overrides of the kit's own catalogue. Keys are hierarchical slugs. A
command's id never moves into the catalogue: the key is `command.mark.addAtPlayhead`, the id stays
`mark.addAtPlayhead`, which is what the keymap file writes and the palette shows
([ADR-0010](0010-the-shortcuts-file-holds-overrides.md)). A missing key falls back to English, held
by a test rather than by convention.

**A locale is offered only when it is complete**, and the two offered in v1 — English and French —
are written in code rather than derived from the files present. A list derived from the catalogue
directory would offer a language nobody finished.

**Plurals carry the CLDR category in the key and take the count by interpolation.** The category
comes from `icu_plurals`, adopted from v1.

```yaml
app:
  mark_count:
    one:  { en: "%{count} mark",     fr: "%{count} repère" }
    many: { fr: "%{count} de repères" }
    other: { en: "%{count} marks",   fr: "%{count} repères" }
```

A counted base is a node whose children are category names, each holding the messages for that form.
Lookup asks `PluralRules::category_for(count)` for the current locale and formats
`<base>.<category>`. The set of forms is per locale and comes from CLDR, not from us: French has
three (`many` covers exact millions), German two, Japanese one (`other` alone), Russian four, Arabic
six.

**The parity check is therefore mechanical.** For every locale, for every counted base — a node whose
messages contain `%{count}` — the set of category children must equal `PluralRules::categories()` for
that locale. Without it, `rust-i18n`'s English fallback would silently fill a missing form and a
French user would read "1 000 000 marks".

**Numbers go through a formatter of our own**, with the locale's decimal and thousands separators and
the space before `%`; `icu_decimal` waits. The timecode is machine format and stays untranslated in
every locale.

**The locale lives in one place.** A user preferences file of its own — not the keymap file, whose
`version` and `platform` describe something else, and never the project file. Precedence: `--locale`
for one run, then the preference, then the system locale detected once through `sys-locale`, then
English. `set_locale` is process-global state outside GPUI's change tracking, so a switch must also
notify the views that hold translated text; the no-restart requirement from
[#5](https://github.com/cbenz/transcribe-app/issues/5) is met at that price.

## Consequences

**A contributed language is catalogue-only.** German adds `one` and `other`, Japanese adds `other`,
Russian adds four. No Rust, no linguistic rules in the pull request, which is the reason `icu_plurals`
was preferred over a hand-written rule: the rule is data, and the data is already there.

**The interface promises Latin scripts only.** GPUI's fallback stack (`.ZedSans`, Ubuntu, Cantarell,
Noto Sans, DejaVu Sans…) covers accented Latin, verified on `é`, `œ`, `« »`; it does not cover
Japanese, Russian or Arabic. The catalogue above demonstrates that the mechanism handles six plural
forms; the *interface* would still need bundled fonts and RTL layout to render them, and neither is
promised. A locale is offered when its catalogue is complete **and** the interface can draw it.

**The kit's own strings are ours to carry.** 122 English keys are met on dialogs, the command palette,
the dock tab menu, the preferences screen, selects, the colour picker and input context menus. The
French block goes upstream to gpui-kit — 0.11 added Japanese, so locale contributions are accepted —
and is carried meanwhile as `gpui_component.` entries in our catalogue. Never a mixed-language
interface.

**Gender is not mechanised.** Copy is written so that it does not depend on it ("Repère placé",
"Aucun repère"), and that is a rule for the spec, not code.

**The French term table belongs to the spec, not the glossary.** `GLOSSARY.md` stays the English
domain vocabulary; `docs/spec/v1.md` carries the French rendering of `Mark`, `Part`, `Layer` and the
rest, because that is a constraint on the builder.

## Considered options

**Fluent, beside rust-i18n.** Measured on a throwaway binary: 22 crates and a 16 s cold build against
67 crates and 52 s for `rust-i18n` alone, for +264 KB of binary. Cheaper than expected, and it buys
CLDR plural categories plus selection *inside* the message — `{ $count -> [one] … }`, nested variants,
gender. Rejected on three counts. It cannot replace `rust-i18n`, because the kit's strings and its
`extend!` merge stay on it, so we would carry two catalogues, two current-locale states and a switch
that does three things instead of one. It wraps every interpolated value in the bidi isolation marks
U+2068/U+2069, invisible on screen but present in the string, so tests compare against them and a copy
to the clipboard carries them. And `fluent-bundle` 0.16 has no `NUMBER()` or `DATETIME()` builtin at
all — the `.ftl` renders `{NUMBER()}` literally — so the number formatter would still be ours.

**A hand-written plural rule.** `fr: count <= 1`, `en: count == 1`, five lines and no dependency.
This is what the ticket first resolved to, and it is wrong: French has a third category, `many`, for
exact millions, so the rule was already incomplete for a single language, and a contributor's
language would have needed its own line of Rust.

**ICU4X for numbers.** Feasible, and the reason it waits is size and surface rather than principle:
`icu_decimal` brings a data provider for what amounts to a comma, and GPUI draws its own text, so
nothing is saved on integration. The threshold is stated: a locale with another number system or
another calendar brings it in.

**Catalogues loaded from a directory beside the binary**, so a translation can be fixed without a
release. Rejected for v1: it moves the failure mode to the user's machine (a broken YAML, a lost key)
and needs its own validation, while a `--locale` flag serves tests and screenshots.
