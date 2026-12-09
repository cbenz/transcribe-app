//! Throwaway spike for [#14]: the multi-line waveform of the #7 prototype, drawn with
//! GPUI and `gpui-kit` instead of egui.
//!
//! The point is not the code, it is the comparison: the same screen, written the way a GPUI
//! author would write it, measured against the egui prototype it sits next to in this workspace.
//! `layout.rs`, `model.rs` and `peaks.rs` are included from `crates/waveform-prototype` rather
//! than copied, so that the domain is provably shared and only the UI differs.
//!
//! ```sh
//! cargo run --release -p toolkit-spike-gpui                  # six minutes of synthetic signal
//! cargo run --release -p toolkit-spike-gpui -- piece.mp3     # any file symphonia reads
//! ```

// A spike keeps accessors its tests and its knobs never call from the binary, and it includes
// `waveform-prototype`'s modules as they are. Silencing dead code here keeps the compiler's
// warnings pointing at the code that is meant to run.
#![allow(dead_code)]

mod bench;
mod canvas;
mod palette;
mod scroll;
mod view;
mod workspace;

#[path = "../../waveform-prototype/src/layout.rs"]
mod layout;
mod marks;
mod model;
#[path = "../../waveform-prototype/src/peaks.rs"]
mod peaks;

#[cfg(test)]
mod disqualifiers;
#[cfg(test)]
mod shell_tests;
#[cfg(test)]
mod mark_gestures;
#[cfg(test)]
mod shared;

use gpui_kit::{AppContext as _, WindowOptions};

/// `~/Music/Transcription/Erroll Garner - Like It Is.m4a`, the recording the egui prototype opens
/// by default. Missing on another machine, the spike falls back to the synthetic signal.
fn default_file() -> Option<std::path::PathBuf> {
    let home = std::env::var_os("HOME")?;
    let path = std::path::PathBuf::from(home)
        .join("Music/Transcription")
        .join("Erroll Garner - Like It Is.m4a");
    path.is_file().then_some(path)
}

fn main() {
    let mut args = std::env::args().skip(1);
    let mut scene_bench = false;
    let mut file = None;
    let mut synthetic = false;
    for arg in args.by_ref() {
        match arg.as_str() {
            "--scene-bench" => scene_bench = true,
            "--synthetic" => synthetic = true,
            _ => file = Some(arg),
        }
    }
    // The prototype's default: the piece the #7 answer was judged on. A spike run on the
    // synthetic signal compares two different pictures, not two toolkits.
    let file: Option<std::path::PathBuf> = file
        .map(std::path::PathBuf::from)
        .or_else(|| (!synthetic).then(default_file).flatten());

    let peaks = match &file {
        Some(path) => match peaks::load(&path) {
            Ok(peaks) => peaks,
            Err(error) => {
                eprintln!("{}: {error}", path.display());
                std::process::exit(1);
            }
        },
        None => peaks::synthetic(360.0, 42),
    };

    if std::env::var("SPIKE_REPORT").is_ok() {
        std::thread::spawn(|| {
            let mut last = 0u64;
            let mut last_renders = 0u64;
            loop {
                std::thread::sleep(std::time::Duration::from_secs(1));
                let now = view::frame_count();
                let renders = view::render_count();
                eprintln!(
                    "paints/s {} · renders/s {}",
                    now - last, renders - last_renders
                );
                last = now;
                last_renders = renders;
            }
        });
    }

    if scene_bench {
        bench::run(peaks);
        return;
    }

    gpui_kit::application()
        .with_assets(gpui_kit::assets::Assets)
        .run(move |cx| {
            gpui_kit::init(cx);
            gpui_kit::open_window(WindowOptions::default(), cx, move |window, cx| {
                // `SPIKE_EMPTY=1` opens an empty view instead of the stack: it tells the idle cost
                // of GPUI apart from the idle cost of this spike's own code.
                let spike = cx.new(|cx| view::WaveformView::new(peaks, window, cx));
                cx.new(|cx| workspace::Workspace::new(spike, window, cx))
            })
            .expect("failed to open the window");
        });
}
