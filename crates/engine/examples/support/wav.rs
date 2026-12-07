//! WAV writing for the audition examples: no dependency, 24-bit PCM, peak-normalised.
//!
//! Shared by `audition_signalsmith` and `audition_engines` through `#[path]`, so it lives in a
//! subdirectory with no `main.rs` and is not itself built as an example.

use std::path::Path;

use anyhow::Context;
use engine::AudioClip;

/// -1 dBFS, applied to every file so the ear compares timbre, not gain.
const TARGET_PEAK: f32 = 0.891;

/// Peak-normalise to -1 dBFS and write a 24-bit PCM WAV at the clip's own rate.
pub fn write_wav(path: &Path, clip: &AudioClip) -> anyhow::Result<()> {
    let mut clip = clip.clone();
    if clip.peak() > 1e-6 {
        clip.normalize_peak(TARGET_PEAK);
    }
    let channels = clip.channels().clamp(1, 2) as u16;
    let frames = clip.frames();
    let rate = clip.sample_rate;
    let bytes_per_sample = 3u16;
    let block_align = channels * bytes_per_sample;
    let data_len = frames as u32 * block_align as u32;

    let mut bytes: Vec<u8> = Vec::with_capacity(44 + data_len as usize);
    bytes.extend_from_slice(b"RIFF");
    bytes.extend_from_slice(&(36 + data_len).to_le_bytes());
    bytes.extend_from_slice(b"WAVEfmt ");
    bytes.extend_from_slice(&16u32.to_le_bytes());
    bytes.extend_from_slice(&1u16.to_le_bytes()); // PCM
    bytes.extend_from_slice(&channels.to_le_bytes());
    bytes.extend_from_slice(&rate.to_le_bytes());
    bytes.extend_from_slice(&(rate * block_align as u32).to_le_bytes());
    bytes.extend_from_slice(&block_align.to_le_bytes());
    bytes.extend_from_slice(&(bytes_per_sample * 8).to_le_bytes());
    bytes.extend_from_slice(b"data");
    bytes.extend_from_slice(&data_len.to_le_bytes());

    for frame in 0..frames {
        for ch in 0..channels as usize {
            let sample = clip
                .data
                .get(ch)
                .and_then(|channel| channel.get(frame))
                .copied()
                .unwrap_or(0.0)
                .clamp(-1.0, 1.0);
            let le = ((sample * 8_388_607.0).round() as i32).to_le_bytes();
            bytes.extend_from_slice(&le[..3]);
        }
    }

    std::fs::write(path, bytes).with_context(|| format!("writing {}", path.display()))?;
    Ok(())
}

/// A filename-safe slug of an excerpt name.
pub fn slugify(name: &str) -> String {
    let mut slug = String::new();
    let mut last_dash = true;
    for ch in name.chars() {
        if ch.is_ascii_alphanumeric() {
            slug.push(ch.to_ascii_lowercase());
            last_dash = false;
        } else if !last_dash {
            slug.push('-');
            last_dash = true;
        }
    }
    slug.trim_matches('-').chars().take(40).collect()
}
