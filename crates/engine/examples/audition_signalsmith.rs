//! Writes the listening set for the ear check in
//! [issue 31](https://github.com/cbenz/transcribe-app/issues/31): is Signalsmith's bass wobble at
//! `0.1x` audible at all?
//!
//! ```sh
//! cargo run --release -p engine --example audition_signalsmith -- .auditions/31-wobble \
//!   "/home/cbenz/Music/.../song.m4a@12" "/home/cbenz/Music/.../other.ogg@20"
//! ```
//!
//! Each `path@start` spec contributes an 8 s excerpt at `start` seconds (default 8 s), rendered at
//! `0.5x` and twice at `0.1x`, beside the untouched source. The steady tones the warble measure
//! names are always included. Every file is peak-normalised to -1 dBFS so the ear compares timbre,
//! not gain, and INDEX.md says what each file is and what to listen for.
//!
//! Writes 24-bit PCM WAV by hand: the tree has no WAV writer and this is not worth a dependency.

use std::path::{Path, PathBuf};

#[path = "support/wav.rs"]
mod wav;

use anyhow::{Context, bail};
use engine::metrics::warble;
use wav::{slugify, write_wav};
use engine::{AudioClip, TimeStretchEngine, available_engines, decode, synth};

const ENGINE: &str = "Signalsmith";
const EXCERPT_S: f64 = 8.0;

/// One written file, for the index sheet.
struct Entry {
    file: String,
    what: String,
    listen: String,
}

fn main() -> anyhow::Result<()> {
    let mut args = std::env::args().skip(1);
    let Some(out) = args.next() else {
        bail!("usage: audition_signalsmith <out-dir> [<file>@<start-s> ...]");
    };
    let out = PathBuf::from(out);
    std::fs::create_dir_all(&out).with_context(|| format!("creating {}", out.display()))?;
    let specs: Vec<String> = args.collect();

    let mut entries = Vec::new();
    let mut number = 1;

    // The tones the warble measure names. 110 Hz is where it reports the deepest wobble
    // (76 cents at 3.6 Hz at 0.1x), so it is the claim under test.
    for (freq, label) in [(110.0, "110hz"), (220.0, "220hz")] {
        let tone = synth::sine(freq, 44_100, 10.0, 0.5);
        write(
            &mut entries,
            &mut number,
            &out,
            &format!("tone-{label}-source"),
            &tone,
            format!("{freq:.0} Hz steady tone, 10 s, untouched"),
            "the reference: a steady pitch, no movement.",
        )?;
        render(
            &mut entries,
            &mut number,
            &out,
            &format!("tone-{label}"),
            &tone,
            0.5,
            Some(freq),
        )?;
        render(
            &mut entries,
            &mut number,
            &out,
            &format!("tone-{label}"),
            &tone,
            0.1,
            Some(freq),
        )?;
    }

    for spec in &specs {
        let (path, start) = match spec.rsplit_once('@') {
            Some((path, start)) => (PathBuf::from(path), start.parse::<f64>()?),
            None => (PathBuf::from(spec), EXCERPT_S),
        };
        let source = decode::decode_file(&path)?;
        let start_frame = (start * source.sample_rate as f64) as usize;
        let frames = (EXCERPT_S * source.sample_rate as f64) as usize;
        let clip = source.excerpt(start_frame, frames);
        let stem = path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("excerpt");
        let slug = slugify(stem);

        write(
            &mut entries,
            &mut number,
            &out,
            &format!("{slug}-source"),
            &clip,
            format!("{stem}, {EXCERPT_S:.0} s from {start:.1} s, untouched"),
            "the reference: what the passage sounds like at speed.",
        )?;
        render(&mut entries, &mut number, &out, &slug, &clip, 0.5, None)?;
        render(&mut entries, &mut number, &out, &slug, &clip, 0.1, None)?;
        // A second 0.1x render through a fresh instance: Signalsmith seeds a PRNG per instance and
        // randomises per-bin time factors past a 2x stretch, so two playbacks are two draws.
        let mut engine = engine_named(ENGINE)?;
        let second = engine.render(&clip, 0.1)?;
        let file = format!("{:02}-{slug}-{ENGINE}-0.1x-b", number);
        number += 1;
        write_wav(&out.join(format!("{file}.wav")), &second)?;
        entries.push(Entry {
            file: format!("{file}.wav"),
            what: format!("{stem}, same excerpt, {ENGINE} at 0.1x, a second render"),
            listen: "same as the first 0.1x render of this excerpt, or audibly different?"
                .to_string(),
        });
    }

    let index = out.join("INDEX.md");
    std::fs::write(&index, index_sheet(&entries))?;
    println!(
        "{} files in {}\nindex: {}",
        entries.len(),
        out.display(),
        index.display()
    );
    Ok(())
}

