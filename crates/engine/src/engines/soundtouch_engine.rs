//! SoundTouch 2.3.3 (LGPL-2.1), through the `soundtouch` crate.

use std::sync::Mutex;

use soundtouch::{Setting, SoundTouch};

use crate::clip::{AudioClip, fit_frames};
use crate::engines::{EngineError, Latency, TimeStretchEngine};

#[derive(Default)]
pub struct SoundTouchEngine {
    last: Mutex<Option<Latency>>,
}

const BLOCK: usize = 4096;

impl TimeStretchEngine for SoundTouchEngine {
    fn name(&self) -> &'static str {
        "SoundTouch"
    }

    fn license(&self) -> &'static str {
        "LGPL-2.1"
    }

    fn latency(&self) -> Option<Latency> {
        // The vendor documents "max ~100 ms" but the API does not expose it.
        *self.last.lock().unwrap()
    }

    fn render(&mut self, input: &AudioClip, speed: f64) -> Result<AudioClip, EngineError> {
        let source = input.to_stereo();
        let channels = source.channels();
        let mut st = SoundTouch::new();
        st.set_channels(channels as u32)
            .set_sample_rate(source.sample_rate)
            // tempo is a playback-rate multiplier, like our `speed`.
            .set_tempo(speed)
            .set_setting(Setting::UseQuickseek, 1);

        let mut scratch = vec![0.0f32; BLOCK * channels];
        let mut out: Vec<f32> = Vec::new();
        let interleaved = source.interleaved();

        let drain = |st: &mut SoundTouch, out: &mut Vec<f32>, scratch: &mut [f32]| loop {
            let got = st.receive_samples(scratch, BLOCK);
            if got == 0 {
                break;
            }
            out.extend_from_slice(&scratch[..got * channels]);
        };

        for chunk in interleaved.chunks(BLOCK * channels) {
            let frames = chunk.len() / channels;
            st.put_samples(chunk, frames);
            drain(&mut st, &mut out, &mut scratch);
        }
        // SoundTouch's flush injects the tail still inside its window buffers.
        st.flush();
        drain(&mut st, &mut out, &mut scratch);

        let expected = ((source.frames() as f64) / speed).round() as usize;
        Ok(fit_frames(
            AudioClip::from_interleaved(source.sample_rate, channels, &out),
            expected,
        ))
    }
}
