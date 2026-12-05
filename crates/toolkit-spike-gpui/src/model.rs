//! The prototype's `model.rs`, copied verbatim except for one line: `use egui::Color32` becomes
//! `use crate::palette::Color32`, because a `use` path cannot name a module of the crate that
//! includes the file. `src/shared.rs` asserts that this is the only difference.

//! The domain objects the view has to place on screen, in the vocabulary of GLOSSARY.md:
//! Part, Occurrence, Structure, Layer, Mark, Span — plus the Session bits (playhead, selection,
//! loop) that are saved but never undone.
//!
//! Nothing here is stored: the annotations are generated so the layout can be judged against an
//! hour of real audio without annotating an hour by hand. They are demo content, not data.

use crate::palette::Color32;

/// A chord attack, as an offset from the start of its part. Chords are entered at arbitrary
/// timecodes: there is no grid, no bar, no beat in v1, so nothing here is rounded.
pub struct Chord {
    pub offset: f64,
    pub label: String,
}

pub struct Part {
    pub name: String,
    pub color: Color32,
    /// The chords of one pass, shared by every occurrence of the part: the same A has the same
    /// chords and the same length every time it comes round.
    pub chords: Vec<Chord>,
    /// Length of one pass, in seconds. Demo content: without a tempo a part cannot be measured
    /// in bars.
    pub nominal: f64,
}

pub struct Occurrence {
    pub part: usize,
    pub start: f64,
}

pub struct Structure {
    pub parts: Vec<Part>,
    pub occurrences: Vec<Occurrence>,
    /// End of the media. The prototype has no project file, so it keeps this beside the tiling;
    /// in the spec the media duration comes from the opened file.
    pub media_duration: f64,
}

impl Structure {
    pub fn new(parts: Vec<Part>, occurrences: Vec<Occurrence>, media_duration: f64) -> Self {
        Self {
            parts,
            occurrences,
            media_duration,
        }
    }

    /// End of an occurrence: where the next one starts, and the end of the media for the last.
    pub fn end_of(&self, index: usize) -> f64 {
        match self.occurrences.get(index + 1) {
            Some(next) => next.start,
            None => self.media_duration,
        }
    }

    pub fn duration(&self) -> f64 {
        self.media_duration
    }

    pub fn occurrence_at(&self, t: f64) -> Option<usize> {
        match self
            .occurrences
            .binary_search_by(|o| o.start.partial_cmp(&t).unwrap())
        {
            Ok(index) => Some(index),
            Err(0) => None,
            Err(index) => Some(index - 1),
        }
    }

    pub fn color_of(&self, index: usize) -> Color32 {
        self.parts[self.occurrences[index].part].color
    }

    /// Whether an occurrence is a part that does not count (applause, a count-in, speech).
    pub fn is_ignored(&self, index: usize) -> bool {
        self.parts[self.occurrences[index].part].name == "Ignored"
    }
}

pub struct Layer {
    pub name: String,
    pub color: Color32,
    pub marks: Vec<f64>,
    pub visible: bool,
}

/// Where the user is. Saved with the project, never undone.
pub struct Session {
    pub playhead: f64,
    /// A dragged range, in seconds.
    pub selection: Option<(f64, f64)>,
    /// The loop boundaries, whether or not the loop is armed.
    pub loop_range: Option<(f64, f64)>,
    pub loop_on: bool,
    /// Narrowing: the rest of the piece is treated as if it did not exist, marks and all kept.
    pub isolate: Option<(f64, f64)>,
}

impl Default for Session {
    fn default() -> Self {
        Self {
            playhead: 0.0,
            selection: None,
            loop_range: None,
            loop_on: false,
            isolate: None,
        }
    }
}

impl Session {
    /// The time range the view and the playback are restricted to.
    pub fn region(&self, duration: f64) -> (f64, f64) {
        match self.isolate {
            Some((start, end)) if end > start => {
                (start.clamp(0.0, duration), end.clamp(0.0, duration))
            }
            _ => (0.0, duration),
        }
    }
}

/// Indices into [`Structure::parts`]. The furniture of a piece — intro, outro, ignored zones —
/// has a neutral, recessed colour in every set; only the musical parts take a hue.
pub const INTRO: usize = 0;
pub const PART_A: usize = 1;
pub const PART_A_VARIATION: usize = 2;
pub const PART_B: usize = 3;
pub const PART_C: usize = 4;
pub const PART_D: usize = 5;
pub const OUTRO: usize = 6;
pub const IGNORED: usize = 7;

