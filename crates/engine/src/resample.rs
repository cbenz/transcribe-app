//! Sample-rate conversion through rubato, used when the file rate differs from the device rate.

use anyhow::{Result, anyhow};
use rubato::audioadapter_buffers::direct::SequentialSliceOfVecs;
use rubato::{
    Async, FixedAsync, Resampler, SincInterpolationParameters, SincInterpolationType,
    WindowFunction,
};

use crate::clip::{AudioClip, fit_frames};

/// Resample a clip to `target_rate`. Returns the clip unchanged when the rates already match.
///
/// The output length is the input length scaled by the rate ratio; rubato's own filter delay is
/// trimmed by `process_all`.
pub fn resample_to(clip: &AudioClip, target_rate: u32) -> Result<AudioClip> {
    if clip.sample_rate == target_rate || clip.is_empty() {
        return Ok(clip.clone());
    }
    let source = clip.to_stereo();
    let channels = 2usize;
    let frames = source.frames();
    let ratio = target_rate as f64 / clip.sample_rate as f64;

    let params = SincInterpolationParameters {
        sinc_len: 128,
        f_cutoff: Some(0.95),
        interpolation: SincInterpolationType::Cubic,
        oversampling_factor: 128,
        window: WindowFunction::BlackmanHarris2,
    };
    let mut resampler =
        Async::<f32>::new_sinc(ratio, 1.1, &params, 1024, channels, FixedAsync::Input)
            .map_err(|e| anyhow!("building the resampler: {e}"))?;

    let input = SequentialSliceOfVecs::new(&source.data, channels, frames)
        .map_err(|e| anyhow!("wrapping input for rubato: {e}"))?;
    let wanted = (frames as f64 * ratio).round() as usize;
    // rubato sizes this to include its filter delay; the trimmed length is `wanted`.
    let needed = resampler
        .process_all_needed_output_len(frames)
        .max(wanted + 2);
    let mut output_data = vec![vec![0.0f32; needed]; channels];
    let mut output = SequentialSliceOfVecs::new_mut(&mut output_data, channels, needed)
        .map_err(|e| anyhow!("wrapping output for rubato: {e}"))?;
    let (_frames_in, frames_out) = resampler
        .process_all_into_buffer(&input, &mut output, frames, None)
        .map_err(|e| anyhow!("resampling: {e}"))?;

    for ch in &mut output_data {
        ch.truncate(frames_out);
    }
    let resampled = AudioClip {
        sample_rate: target_rate,
        data: output_data,
    };
    // Guard against a frame or two of drift from rubato's rounding.
    Ok(fit_frames(resampled, wanted))
}
