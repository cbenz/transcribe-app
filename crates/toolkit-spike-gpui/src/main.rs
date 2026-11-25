//! Throwaway spike for [ticket 18]: the multi-line waveform of the ticket 08 prototype, drawn with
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

mod bench;
mod canvas;
mod palette;
mod scroll;
mod spike;

#[path = "../../waveform-prototype/src/layout.rs"]
mod layout;
mod model;
#[path = "../../waveform-prototype/src/peaks.rs"]
mod peaks;

#[cfg(test)]
mod shared;

use gpui_kit::*;

fn main() {
    let mut args = std::env::args().skip(1);
    let mut scene_bench = false;
    let mut file = None;
    for arg in args.by_ref() {
        if arg == "--scene-bench" {
            scene_bench = true;
        } else {
            file = Some(arg);
        }
    }

    let peaks = match &file {
        Some(path) => match peaks::load(std::path::Path::new(path)) {
            Ok(peaks) => peaks,
            Err(error) => {
                eprintln!("{path}: {error}");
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
                let now = spike::frame_count();
                let renders = spike::render_count();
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
            gpui_kit::open_window(WindowOptions::default(), cx, move |_, cx| {
                // `SPIKE_EMPTY=1` opens an empty view instead of the stack: it tells the idle cost
                // of GPUI apart from the idle cost of this spike's own code.
                cx.new(|cx| spike::Spike::new(peaks, cx))
            })
            .expect("failed to open the window");
        });
}
