//! Playback: a cpal output stream in push mode, fed with whole pre-rendered buffers.
//!
//! The audio callback never allocates and never locks: buffers arrive through an mpsc channel
//! and are drained with `try_recv`. That is enough for a bench, and it means switching A/B is a
//! pointer swap rather than a re-render.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{FromSample, SizedSample, StreamConfig};

enum Command {
    SetBuffer(Arc<Vec<f32>>, usize),
    Play,
    Pause,
    Stop,
    Seek(usize),
}

struct Shared {
    position: AtomicUsize,
    total_frames: AtomicUsize,
    playing: AtomicBool,
    finished: AtomicBool,
    looping: AtomicBool,
    channels: usize,
}

#[derive(Clone)]
pub struct PlaybackStats {
    pub position: usize,
    pub total: usize,
    pub playing: bool,
}

pub struct Playback {
    tx: Sender<Command>,
    shared: Arc<Shared>,
    _stream: cpal::Stream,
    pub sample_rate: u32,
    pub channels: usize,
    pub device_name: String,
}

impl Playback {
    /// Open the default output device. Returns an error when there is none (headless machine,
    /// no PulseAudio/PipeWire session), which the UI turns into a banner rather than a crash.
    pub fn open() -> Result<Self, String> {
        let host = cpal::default_host();
        let device = host
            .default_output_device()
            .ok_or_else(|| "no default audio output device".to_string())?;
        let device_name = device
            .description()
            .map(|d| d.to_string())
            .unwrap_or_else(|_| "output device".to_string());
        let supported = device
            .default_output_config()
            .map_err(|e| format!("querying the output configuration: {e}"))?;
        let sample_rate = supported.sample_rate();
        let channels = supported.channels() as usize;
        let sample_format = supported.sample_format();
        let config: StreamConfig = supported.config();

        let (tx, rx) = channel();
        let shared = Arc::new(Shared {
            position: AtomicUsize::new(0),
            total_frames: AtomicUsize::new(0),
            playing: AtomicBool::new(false),
            finished: AtomicBool::new(false),
            looping: AtomicBool::new(false),
            channels,
        });

        let stream = match sample_format {
            cpal::SampleFormat::F32 => build::<f32>(&device, config, shared.clone(), rx)?,
            cpal::SampleFormat::I16 => build::<i16>(&device, config, shared.clone(), rx)?,
            cpal::SampleFormat::U16 => build::<u16>(&device, config, shared.clone(), rx)?,
            cpal::SampleFormat::I32 => build::<i32>(&device, config, shared.clone(), rx)?,
            cpal::SampleFormat::F64 => build::<f64>(&device, config, shared.clone(), rx)?,
            other => return Err(format!("unsupported sample format: {other:?}")),
        };
        stream
            .play()
            .map_err(|e| format!("starting the output stream: {e}"))?;

        Ok(Self {
            tx,
            shared,
            _stream: stream,
            sample_rate,
            channels,
            device_name,
        })
    }

    pub fn set_buffer(&self, buffer: Arc<Vec<f32>>, start_frame: usize) {
        let total = buffer.len() / self.channels.max(1);
        self.shared.total_frames.store(total, Ordering::Relaxed);
        self.shared
            .position
            .store(start_frame.min(total), Ordering::Relaxed);
        self.shared.finished.store(false, Ordering::Relaxed);
        let _ = self.tx.send(Command::SetBuffer(buffer, start_frame));
    }

    pub fn play(&self) {
        self.shared.playing.store(true, Ordering::Relaxed);
        let _ = self.tx.send(Command::Play);
    }

    pub fn pause(&self) {
        self.shared.playing.store(false, Ordering::Relaxed);
        let _ = self.tx.send(Command::Pause);
    }

    pub fn stop(&self) {
        self.shared.playing.store(false, Ordering::Relaxed);
        self.shared.position.store(0, Ordering::Relaxed);
        let _ = self.tx.send(Command::Stop);
    }

