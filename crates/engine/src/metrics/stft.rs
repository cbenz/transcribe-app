//! Short-time Fourier transform shared by every metric. One STFT per signal, one leaf each.

use realfft::RealFftPlanner;
use realfft::RealToComplex;

pub struct StftConfig {
    pub n_fft: usize,
    pub hop: usize,
}

impl Default for StftConfig {
    fn default() -> Self {
        // ~46 ms window at 44.1 kHz, 10.7 ms hop: the configuration the metrics note sizes.
        Self {
            n_fft: 2048,
            hop: 512,
        }
    }
}

pub struct Spectrogram {
    pub sample_rate: u32,
    pub n_fft: usize,
    pub hop: usize,
    /// Power per (frame, bin), `bins = n_fft / 2 + 1`.
    pub power: Vec<Vec<f32>>,
}

impl Spectrogram {
    pub fn bins(&self) -> usize {
        self.n_fft / 2 + 1
    }

    pub fn frames(&self) -> usize {
        self.power.len()
    }

    pub fn frame_rate(&self) -> f64 {
        self.sample_rate as f64 / self.hop as f64
    }

    pub fn frame_time(&self, frame: usize) -> f64 {
        frame as f64 * self.hop as f64 / self.sample_rate as f64
    }

    pub fn log_power(&self, floor_db: f32) -> Vec<Vec<f32>> {
        let floor = 10f32.powf(floor_db / 10.0);
        self.power
            .iter()
            .map(|frame| frame.iter().map(|p| (p.max(floor)).ln()).collect())
            .collect()
    }

    pub fn magnitude(&self) -> Vec<Vec<f32>> {
        self.power
            .iter()
            .map(|frame| frame.iter().map(|p| p.max(0.0).sqrt()).collect())
            .collect()
    }
}

fn hann(n: usize) -> Vec<f32> {
    (0..n)
        .map(|i| {
            let x = std::f32::consts::PI * i as f32 / n as f32;
            x.sin().powi(2)
        })
        .collect()
}

/// Compute a Hann-windowed magnitude-spectrum STFT. Short signals are zero-padded to one frame.
pub fn stft(samples: &[f32], sample_rate: u32, config: &StftConfig) -> Spectrogram {
    let n_fft = config.n_fft;
    let hop = config.hop.max(1);
    let window = hann(n_fft);
    let mut planner = RealFftPlanner::<f32>::new();
    let fft: std::sync::Arc<dyn RealToComplex<f32>> = planner.plan_fft_forward(n_fft);
    let mut input = fft.make_input_vec();
    let mut output = fft.make_output_vec();

    let padded = samples;
    let frames = if padded.len() <= n_fft {
        1
    } else {
        (padded.len() - n_fft) / hop + 1
    };

    let mut power = Vec::with_capacity(frames);
    for frame in 0..frames {
        let start = frame * hop;
        for (i, (slot, w)) in input.iter_mut().zip(window.iter()).enumerate() {
            let sample = padded.get(start + i).copied().unwrap_or(0.0);
            *slot = sample * w;
        }
        fft.process(&mut input, &mut output)
            .expect("realfft buffers have matching sizes");
        power.push(
            output
                .iter()
                .map(|c| c.re * c.re + c.im * c.im)
                .collect::<Vec<f32>>(),
        );
    }

    Spectrogram {
        sample_rate,
        n_fft,
        hop,
        power,
    }
}
