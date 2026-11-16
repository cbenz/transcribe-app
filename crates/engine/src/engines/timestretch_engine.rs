//! `timestretch` 0.16 (MIT), pure Rust, driven through its offline `render` helper.

use std::sync::Mutex;

use timestretch::{Backend, Parameters, SessionConfig, TempoRate, render as ts_render};

use crate::clip::{AudioClip, fit_frames};
use crate::engines::{EngineError, Latency, TimeStretchEngine};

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
        let source = input.to_stereo();
        let channels = source.channels();
        // TempoRate is source time / output time, i.e. exactly our `speed`.
        let tempo = TempoRate::new(speed)
            .map_err(|e| EngineError::Unsupported(format!("tempo {speed}: {e}")))?;
        let config = SessionConfig {
            source_sample_rate: source.sample_rate,
            output_sample_rate: source.sample_rate,
            channels,
            backend: Backend::Portable,
            parameters: Parameters::keylock(tempo),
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