    pub fn seek(&self, frame: usize) {
        self.shared.position.store(frame, Ordering::Relaxed);
        self.shared.finished.store(false, Ordering::Relaxed);
        let _ = self.tx.send(Command::Seek(frame));
    }

    /// Loop the current buffer: reaching the end restarts at frame 0 instead of stopping.
    pub fn set_looping(&self, looping: bool) {
        self.shared.looping.store(looping, Ordering::Relaxed);
    }

    pub fn stats(&self) -> PlaybackStats {
        PlaybackStats {
            position: self.shared.position.load(Ordering::Relaxed),
            total: self.shared.total_frames.load(Ordering::Relaxed),
            playing: self.shared.playing.load(Ordering::Relaxed),
        }
    }
}

/// One step of the transport: wrap to the start when looping, stop at the end otherwise.
/// Returns whether a frame is available to copy. Pure so the wrap logic is testable.
fn next_frame(position: &mut usize, total: usize, looping: bool) -> bool {
    if total == 0 {
        return false;
    }
    if *position >= total {
        if !looping {
            return false;
        }
        *position = 0;
    }
    true
}

fn build<T>(
    device: &cpal::Device,
    config: StreamConfig,
    shared: Arc<Shared>,
    rx: Receiver<Command>,
) -> Result<cpal::Stream, String>
where
    T: SizedSample + FromSample<f32>,
{
    let channels = shared.channels.max(1);
    let mut current: Arc<Vec<f32>> = Arc::new(Vec::new());

    let callback = move |data: &mut [T], _info: &cpal::OutputCallbackInfo| {
        // Apply every queued transport command first.
        while let Ok(command) = rx.try_recv() {
            match command {
                Command::SetBuffer(buffer, start) => {
                    let start = start.min(buffer.len() / channels);
                    shared.position.store(start, Ordering::Relaxed);
                    current = buffer;
                }
                Command::Play => shared.playing.store(true, Ordering::Relaxed),
                Command::Pause => shared.playing.store(false, Ordering::Relaxed),
                Command::Stop => {
                    shared.playing.store(false, Ordering::Relaxed);
                    shared.position.store(0, Ordering::Relaxed);
                }
                Command::Seek(frame) => {
                    let total = current.len() / channels;
                    shared.position.store(frame.min(total), Ordering::Relaxed);
                }
            }
        }

        let playing = shared.playing.load(Ordering::Relaxed);
        let looping = shared.looping.load(Ordering::Relaxed);
        let total = current.len() / channels;
        let mut position = shared.position.load(Ordering::Relaxed);
        for frame in data.chunks_mut(channels) {
            if playing && next_frame(&mut position, total, looping) {
                for (ch, out) in frame.iter_mut().enumerate() {
                    *out = T::from_sample(current[position * channels + ch]);
                }
                position += 1;
            } else {
                for out in frame.iter_mut() {
                    *out = T::from_sample(0.0f32);
                }
            }
        }
        shared.position.store(position, Ordering::Relaxed);
        if position >= total && total > 0 && !looping && playing {
            shared.playing.store(false, Ordering::Relaxed);
            shared.finished.store(true, Ordering::Relaxed);
        }
    };

    device
        .build_output_stream(
            config,
            callback,
            |err| eprintln!("audio stream error: {err}"),
            None,
        )
        .map_err(|e| format!("building the output stream: {e}"))
}

#[cfg(test)]
mod tests {
    use super::next_frame;

    #[test]
    fn advancing_stops_at_the_end_without_loop() {
        let mut position = 9;
        assert!(next_frame(&mut position, 10, false));
        position = 10;
        assert!(!next_frame(&mut position, 10, false));
        assert_eq!(position, 10);
    }

    #[test]
    fn advancing_wraps_when_looping() {
        let mut position = 10;
        assert!(next_frame(&mut position, 10, true));
        assert_eq!(position, 0);
    }

    #[test]
    fn an_empty_buffer_has_no_frame() {
        let mut position = 0;
        assert!(!next_frame(&mut position, 0, true));
    }
}
