//! Shared core of the time-stretch bench: decoding, resampling, engines, metrics.
//!
//! The crate deliberately knows nothing about the UI or about playback. Everything here is
//! offline and deterministic, so the same render feeds the bench, the headless report and the
//! numbers quoted in the write-up.

pub mod clip;
pub mod decode;
pub mod engines;
pub mod metrics;
pub mod resample;
pub mod synth;

pub use clip::{AudioClip, fit_frames};
pub use engines::{
    EngineError, Latency, PitchStage, RenderOptions, TimeStretchEngine, available_engines,
    known_engines,
};
pub use metrics::{Metric, MetricVector, RenderMeasurement, measure, measure_render};
