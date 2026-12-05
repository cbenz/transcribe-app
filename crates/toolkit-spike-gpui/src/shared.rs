//! Two of the three domain files are included from the prototype, not copied, so they cannot
//! drift. `model.rs` is the exception: it imports `egui::Color32`, and a `use` path cannot name a
//! module of the including crate. This test keeps the copy honest — the only accepted difference
//! is that one import line — so the "the domain is shared, only the UI differs" claim holds.

const PROTOTYPE: &str = include_str!("../../waveform-prototype/src/model.rs");
const SPIKE: &str = include_str!("model.rs");

#[test]
fn model_rs_differs_only_by_the_colour_import() {
    let normalise = |source: &str| {
        let body = source
            .replace("use egui::Color32;", "use crate::palette::Color32;");
        // The spike's copy carries a header saying what it is; drop it before comparing.
        let start = body
            .find("//! The domain objects")
            .expect("both files start with the domain doc comment");
        body[start..].to_owned()
    };
    assert_eq!(normalise(PROTOTYPE), normalise(SPIKE));
}

#[test]
fn layout_and_peaks_are_the_prototype_files() {
    assert!(include_str!("../../waveform-prototype/src/layout.rs").contains("pub fn build_lines"));
    assert!(include_str!("../../waveform-prototype/src/peaks.rs").contains("pub fn synthetic"));
}
