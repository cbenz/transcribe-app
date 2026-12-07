//! Renders the listening sets for the engine audition in
//! [issue 13](https://github.com/cbenz/transcribe-app/issues/13).
//!
//! Two halves, run separately because they are heard separately:
//!
//! ```sh
//! # stretch: one engine against another at a fixed factor
//! cargo run --release -p engine --features rubberband --example audition_engines -- \
//!   ~/Music/auditions/13-stretch stretch --length 4 \
//!   "…/song.m4a@12" "…/song.m4a@45" "…/song.m4a@100"
//!
//! # pitch: each engine's own pitch stage, with and without formant preservation
//! cargo run --release -p engine --features rubberband --example audition_engines -- \
//!   ~/Music/auditions/13-pitch pitch --length 8 "…/song.m4a@12" "…/song.m4a@100"
//! ```
//!
//! Every excerpt is rendered from the same start sample for every engine, and every file is
//! peak-normalised to −1 dBFS, so a pair differs only in the setting under test. `INDEX.md` groups
//! the files into the pairs to listen for, and prints the pitch error in cents of each transposition.

#[path = "support/wav.rs"]
mod wav;

use std::path::PathBuf;

use anyhow::{Context, bail};
use engine::metrics::warble;
use engine::{
    AudioClip, PitchStage, RenderOptions, TimeStretchEngine, available_engines, decode, synth,
};
use wav::{slugify, write_wav};

/// The v1 set plus Rubber Band, the one the audition decides about. SoundTouch is out: it is not
/// in the v1 set, and its pitch stage is a separate tempo/pitch pair rather than one shift.
const ENGINES: [&str; 3] = ["Signalsmith", "timestretch", "Rubber Band R3"];
const STRETCH_FACTORS: [f64; 3] = [0.5, 0.25, 0.1];
const PITCH_SEMITONES: [f32; 3] = [-3.0, 2.0, 5.0];
/// The tone the pitch error is read on, and its duration.
const PITCH_TONE_HZ: f64 = 220.0;
const PITCH_TONE_S: f64 = 3.0;

struct File {
    name: String,
    what: String,
}

struct Section {
    title: String,
    isolates: String,
    files: Vec<File>,
}

struct Set {
    out: PathBuf,
    number: usize,
    sections: Vec<Section>,
}

impl Set {
    fn add(
        &mut self,
        section: &mut Section,
        slug: &str,
        clip: &AudioClip,
        what: String,
    ) -> anyhow::Result<()> {
        let name = format!("{:02}-{slug}.wav", self.number);
        self.number += 1;
        write_wav(&self.out.join(&name), clip)?;
        section.files.push(File { name, what });
        Ok(())
    }

    fn close(&mut self, section: Section) {
        if !section.files.is_empty() {
            self.sections.push(section);
        }
    }
}

