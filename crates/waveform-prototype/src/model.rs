//! The domain objects the view has to place on screen, in the vocabulary of GLOSSARY.md:
//! Part, Occurrence, Structure, Layer, Mark, Span — plus the Session bits (playhead, selection,
//! loop) that are saved but never undone.
//!
//! Nothing here is stored: the annotations are generated so the layout can be judged against an
//! hour of real audio without annotating an hour by hand. They are demo content, not data.

use egui::Color32;

pub struct Part {
    pub name: String,
    pub color: Color32,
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

pub fn demo_parts() -> Vec<Part> {
    let names = ["Intro", "A", "A'", "B", "C", "D", "Outro", "Ignored"];
    names
        .iter()
        .zip(PartPalette::Muted.colours())
        .map(|(name, color)| Part {
            name: (*name).to_owned(),
            color,
        })
        .collect()
}

/// A plausible hour of jazz: an intro, a chorus form with a variation and a bridge, applause
/// between numbers. Deterministic so screenshots and tests agree.
pub fn demo_structure(duration: f64, seed: u64) -> Structure {
    let parts = demo_parts();
    let mut rng = Lcg::new(seed);
    // Short pieces get shorter sections, so a three-minute take still shows A B C D and an
    // outro instead of two long A's.
    let scale = if duration < 240.0 { 0.55 } else { 1.0 };
    let mut occurrences = vec![Occurrence {
        part: INTRO,
        start: 0.0,
    }];
    let mut t = 11.0 * scale;
    let mut step = 0usize;
    // Reserve the tail for an outro, so the vocabulary has one to show.
    let outro_len = 12.0 * scale;
    while t < duration - outro_len {
        if step % 9 == 8 {
            // Applause between numbers: a part of type Ignored, still tiling.
            occurrences.push(Occurrence {
                part: IGNORED,
                start: t,
            });
            t += 6.0 + rng.unit() * 7.0;
        } else {
            let part = match step % 8 {
                2 => PART_B,
                4 => PART_C,
                5 => PART_A_VARIATION,
                6 => PART_D,
                _ => PART_A,
            };
            occurrences.push(Occurrence { part, start: t });
            let base = if part == PART_B { 24.0 } else { 30.0 };
            t += (base + rng.unit() * 8.0) * scale;
        }
        step += 1;
    }
    let outro_start = t.min((duration - 0.5).max(0.0));
    let previous = occurrences
        .last()
        .map_or(0.0, |occurrence| occurrence.start);
    if outro_start > previous + 0.5 {
        occurrences.push(Occurrence {
            part: OUTRO,
            start: outro_start,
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
