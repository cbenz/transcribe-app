//! `timestretch` 0.16 (MIT), pure Rust, driven through its offline `render` helper.

use std::sync::Mutex;

use timestretch::{
    Backend, Parameters, PitchRatio, SessionConfig, TempoRate, render as ts_render,
};

use crate::clip::{AudioClip, fit_frames};
use crate::engines::{EngineError, Latency, PitchStage, RenderOptions, TimeStretchEngine};

#[derive(Default)]
pub struct TimestretchEngine {
    last: Mutex<Option<Latency>>,
}

impl TimeStretchEngine for TimestretchEngine {
    fn name(&self) -> &'static str {
        "timestretch"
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

    /// `timestretch` shifts pitch through the same core, with no formant stage: the crate declares
    /// formant preservation out of scope.
    fn pitch_stage(&self) -> PitchStage {
        PitchStage::Pitch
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

impl TimestretchEngine {
    fn render_pitched(
        &mut self,
        input: &AudioClip,
        speed: f64,
        options: RenderOptions,
    ) -> Result<AudioClip, EngineError> {
        let source = input.to_stereo();
        let channels = source.channels();
        // TempoRate is source time / output time, i.e. exactly our `speed`.
        let tempo = TempoRate::new(speed)
            .map_err(|e| EngineError::Unsupported(format!("tempo {speed}: {e}")))?;
        let parameters = if options.semitones == 0.0 {
            Parameters::keylock(tempo)
        } else {
            let pitch = PitchRatio::from_semitones(options.semitones as f64)
                .map_err(|e| EngineError::Unsupported(format!("pitch: {e}")))?;
            // The crate supports the combination only within `pitch / tempo` in 0.25..=32, and
            // validates it when the session starts.
            Parameters {
                tempo,
                pitch,
                ..Parameters::default()
            }
        };
        let config = SessionConfig {
            source_sample_rate: source.sample_rate,
            output_sample_rate: source.sample_rate,
            channels,
            backend: Backend::Portable,
            parameters,
            ..SessionConfig::default()
        };
        let interleaved = source.interleaved();
        let rendered = ts_render(&interleaved, config)
            .map_err(|e| EngineError::Failed(format!("timestretch render: {e}")))?;
        let expected = ((source.frames() as f64) / speed).round() as usize;
        Ok(fit_frames(
            AudioClip::from_interleaved(source.sample_rate, channels, &rendered.samples),
            expected,
        ))
    }
}
