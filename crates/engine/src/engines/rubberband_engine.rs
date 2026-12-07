//! Rubber Band (GPL-2.0-or-later), through the `rubberband` crate — behind the `rubberband`
//! cargo feature, off by default, because it changes the licence of any binary that links it.

use std::sync::Mutex;

use rubberband::{Options, Stretcher};

use crate::clip::{AudioClip, fit_frames};
use crate::engines::{EngineError, Latency, PitchStage, RenderOptions, TimeStretchEngine};

#[derive(Default)]
pub struct RubberBandEngine {
    last: Mutex<Option<Latency>>,
}

const BLOCK: usize = 4096;

impl TimeStretchEngine for RubberBandEngine {
    fn name(&self) -> &'static str {
        "Rubber Band R3"
    }

    fn license(&self) -> &'static str {
        "GPL-2.0-or-later"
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

impl RubberBandEngine {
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
        // R3 real-time: the engine the app would ship, and the only mode that accepts a ratio
        // without a study pass.
        let mut flags = Options::PROCESS_REALTIME | Options::ENGINE_FINER;
        if options.preserve_formants {
            // Rubber Band decides formant behaviour at construction, not per ratio.
            flags |= Options::FORMANT_PRESERVED;
        }
        let mut stretcher = Stretcher::new(
            input.sample_rate,
            channels as u32,
            flags,
            1.0 / speed, // time ratio is a duration ratio
            pitch_scale(options.semitones),
        );
        stretcher.set_max_process_size(BLOCK as u32);
        let latency = Latency {
            input_frames: stretcher.preferred_start_pad(),
            output_frames: stretcher.start_delay(),
        };
        *self.last.lock().unwrap() = Some(latency);

        let mut out: Vec<Vec<f32>> = vec![Vec::new(); channels];
        let mut scratch: Vec<Vec<f32>> = vec![vec![0.0; BLOCK]; channels];

        fn drain(stretcher: &mut Stretcher, out: &mut [Vec<f32>], scratch: &mut [Vec<f32>]) {
            loop {
                match stretcher.available() {
                    Some(n) if n > 0 => {
                        let want = (n as usize).min(scratch[0].len());
                        let mut refs: Vec<&mut [f32]> =
                            scratch.iter_mut().map(|ch| &mut ch[..want]).collect();
                        let got = stretcher.retrieve(&mut refs) as usize;
                        if got == 0 {
                            break;
                        }
                        for (ch, chunk) in out.iter_mut().zip(refs.iter()) {
                            ch.extend_from_slice(&chunk[..got]);
                        }
                    }
                    _ => break,
                }
            }
        }

        let mut start = 0usize;
        while start < input.frames() {
            let end = (start + BLOCK).min(input.frames());
            let block: Vec<&[f32]> = input.data.iter().map(|ch| &ch[start..end]).collect();
            stretcher.process(&block, false);
            drain(&mut stretcher, &mut out, &mut scratch);
            start = end;
        }

        // Flush: feed the final (empty) block marked as final and keep retrieving.
        let empty: Vec<&[f32]> = (0..channels).map(|_| &[][..]).collect();
        stretcher.process(&empty, true);
        drain(&mut stretcher, &mut out, &mut scratch);

        let expected = ((input.frames() as f64) / speed).round() as usize;
        // Rubber Band prepends its start pad; trim it. This is not enough at slow factors (the
        // measured residual is reported as `alignment_correction_ms`), so the bench also aligns
        // by envelope cross-correlation before measuring and playing.
        let pad = latency.input_frames as usize;
        let trimmed: Vec<Vec<f32>> = out
            .into_iter()
            .map(|ch| {
                let end = (pad + expected).min(ch.len());
                if pad < end {
                    ch[pad..end].to_vec()
                } else {
                    Vec::new()
                }
            })
            .collect();
        Ok(fit_frames(
            AudioClip {
                sample_rate: input.sample_rate,
                data: trimmed,
            },
            expected,
        ))
    }
}

/// A semitone shift as the frequency ratio Rubber Band wants.
fn pitch_scale(semitones: f32) -> f64 {
    2f64.powf(semitones as f64 / 12.0)
}
