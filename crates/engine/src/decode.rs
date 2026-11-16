//! Decoding through symphonia, into the planar [`AudioClip`] the rest of the crate uses.

use std::fs::File;
use std::path::Path;

use anyhow::{Context, Result, bail};
use symphonia::core::audio::sample::Sample;
use symphonia::core::codecs::audio::AudioDecoderOptions;
use symphonia::core::errors::Error;
use symphonia::core::formats::probe::Hint;
use symphonia::core::formats::{FormatOptions, TrackType};
use symphonia::core::io::MediaSourceStream;
use symphonia::core::meta::MetadataOptions;

use crate::clip::AudioClip;

/// Decode every audio packet of `path` into a planar clip at the file's own rate.
pub fn decode_file(path: &Path) -> Result<AudioClip> {
    let file = File::open(path).with_context(|| format!("opening {}", path.display()))?;
    let mss = MediaSourceStream::new(Box::new(file), Default::default());

    let mut hint = Hint::new();
    if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
        hint.with_extension(ext);
    }

    let mut format = symphonia::default::get_probe()
        .probe(
            &hint,
            mss,
            FormatOptions::default(),
            MetadataOptions::default(),
        )
        .with_context(|| format!("probing {}", path.display()))?;

    let track = format
        .default_track(TrackType::Audio)
        .context("no audio track in file")?;
    let track_id = track.id;
    let codec_params = track
        .codec_params
        .as_ref()
        .context("audio track without codec parameters")?
        .audio()
        .context("track is not audio")?;

    let mut decoder = symphonia::default::get_codecs()
        .make_audio_decoder(codec_params, &AudioDecoderOptions::default())
        .context("building the audio decoder")?;

    let mut sample_rate = 0u32;
    let mut channels = 0usize;
    let mut interleaved: Vec<f32> = Vec::new();

    loop {
        let packet = match format.next_packet() {
            Ok(Some(packet)) => packet,
            // End of stream.
            Ok(None) => break,
            Err(Error::ResetRequired) => bail!("stream reset requested mid-decode; unsupported"),
            Err(Error::IoError(err)) if err.kind() == std::io::ErrorKind::UnexpectedEof => break,
            Err(err) => return Err(err).context("reading the next packet"),
        };
        if packet.track_id != track_id {
            continue;
        }

        match decoder.decode(&packet) {
            Ok(audio_buf) => {
                let spec = audio_buf.spec();
                if sample_rate == 0 {
                    sample_rate = spec.rate();
                    channels = spec.channels().count();
                }
                let start = interleaved.len();
                interleaved.resize(start + audio_buf.samples_interleaved(), f32::MID);
                audio_buf.copy_to_slice_interleaved(&mut interleaved[start..]);
            }
            // A damaged packet is not a reason to lose the whole file.
            Err(Error::DecodeError(_)) => continue,
            Err(Error::IoError(err)) if err.kind() == std::io::ErrorKind::UnexpectedEof => break,
            Err(err) => return Err(err).context("decoding an audio packet"),
        }
    }

    if sample_rate == 0 || channels == 0 {
        bail!("decoder produced no audio");
    }

    let mut clip = AudioClip::from_interleaved(sample_rate, channels, &interleaved);
    clip.sanitize();
    Ok(clip)
}

/// Peak/min/max summary for the file picker.
pub fn describe(clip: &AudioClip) -> String {
    format!(
        "{} Hz, {} ch, {:.2} s, peak {:.2} dBFS",
        clip.sample_rate,
        clip.channels(),
        clip.duration_secs(),
        20.0 * clip.peak().max(1e-9).log10()
    )
}