/// Part colour sets to compare. The orange of the first build read as a warning, so no set uses
/// a red or an amber for a musical part; the warm tones that remain are pale sands or yellow
/// greens. Intro, outro and ignored zones are always neutral and a step behind.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PartPalette {
    Muted,
    Sorbet,
    Mineral,
    Signal,
}

impl PartPalette {
    pub fn all() -> [PartPalette; 4] {
        [
            PartPalette::Muted,
            PartPalette::Sorbet,
            PartPalette::Mineral,
            PartPalette::Signal,
        ]
    }

    pub fn label(self) -> &'static str {
        match self {
            PartPalette::Muted => "Muted",
            PartPalette::Sorbet => "Sorbet",
            PartPalette::Mineral => "Mineral",
            PartPalette::Signal => "Signal",
        }
    }

    pub fn hint(self) -> &'static str {
        match self {
            PartPalette::Muted => "Pastels that stay distinguishable at small sizes (default).",
            PartPalette::Sorbet => "Pastels with more hue: mint, rose, lemon.",
            PartPalette::Mineral => "Pastels turned to stone: sage, khaki, slate, mauve.",
            PartPalette::Signal => "Saturated, for small screens and colour-blind readers.",
        }
    }

    /// Colours in the order Intro, A, A', B, C, D, Outro, Ignored.
    pub fn colours(self) -> [Color32; 8] {
        let rgb = Color32::from_rgb;
        match self {
            PartPalette::Muted => [
                rgb(138, 141, 149),
                rgb(127, 168, 207),
                rgb(169, 198, 224),
                rgb(143, 192, 169),
                rgb(194, 166, 208),
                rgb(217, 191, 138),
                rgb(126, 129, 138),
                rgb(74, 76, 82),
            ],
            PartPalette::Sorbet => [
                rgb(142, 143, 152),
                rgb(134, 180, 224),
                rgb(176, 205, 234),
                rgb(143, 208, 180),
                rgb(211, 168, 196),
                rgb(216, 207, 138),
                rgb(130, 131, 140),
                rgb(74, 76, 82),
            ],
            PartPalette::Mineral => [
                rgb(138, 135, 126),
                rgb(138, 169, 160),
                rgb(178, 200, 191),
                rgb(169, 163, 137),
                rgb(169, 154, 176),
                rgb(143, 162, 180),
                rgb(127, 124, 116),
                rgb(74, 74, 70),
            ],
            PartPalette::Signal => [
                rgb(138, 141, 150),
                rgb(47, 127, 208),
                rgb(98, 196, 240),
                rgb(31, 158, 140),
                rgb(192, 96, 200),
                rgb(143, 190, 42),
                rgb(124, 127, 136),
                rgb(58, 60, 66),
            ],
        }
    }
}

/// Nominal pass lengths before the piece length is taken into account: a four-minute form.
const NOMINAL: [f64; 8] = [11.0, 30.0, 30.0, 24.0, 26.0, 28.0, 12.0, 8.0];

pub fn demo_parts() -> Vec<Part> {
    let names = ["Intro", "A", "A'", "B", "C", "D", "Outro", "Ignored"];
    names
        .iter()
        .zip(PartPalette::Muted.colours())
        .zip(NOMINAL)
        .map(|((name, color), nominal)| Part {
            name: (*name).to_owned(),
            color,
            chords: Vec::new(),
            nominal,
        })
        .collect()
}

/// The chords of one pass of a part: irregular attacks, the last one held to the end of the
/// pass. `seed` only picks the labels, so two occurrences of the same part agree.
fn assign_chords(parts: &mut [Part], seed: u64) {
    const VOCABULARY: [&str; 8] = ["Cmaj7", "Dm7", "G7", "Em7", "A7", "Fmaj7", "Bm7♭5", "E7♭9"];
    let mut rng = Lcg::new(seed ^ 0xc0de);
    for (index, part) in parts.iter_mut().enumerate() {
        part.chords.clear();
        if part.name == "Ignored" {
            continue;
        }
        let mut offset = 0.0;
        let mut step = 0usize;
        while offset < part.nominal - 1.0 {
            // Never on a round grid: 3.4 s, 4.1 s, 6.9 s… a chord falls where the music puts it.
            let length = 3.8 + rng.unit() * 3.4;
            let pick = ((index * 5 + step * 3) + (rng.unit() * 3.0) as usize) % VOCABULARY.len();
            part.chords.push(Chord {
                offset: (offset * 10.0).round() / 10.0,
                label: VOCABULARY[pick].to_owned(),
            });
            offset += length;
            step += 1;
        }
    }
}