fn engine_named(name: &str) -> anyhow::Result<Box<dyn TimeStretchEngine>> {
    available_engines()
        .into_iter()
        .find(|engine| engine.name() == name)
        .with_context(|| format!("{name} is not compiled into this build"))
}

fn render(
    entries: &mut Vec<Entry>,
    number: &mut usize,
    out: &Path,
    slug: &str,
    clip: &AudioClip,
    speed: f64,
    tone_hz: Option<f64>,
) -> anyhow::Result<()> {
    let mut engine = engine_named(ENGINE)?;
    let rendered = engine.render(clip, speed)?;
    // What the bench's warble measure claims about this very file, so the ear check has a number
    // to confirm or contradict. Same recipe as the tone battery: track the strongest partial of
    // the peak-normalised render, report the AC part of its F0 track in cents.
    let claim = tone_hz.map(|hz| {
        let mut trackable = rendered.clone();
        trackable.normalize_peak(0.5);
        let stats = warble::warble_stats(
            &warble::track_f0(&trackable.mono(), trackable.sample_rate),
            Some(hz),
        );
        format!(
            " — the measure claims warble RMS {:.0} c, p95 {:.0} c at {:.1} Hz, coverage {:.2}",
            stats.rms_cents, stats.p95_cents, stats.peak_hz, stats.coverage
        )
    });
    let file = format!("{:02}-{slug}-{ENGINE}-{speed}x", *number);
    *number += 1;
    write_wav(&out.join(format!("{file}.wav")), &rendered)?;
    let (what, listen) = if speed == 0.1 {
        (
            format!("{ENGINE} at 0.1x{}", claim.clone().unwrap_or_default()),
            "wobble? a slow, deep movement of the pitch, most obvious on a held bass note or a long tone.",
        )
    } else {
        (
            format!("{ENGINE} at 0.5x{}", claim.clone().unwrap_or_default()),
            "the control: 0.5x is where the bench's wobble numbers are still small.",
        )
    };
    entries.push(Entry {
        file: format!("{file}.wav"),
        what,
        listen: listen.to_string(),
    });
    Ok(())
}

fn write(
    entries: &mut Vec<Entry>,
    number: &mut usize,
    out: &Path,
    slug: &str,
    clip: &AudioClip,
    what: String,
    listen: &str,
) -> anyhow::Result<()> {
    let file = format!("{:02}-{slug}", *number);
    *number += 1;
    write_wav(&out.join(format!("{file}.wav")), clip)?;
    entries.push(Entry {
        file: format!("{file}.wav"),
        what,
        listen: listen.to_string(),
    });
    Ok(())
}

fn index_sheet(entries: &[Entry]) -> String {
    let mut sheet = String::from(
        "# Listening set — is Signalsmith's wobble audible at 0.1x?\n\n\
         For [issue 31](https://github.com/cbenz/transcribe-app/issues/31). Every file is \
         peak-normalised to -1 dBFS so the comparison is timbre, not gain. Headphones, in order; \
         each file is preceded by its untouched source.\n\n\
         Three questions to answer afterwards:\n\n\
         1. On the 110 Hz and 220 Hz tones: is there a slow pitch wobble at 0.1x? How deep?\n\
         2. On the piano excerpts: does the bass wobble, or is anything else bothersome at 0.1x?\n\
         3. The two 0.1x renders of each excerpt: do they sound the same?\n\n\
         | # | file | what | what to listen for |\n|---|---|---|---|\n",
    );
    for (n, entry) in entries.iter().enumerate() {
        sheet.push_str(&format!(
            "| {} | `{}` | {} | {} |\n",
            n + 1,
            entry.file,
            entry.what,
            entry.listen
        ));
    }
    sheet
}
