//! Planar audio clip shared by the decoder, the resampler, the engines and the metrics.

#[derive(Clone, Debug, Default)]
pub struct AudioClip {
    pub sample_rate: u32,
    /// One `Vec` per channel, all the same length.
    pub data: Vec<Vec<f32>>,
}

impl AudioClip {
    pub fn new(sample_rate: u32, channels: usize, frames: usize) -> Self {
        Self {
            sample_rate,
            data: vec![vec![0.0; frames]; channels],
        }
    }

    pub fn from_interleaved(sample_rate: u32, channels: usize, samples: &[f32]) -> Self {
        let channels = channels.max(1);
        let frames = samples.len() / channels;
        let mut data = vec![Vec::with_capacity(frames); channels];
        for frame in 0..frames {
            for (ch, out) in data.iter_mut().enumerate() {
                out.push(samples[frame * channels + ch]);
            }
        }
        Self { sample_rate, data }
    }

    pub fn channels(&self) -> usize {
        self.data.len()
    }

    pub fn frames(&self) -> usize {
        self.data.first().map_or(0, Vec::len)
    }

    pub fn duration_secs(&self) -> f64 {
        self.frames() as f64 / self.sample_rate.max(1) as f64
    }

    pub fn is_empty(&self) -> bool {
        self.frames() == 0 || self.channels() == 0
    }

    pub fn interleaved(&self) -> Vec<f32> {
        let channels = self.channels();
        let mut out = Vec::with_capacity(self.frames() * channels);
        for frame in 0..self.frames() {
            for ch in 0..channels {
                out.push(self.data[ch][frame]);
            }
        }
        out
    }

    pub fn mono(&self) -> Vec<f32> {
        let channels = self.channels();
        if channels == 0 {
            return Vec::new();
        }
        if channels == 1 {
            return self.data[0].clone();
        }
        let scale = 1.0 / channels as f32;
        (0..self.frames())
            .map(|frame| self.data.iter().map(|ch| ch[frame]).sum::<f32>() * scale)
            .collect()
    }

    /// Duplicate mono to stereo, downmix more than two channels, leave stereo alone.
    pub fn to_stereo(&self) -> Self {
        match self.channels() {
            0 => Self::new(self.sample_rate, 2, 0),
            1 => Self {
                sample_rate: self.sample_rate,
                data: vec![self.data[0].clone(), self.data[0].clone()],
            },
            2 => self.clone(),
            _ => {
                let mono = self.mono();
                Self {
                    sample_rate: self.sample_rate,
                    data: vec![mono.clone(), mono],
                }
            }
        }
    }

    /// Prepare a clip for playback on a device with `device_channels` channels.
    pub fn for_device(&self, device_channels: usize) -> Self {
        let device_channels = device_channels.max(1);
        match device_channels {
            1 => Self {
                sample_rate: self.sample_rate,
                data: vec![self.mono()],
            },
            2 => self.to_stereo(),
            n => {
                let stereo = self.to_stereo();
                let mut data = Vec::with_capacity(n);
                data.push(stereo.data[0].clone());
                data.push(stereo.data[1].clone());
                for _ in 2..n {
                    data.push(vec![0.0; stereo.frames()]);
                }
                Self {
                    sample_rate: self.sample_rate,
                    data,
                }
            }
        }
    }

    /// Copy `frames` frames starting at `start_frame`, clamped to the clip.
    pub fn excerpt(&self, start_frame: usize, frames: usize) -> Self {
        let total = self.frames();
        let start = start_frame.min(total);
        let end = start.saturating_add(frames).min(total);
        Self {
            sample_rate: self.sample_rate,
            data: self.data.iter().map(|ch| ch[start..end].to_vec()).collect(),
        }
    }

    /// Replace non-finite samples by zero; decoders occasionally emit them.
    pub fn sanitize(&mut self) {
        for ch in &mut self.data {
            for sample in ch.iter_mut() {
                if !sample.is_finite() {
                    *sample = 0.0;
                }
            }
        }
    }

    pub fn peak(&self) -> f32 {
        self.data
            .iter()
            .flat_map(|ch| ch.iter())
            .fold(0.0f32, |acc, s| acc.max(s.abs()))
    }

    pub fn rms(&self) -> f32 {
        let n = self.frames() * self.channels();
        if n == 0 {
            return 0.0;
        }
        let sum: f64 = self
            .data
            .iter()
            .flat_map(|ch| ch.iter())
            .map(|s| (*s as f64) * (*s as f64))
            .sum();
        (sum / n as f64).sqrt() as f32
    }

    /// Scale so the loudest sample sits at `target`. No-op on digital silence.
    pub fn normalize_peak(&mut self, target: f32) {
        let peak = self.peak();
        if peak > 1e-9 {
            let gain = target / peak;
            for ch in &mut self.data {
                for sample in ch.iter_mut() {
                    *sample *= gain;
                }
            }
        }
    }
}

/// Truncate or zero-pad a clip to exactly `frames` frames.
pub fn fit_frames(mut clip: AudioClip, frames: usize) -> AudioClip {
    for ch in &mut clip.data {
        ch.resize(frames, 0.0);
        ch.truncate(frames);
    }
    clip
}
