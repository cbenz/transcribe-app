//! Signalsmith Stretch (MIT), through the `signalsmith-stretch` crate.

use std::sync::Mutex;

use crate::clip::{AudioClip, fit_frames};
use crate::engines::{EngineError, Latency, PitchStage, RenderOptions, TimeStretchEngine};

#[derive(Default)]
pub struct SignalsmithEngine {
    last: Mutex<Option<Latency>>,
}

impl TimeStretchEngine for SignalsmithEngine {
    fn name(&self) -> &'static str {
        "Signalsmith"
    }

    fn license(&self) -> &'static str {
        "MIT"
    }

    fn latency(&self) -> Option<Latency> {
        *self.last.lock().unwrap()
    }

    fn render(&mut self, input: &AudioClip, speed: f64) -> Result<AudioClip, EngineError> {
        self.render_pitched(input, speed, RenderOptions::default())
    }

    fn pitch_stage(&self) -> PitchStage {
        PitchStage::PitchWithFormants
    }

    fn render_with(
        &mut self,
        input: &AudioClip,
        speed: f64,
        options: RenderOptions,
    ) -> Result<AudioClip, EngineError> {
        self.render_pitched(input, speed, options)
    }
}

impl SignalsmithEngine {
    fn render_pitched(
        &mut self,
        input: &AudioClip,
        speed: f64,
        options: RenderOptions,
    ) -> Result<AudioClip, EngineError> {
        let channels = input.channels();
        if channels == 0 {
            return Err(EngineError::Unsupported("empty clip".into()));
        }
        let mut stretch =
            signalsmith_stretch::Stretch::preset_default(channels as u32, input.sample_rate);
        if options.semitones != 0.0 {
            // The stretch ratio stays the input/output length ratio below; the transpose factor
            // only moves the frequency axis.
            stretch.set_transpose_factor_semitones(options.semitones, None);
            // `compensate_pitch` is what holds the spectral envelope while transposing. Without a
            // transposition the call would be a no-op, so it is skipped to keep the plain path
            // byte-identical to the bench's existing numbers.
            stretch.set_formant_factor(1.0, options.preserve_formants);
        }
        let latency = Latency {
            input_frames: stretch.input_latency() as u32,
            output_frames: stretch.output_latency() as u32,
        };
        *self.last.lock().unwrap() = Some(latency);

        let in_frames = input.frames();
        let out_frames = ((in_frames as f64) / speed).round().max(1.0) as usize;
        let interleaved = input.interleaved();
        let mut out = vec![0.0f32; out_frames * channels];
        // `exact` drives the core with the frame counts we ask for; the stretch ratio *is*
        // out_frames / in_frames. It returns false only when it could not fill the buffer.
        let ok = stretch.exact(&interleaved, &mut out);
        if !ok {
            return Err(EngineError::Failed(
                "signalsmith exact() could not fill the requested output".into(),
            ));
        }
        Ok(fit_frames(
            AudioClip::from_interleaved(input.sample_rate, channels, &out),
            out_frames,
        ))
    }
}
