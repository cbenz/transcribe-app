//! Scene build benchmark, without a window. What it measures is the half of the frame that is
//! ours — geometry into primitives — which is the only half comparable between two toolkits whose
//! rasterisers differ. The other half needs a GPU and a human looking at it.

use std::rc::Rc;
use std::time::Instant;

use gpui_kit::*;

use crate::canvas::{self, ViewState};
use crate::layout::{self, Breaker};
use crate::marks::Document;
use crate::model::{self, Session};
use crate::palette::ThemePreset;
use crate::peaks::Peaks;

pub fn run(peaks: Peaks) {
    let duration = peaks.duration;
    let structure = Rc::new(model::demo_structure(duration, 7));
    let document = Rc::new(Document::demo(&model::demo_layers(&structure, duration, 7)));
    let peaks = Rc::new(peaks);

    let width = 1440.0 - canvas::MINIMAP_WIDTH;
    let height = 860.0;
    let region = (0.0, duration);

    println!("scene build, {} x {}, {} s of audio", width, height, duration);
    println!(
        "{:>10} {:>8} {:>8} {:>10} {:>10}",
        "px/s", "line px", "lines", "primitives", "build ms"
    );

    for (zoom, line_height) in [
        (240.0_f32, 64.0_f32),
        (900.0, 64.0),
        (900.0, 28.0),
        (4000.0, 64.0),
        (20_000.0, 64.0),
    ] {
        let max_span = (width as f64 / zoom as f64).max(0.05);
        let lines = Rc::new(layout::build_lines(region, Breaker::Parts, max_span, &structure));
        let state = ViewState {
            peaks: peaks.clone(),
            structure: structure.clone(),
            document: document.clone(),
            selected: None,
            only: None,
            session: Session {
                playhead: duration * 0.4,
                selection: Some((duration * 0.3, duration * 0.6)),
                loop_range: Some((duration * 0.3, duration * 0.6)),
                loop_on: true,
                isolate: None,
            },
            lines: lines.clone(),
            zoom,
            line_height,
            scroll: 0.0,
            palette: ThemePreset::GitHubDark.palette(),
            show_numbers: false,
            flash: None,
        };

        let origin = point(px(0.0), px(0.0));
        let iterations = 200;
        // One warm-up scene, so the first allocation does not land in the numbers.
        let warm = canvas::build(&state, origin, width, height);
        let primitives = warm.quads.len() + warm.paths.len() + warm.labels.len();

        let mut best = f64::MAX;
        let mut total = 0.0;
        for _ in 0..iterations {
            let start = Instant::now();
            let scene = canvas::build(&state, origin, width, height);
            let elapsed = start.elapsed().as_secs_f64() * 1000.0;
            std::hint::black_box(&scene);
            best = best.min(elapsed);
            total += elapsed;
        }

        println!(
            "{zoom:>10.0} {line_height:>8.0} {:>8} {primitives:>10} {:>10.3}",
            lines.len(),
            total / iterations as f64
        );
        let _ = best;
    }
}