/// A plausible hour of jazz: an intro, a chorus form with a variation and a bridge, applause
/// between numbers. Deterministic so screenshots and tests agree.
pub fn demo_structure(duration: f64, seed: u64) -> Structure {
    let mut parts = demo_parts();
    // One pass is measured in seconds, so a short take gets shorter parts: the form still shows
    // A, B, C, D and a variation instead of two long A's.
    let scale = (duration / 260.0).clamp(0.4, 1.0);
    for part in parts.iter_mut() {
        part.nominal *= scale;
    }
    assign_chords(&mut parts, seed);

    let mut occurrences = vec![Occurrence {
        part: INTRO,
        start: 0.0,
    }];
    let mut t = parts[INTRO].nominal;
    let mut step = 0usize;
    // A cycle of the form, played until the piece is nearly out of time, then an outro.
    const CYCLE: [usize; 8] = [
        PART_A,
        PART_A,
        PART_B,
        PART_A,
        PART_C,
        PART_A_VARIATION,
        PART_D,
        PART_A,
    ];
    let outro_len = parts[OUTRO].nominal;
    let ignored_len = parts[IGNORED].nominal;
    while t < duration {
        if step > 0 && step.is_multiple_of(9) {
            // Applause between numbers: a part of type Ignored, still tiling.
            if t + ignored_len + outro_len > duration {
                break;
            }
            occurrences.push(Occurrence {
                part: IGNORED,
                start: t,
            });
            t += ignored_len;
            step += 1;
            continue;
        }
        let part = CYCLE[step % CYCLE.len()];
        let length = parts[part].nominal;
        if t + length + outro_len > duration {
            break;
        }
        occurrences.push(Occurrence { part, start: t });
        t += length;
        step += 1;
    }
    if t < duration - 0.5 {
        occurrences.push(Occurrence {
            part: OUTRO,
            start: t,
        });
    }
    Structure::new(parts, occurrences, duration)
}

/// Two layers: phrases to work on, densely placed; passages hard to transcribe, sparsely.
pub fn demo_layers(structure: &Structure, duration: f64, seed: u64) -> Vec<Layer> {
    let mut rng = Lcg::new(seed ^ 0x5eed);
    let mut phrases = Vec::new();
    let ignored: Vec<usize> = structure
        .occurrences
        .iter()
        .enumerate()
        .filter(|(_, o)| structure.parts[o.part].name == "Ignored")
        .map(|(index, _)| index)
        .collect();
    let mut t = 4.0;
    while t < duration - 2.0 {
        let occurrence = structure.occurrence_at(t);
        let in_ignored = occurrence.is_some_and(|index| ignored.contains(&index));
        if !in_ignored {
            phrases.push((t * 10.0).round() / 10.0);
        }
        t += 6.0 + rng.unit() * 9.0;
    }
    let mut hard = Vec::new();
    let mut t = 20.0;
    while t < duration - 2.0 {
        if structure
            .occurrence_at(t)
            .is_some_and(|index| !ignored.contains(&index))
        {
            hard.push((t * 10.0).round() / 10.0);
        }
        t += 50.0 + rng.unit() * 70.0;
    }
    vec![
        Layer {
            name: "Phrases to work on".to_owned(),
            color: Color32::from_rgb(90, 200, 170),
            marks: phrases,
            visible: true,
        },
        Layer {
            name: "Hard to transcribe".to_owned(),
            color: Color32::from_rgb(230, 120, 110),
            marks: hard,
            visible: true,
        },
    ]
}

struct Lcg {
    state: u64,
}

impl Lcg {
    fn new(seed: u64) -> Self {
        Self {
            state: seed.wrapping_mul(6364136223846793005).wrapping_add(1),
        }
    }

    fn unit(&mut self) -> f64 {
        self.state = self
            .state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (self.state >> 11) as f64 / (1u64 << 53) as f64
    }
}
