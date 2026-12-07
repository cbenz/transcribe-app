//! One implementation per candidate engine, behind a single offline-render trait.
//!
//! The bench renders a whole excerpt per (engine, factor) and plays the result; every engine is
//! therefore driven in its natural push/pull shape, but the timing we report is the engine's own
//! rendering cost, not the audio callback's.

use std::fmt;

use crate::clip::AudioClip;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Latency {
    /// Frames of input delay, as reported by the engine.
    pub input_frames: u32,
    /// Frames of output delay, as reported by the engine.
    pub output_frames: u32,
}

impl Latency {
    /// Input latency plus `speed_inverse` times output latency, in frames, i.e. the delay to
    /// compensate at speed 1/speed.
    pub fn total_frames(&self, speed: f64) -> f64 {
        self.input_frames as f64 + self.output_frames as f64 / speed
    }
}

#[derive(Debug)]
pub enum EngineError {
    Unsupported(String),
    Failed(String),
}

impl fmt::Display for EngineError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            EngineError::Unsupported(message) => write!(f, "unsupported: {message}"),
            EngineError::Failed(message) => write!(f, "failed: {message}"),
        }
    }
}

impl std::error::Error for EngineError {}

/// What an engine can do about pitch, beside the stretch.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PitchStage {
    /// No pitch stage of its own: transposition is the host's problem.
    None,
    /// Shifts pitch, with no control over the spectral envelope.
    Pitch,
    /// Shifts pitch and can hold the envelope where it was.
    PitchWithFormants,
}

/// The engine's own pitch stage, and whether the formant envelope follows it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RenderOptions {
    /// Pitch shift in semitones, applied by the engine's own stage. 0.0 leaves it alone.
    pub semitones: f32,
    /// Ask the engine to hold the spectral envelope while transposing, so a piano reads as a
    /// piano transposed rather than a tape sped up. Inert without a transposition, and ignored by
    /// engines whose [`PitchStage`] has no formant control.
    pub preserve_formants: bool,
}

impl Default for RenderOptions {
    fn default() -> Self {
        Self {
            semitones: 0.0,
            preserve_formants: false,
        }
    }
}

impl RenderOptions {
    pub fn pitch(semitones: f32, preserve_formants: bool) -> Self {
        Self {
            semitones,
            preserve_formants,
        }
    }

    /// Nothing asked of the pitch stage: `render` and `render_with` are the same render.
    pub fn is_plain(&self) -> bool {
        self.semitones == 0.0 && !self.preserve_formants
    }
}

/// A time-stretch engine. `speed` is a playback-speed multiplier: 1.0 leaves the excerpt untouched,
/// 0.5 makes it twice as long, 0.1 ten times as long.
pub trait TimeStretchEngine: Send + Sync {
    fn name(&self) -> &'static str;
    fn license(&self) -> &'static str;
    /// Reported algorithmic latency, when the binding exposes it.
    fn latency(&self) -> Option<Latency>;
    fn render(&mut self, input: &AudioClip, speed: f64) -> Result<AudioClip, EngineError>;

    /// What this engine can do about pitch, beside the stretch.
    fn pitch_stage(&self) -> PitchStage {
        PitchStage::None
    }

    /// Render with the engine's own pitch stage engaged. The plain case delegates to `render`.
    fn render_with(
        &mut self,
        input: &AudioClip,
        speed: f64,
        options: RenderOptions,
    ) -> Result<AudioClip, EngineError> {
        if options.is_plain() {
            self.render(input, speed)
        } else {
            Err(EngineError::Unsupported(format!(
                "{} has no pitch stage",
                self.name()
            )))
        }
    }
}

/// Every engine compiled into this build, in the order the bench shows them.
pub fn available_engines() -> Vec<Box<dyn TimeStretchEngine>> {
    #[allow(unused_mut)]
    let mut engines: Vec<Box<dyn TimeStretchEngine>> = Vec::new();

    #[cfg(feature = "signalsmith")]
    engines.push(Box::new(signalsmith::SignalsmithEngine::default()));

    #[cfg(feature = "rubberband")]
    engines.push(Box::new(rubberband_engine::RubberBandEngine::default()));

    #[cfg(feature = "soundtouch")]
    engines.push(Box::new(soundtouch_engine::SoundTouchEngine::default()));

    #[cfg(feature = "timestretch")]
    engines.push(Box::new(timestretch_engine::TimestretchEngine::default()));

    engines
}

/// Names of every engine crate known to the bench, compiled in or not, for the README and the
/// report's licence table.
pub fn known_engines() -> &'static [(&'static str, &'static str, &'static str)] {
    &[
        ("Signalsmith", "signalsmith-stretch 0.1.3", "MIT"),
        ("Rubber Band R3", "rubberband 0.1.5", "GPL-2.0-or-later"),
        ("SoundTouch", "soundtouch 0.5.4", "LGPL-2.1"),
        ("timestretch", "timestretch 0.16.0", "MIT"),
    ]
}

#[cfg(feature = "rubberband")]
pub mod rubberband_engine;
#[cfg(feature = "signalsmith")]
pub mod signalsmith;
#[cfg(feature = "soundtouch")]
pub mod soundtouch_engine;
#[cfg(feature = "timestretch")]
pub mod timestretch_engine;