fn main() -> anyhow::Result<()> {
    let mut args = std::env::args().skip(1);
    let Some(out) = args.next() else {
        bail!(
            "usage: audition_engines <out-dir> <stretch|pitch> [--length <s>] [<file>@<start-s> ...]"
        );
    };
    let Some(mode) = args.next() else {
        bail!(
            "usage: audition_engines <out-dir> <stretch|pitch> [--length <s>] [<file>@<start-s> ...]"
        );
    };
    let mut length = 0.0;
    let mut specs = Vec::new();
    let mut rest = args.peekable();
    while let Some(arg) = rest.next() {
        if arg == "--length" {
            length = rest
                .next()
                .context("--length wants a value in seconds")?
                .parse()?;
        } else {
            specs.push(arg);
        }
    }
    if length <= 0.0 {
        length = if mode == "pitch" { 8.0 } else { 4.0 };
    }

    let out = PathBuf::from(out);
    std::fs::create_dir_all(&out).with_context(|| format!("creating {}", out.display()))?;

    let engines: Vec<(&'static str, PitchStage)> = ENGINES
        .iter()
        .filter_map(|name| engine(name).ok().map(|e| (*name, e.pitch_stage())))
        .collect();
    if engines.is_empty() {
        bail!("no engine of {ENGINES:?} is compiled into this build");
    }
    println!(
        "engines: {}",
        engines
            .iter()
            .map(|(name, stage)| format!("{name} ({stage:?})"))
            .collect::<Vec<_>>()
            .join(", ")
    );

    let mut set = Set {
        out,
        number: 1,
        sections: Vec::new(),
    };

    for spec in &specs {
        let (path, start) = parse_spec(spec)?;
        let source = decode::decode_file(&path)?;
        let rate = source.sample_rate;
        let start_frame = (start * rate as f64) as usize;
        let frames = (length * rate as f64) as usize;
        let clip = source.excerpt(start_frame, frames);
        let stem = path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("excerpt");
        let slug = slugify(stem);
        println!("{stem}: {length:.1} s from {start:.1} s");

        let mut reference = Section {
            title: format!("{stem}, {length:.1} s from {start:.1} s, untouched"),
            isolates: "the reference. Compare every render to it; the ear is judging how far it moved, not whether it is pretty.".to_string(),
            files: Vec::new(),
        };
        set.add(
            &mut reference,
            &format!("{slug}-source"),
            &clip,
            format!("{stem}, untouched, 1.0x"),
        )?;
        set.close(reference);

        if mode == "stretch" {
            stretch_sections(&mut set, &engines, &slug, &clip, stem, start)?;
        } else if mode == "pitch" {
            pitch_sections(&mut set, &engines, &slug, &clip, stem, start)?;
        } else {
            bail!("unknown mode {mode}: want `stretch` or `pitch`");
        }
    }

    let pitch_table = if mode == "pitch" {
        Some(pitch_accuracy(&engines)?)
    } else {
        None
    };

    let index = set.out.join("INDEX.md");
    std::fs::write(
        &index,
        index_sheet(&mode, &set.sections, pitch_table.as_deref()),
    )?;
    println!(
        "\n{} files in {}\nindex: {}",
        set.number - 1,
        set.out.display(),
        index.display()
    );
    Ok(())
}

fn parse_spec(spec: &str) -> anyhow::Result<(PathBuf, f64)> {
    match spec.rsplit_once('@') {
        Some((path, start)) => Ok((PathBuf::from(path), start.parse()?)),
        None => Ok((PathBuf::from(spec), 8.0)),
    }
}

fn engine(name: &str) -> anyhow::Result<Box<dyn TimeStretchEngine>> {
    available_engines()
        .into_iter()
        .find(|engine| engine.name() == name)
        .with_context(|| format!("{name} is not compiled into this build"))
}

fn render(
    name: &str,
    clip: &AudioClip,
    speed: f64,
    options: RenderOptions,
) -> anyhow::Result<AudioClip> {
    let mut engine = engine(name)?;
    engine
        .render_with(clip, speed, options)
        .map_err(|e| anyhow::anyhow!("{name} at {speed}x with {options:?}: {e}"))
}

fn stretch_sections(
    set: &mut Set,
    engines: &[(&'static str, PitchStage)],
    slug: &str,
    clip: &AudioClip,
    stem: &str,
    start: f64,
) -> anyhow::Result<()> {
    for speed in STRETCH_FACTORS {
        let mut section = Section {
            title: format!("{speed}x — {stem}, from {start:.1} s"),
            isolates: "the engine, at a fixed factor and excerpt. Listen for attack clarity first (the artefact the ear found at 0.1x), then bass wobble, then graininess.".to_string(),
            files: Vec::new(),
        };
        for (name, _) in engines {
            let rendered = render(name, clip, speed, RenderOptions::default())?;
            let file_slug = format!("{slug}-{}-{speed}x", slugify(name));
            set.add(
                &mut section,
                &file_slug,
                &rendered,
                format!("{name} at {speed}x"),
            )?;
        }
        set.close(section);
    }
    Ok(())
}

fn pitch_sections(
    set: &mut Set,
    engines: &[(&'static str, PitchStage)],
    slug: &str,
    clip: &AudioClip,
    stem: &str,
    start: f64,
) -> anyhow::Result<()> {
    for semitones in PITCH_SEMITONES {
        let mut section = Section {
            title: format!("{semitones:+} semitones at 1.0x — {stem}, from {start:.1} s"),
            isolates: "the engine's pitch stage. Formants following the shift sound like a tape sped up; formants held sound like a piano transposed. Only the engines with a formant stage have a held variant.".to_string(),
            files: Vec::new(),
        };
        for (name, stage) in engines {
            let rendered = render(name, clip, 1.0, RenderOptions::pitch(semitones, false))?;
            let file_slug = format!("{slug}-{}-sm-{}", slugify(name), semitag(semitones));
            let formant = if *stage == PitchStage::PitchWithFormants {
                "engine default formants"
            } else {
                "no formant stage: this is its only file"
            };
            set.add(
                &mut section,
                &file_slug,
                &rendered,
                format!("{name}, {semitones:+} semitones, {formant}"),
            )?;
            if *stage == PitchStage::PitchWithFormants {
                let held = render(name, clip, 1.0, RenderOptions::pitch(semitones, true))?;
                let file_slug = format!(
                    "{slug}-{}-sm-{}-formants-held",
                    slugify(name),
                    semitag(semitones)
                );
                set.add(
                    &mut section,
                    &file_slug,
                    &held,
                    format!("{name}, {semitones:+} semitones, formants held"),
                )?;
            }
        }
        set.close(section);
    }

    // The toggle with nothing to compensate: if these two sound the same, the formant setting is
    // a property of the pitch stage and not of the stretch.
    let mut inert = Section {
        title: format!("The formant toggle with no transposition — {stem}, from {start:.1} s"),
        isolates: "that formant preservation is inert without a pitch shift. If these two differ, the assumption in the ticket is wrong and every transposed pair below needs re-reading.".to_string(),
        files: Vec::new(),
    };
    for (name, stage) in engines {
        if *stage != PitchStage::PitchWithFormants {
            continue;
        }
        for held in [false, true] {
            let rendered = render(name, clip, 1.0, RenderOptions::pitch(0.0, held))?;
            let file_slug = format!(
                "{slug}-{}-sm-0{}",
                slugify(name),
                if held { "-formants-held" } else { "" }
            );
            set.add(
                &mut inert,
                &file_slug,
                &rendered,
                format!(
                    "{name}, no transposition, formants {}",
                    if held { "held" } else { "default" }
                ),
            )?;
        }
    }
    set.close(inert);
    Ok(())
}

/// Static pitch error in cents, per engine and semitone, on a steady tone. The warble module
/// already knows how to read a partial's frequency against a nominal; transposition only changes
/// which nominal.
fn pitch_accuracy(engines: &[(&'static str, PitchStage)]) -> anyhow::Result<String> {
    let mut row = String::from(
        "\n## Pitch accuracy on a steady tone\n\nMeasured, not listened to: the static error of a \
         220 Hz tone against its nominal frequency after the shift.\n\n| engine | +0 | −3 | +2 | +5 |\n|---|---|---|---|---|\n",
    );
    for (name, _) in engines {
        row.push_str(&format!("| {name} |"));
        for semitones in [0.0, -3.0, 2.0, 5.0] {
            let tone = synth::sine(PITCH_TONE_HZ, 44_100, PITCH_TONE_S, 0.4);
            let rendered = render(name, &tone, 1.0, RenderOptions::pitch(semitones, false))?;
            let mut trackable = rendered.clone();
            trackable.normalize_peak(0.5);
            let expected = PITCH_TONE_HZ * 2f64.powf(semitones as f64 / 12.0);
            let stats = warble::warble_stats(
                &warble::track_f0(&trackable.mono(), trackable.sample_rate),
                Some(expected),
            );
            // The estimator has a bias of its own on a low partial. Subtract it by tracking an
            // ideal tone at the same frequency, so the number is the engine's error.
            let ideal = synth::sine(expected, trackable.sample_rate, PITCH_TONE_S, 0.4);
            let bias = warble::warble_stats(
                &warble::track_f0(&ideal.mono(), ideal.sample_rate),
                Some(expected),
            );
            row.push_str(&format!(
                " {:.1} |",
                stats.static_error_cents - bias.static_error_cents
            ));
        }
        row.push('\n');
    }
    Ok(row)
}

fn semitag(semitones: f32) -> String {
    if semitones < 0.0 {
        format!("m{:.0}", semitones.abs())
    } else {
        format!("p{:.0}", semitones)
    }
}

fn index_sheet(mode: &str, sections: &[Section], pitch_table: Option<&str>) -> String {
    let mut sheet = format!(
        "# Listening set — engine audition ({mode})\n\n\
         For [issue 13](https://github.com/cbenz/transcribe-app/issues/13). Every file is 24-bit PCM \
         at the source rate, peak-normalised to −1 dBFS so a pair differs only in the setting under \
         test. Headphones, one section at a time; each section says what it isolates.\n\n\
         The measurement side of this engine is already in `crates/stretch-bench/BENCH-REPORT.md`. Nothing here should be \
         read as a number: the point is the verdict, and the numbers are what the verdict corrects.\n"
    );
    if let Some(table) = pitch_table {
        sheet.push_str(table);
    }
    sheet.push('\n');
    for section in sections {
        sheet.push_str(&format!(
            "## {}\n\n*Isolates:* {}\n\n| file | what |\n|---|---|\n",
            section.title, section.isolates
        ));
        for file in &section.files {
            sheet.push_str(&format!("| `{}` | {} |\n", file.name, file.what));
        }
        sheet.push('\n');
    }
    sheet
}
