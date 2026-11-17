//! The egui/eframe bench: one tab per engine, a factor slider, transport, A/B and a spectrogram.

use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use anyhow::{Context, Result};
use eframe::egui;
use egui::{Color32, Rect, Sense, Stroke, TextureHandle, Vec2};
use engine::metrics::{MetricVector, measurements_markdown};
use engine::{
    AudioClip, RenderMeasurement, TimeStretchEngine, available_engines, decode, resample,
};

use crate::player::Playback;
use crate::view::{spectrogram_image, waveform_peaks};

struct Source {
    /// At the playback device rate, stereo.
    clip: AudioClip,
    label: String,
}

struct RenderOutput {
    measurement: RenderMeasurement,
    /// Same audio as the measurement, kept for playback and the spectrogram.
    clip: Arc<AudioClip>,
    texture: Option<TextureHandle>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum AbChoice {
    Source,
    Engine(usize),
}

impl AbChoice {
    fn label(&self, engines: &[EngineTab]) -> String {
        match self {
            AbChoice::Source => "Source (1.0x)".to_string(),
            AbChoice::Engine(i) => engines
                .get(*i)
                .map(|t| t.engine.name().to_string())
                .unwrap_or_else(|| "—".into()),
        }
    }
}

struct EngineTab {
    engine: Box<dyn TimeStretchEngine>,
    output: Option<RenderOutput>,
    error: Option<String>,
    /// Excerpt + factor the render belongs to; a mismatch means it is stale.
    rendered_key: Option<(usize, usize, u64)>,
}

struct BenchApp {
    playback: Option<Playback>,
    playback_error: Option<String>,
    source: Option<Source>,
    speed: f64,
    excerpt_start_s: f64,
    excerpt_len_s: f64,
    tabs: Vec<EngineTab>,
    active_tab: usize,
    ab_active: bool,
    ab_a: AbChoice,
    ab_b: AbChoice,
    ab_showing_b: bool,
    looping: bool,
    needs_render: bool,
    status: String,
    report_speeds: String,
    /// Focus/raise the window once, after the first frame.
    raised: bool,
}

impl BenchApp {
    fn new(cc: &eframe::CreationContext<'_>, initial_file: Option<PathBuf>) -> Self {
        cc.egui_ctx.set_visuals(egui::Visuals::dark());
        let (playback, playback_error) = match Playback::open() {
            Ok(playback) => (Some(playback), None),
            Err(error) => (None, Some(error)),
        };
        let engines = available_engines();
        let engines_count = engines.len();
        let tabs = engines
            .into_iter()
            .map(|engine| EngineTab {
                engine,
                output: None,
                error: None,
                rendered_key: None,
            })
            .collect();

        let mut app = Self {
            playback,
            playback_error,
            source: None,
            speed: 0.5,
            excerpt_start_s: 8.0,
            excerpt_len_s: 8.0,
            tabs,
            active_tab: 0,
            ab_active: false,
            ab_a: AbChoice::Engine(0),
            ab_b: AbChoice::Engine(usize::from(engines_count > 1)),
            ab_showing_b: false,
            looping: false,
            needs_render: true,
            status: String::new(),
            report_speeds: "0.1,0.25,0.5,1".to_string(),
            raised: false,
        };
        match &app.playback {
            Some(playback) => println!(
                "stretch-bench: output device \"{}\" ({} Hz, {} ch)",
                playback.device_name, playback.sample_rate, playback.channels
            ),
            None => println!(
                "stretch-bench: no audio device ({}) — rendering and metrics still work",
                app.playback_error.as_deref().unwrap_or("unknown error")
            ),
        }
        println!(
            "stretch-bench: {} engine(s): {}",
            app.tabs.len(),
            app.tabs
                .iter()
                .map(|tab| tab.engine.name())
                .collect::<Vec<_>>()
                .join(", ")
        );
        println!("stretch-bench: opening the window (a window, not a terminal UI)");
        if let Some(path) = initial_file {
            app.load_file(path);
        }
        app
    }

    fn target_rate(&self) -> u32 {
        self.playback
            .as_ref()
            .map_or(44_100, |playback| playback.sample_rate)
    }

    fn load_file(&mut self, path: PathBuf) {
        match self.decode_and_resample(&path) {
            Ok(clip) => {
                self.status = format!(
                    "loaded {} ({:.2} s at {} Hz)",
                    path.display(),
                    clip.duration_secs(),
                    clip.sample_rate
                );
                let label = path
                    .file_name()
                    .map(|n| n.to_string_lossy().to_string())
                    .unwrap_or_default();
                self.source = Some(Source { clip, label });
                for tab in &mut self.tabs {
                    tab.output = None;
                    tab.error = None;
                    tab.rendered_key = None;
                }
                self.needs_render = true;
                self.excerpt_start_s = self
                    .excerpt_start_s
                    .min((self.source_duration() - 0.5).max(0.0));
            }
            Err(error) => self.status = format!("could not open file: {error:#}"),
        }
    }

    fn decode_and_resample(&self, path: &std::path::Path) -> Result<AudioClip> {
        let clip = decode::decode_file(path).context("decoding")?;
        let target = self.target_rate();
        let clip = if clip.sample_rate == target {
            clip.to_stereo()
        } else {
            resample::resample_to(&clip, target).context("resampling to the device rate")?
        };
        Ok(clip)
    }

    fn source_duration(&self) -> f64 {
        self.source
            .as_ref()
            .map_or(0.0, |source| source.clip.duration_secs())
    }

    fn excerpt_bounds(&self) -> (usize, usize) {
        let Some(source) = &self.source else {
            return (0, 0);
        };
        let rate = source.clip.sample_rate as f64;
        let start = (self.excerpt_start_s * rate) as usize;
        let frames = (self.excerpt_len_s * rate) as usize;
        (start, frames)
    }

    fn excerpt(&self) -> Option<AudioClip> {
        let source = self.source.as_ref()?;
        let (start, frames) = self.excerpt_bounds();
        Some(source.clip.excerpt(start, frames))
    }

    fn render_key(&self) -> Option<(usize, usize, u64)> {
        let (start, frames) = self.excerpt_bounds();
        self.source
            .is_some()
            .then_some((start, frames, self.speed.to_bits()))
    }

    fn render_tab(&mut self, index: usize) {
        let Some(excerpt) = self.excerpt() else {
            return;
        };
        let key = self.render_key();
        let tab = &mut self.tabs[index];
        let started = std::time::Instant::now();
        match engine::measure_render(tab.engine.as_mut(), &excerpt, self.speed) {
            Ok(measurement) => {
                let clip = Arc::new(measurement.output.clone());
                tab.output = Some(RenderOutput {
                    measurement,
                    clip,
                    texture: None,
                });
                tab.error = None;
                tab.rendered_key = key;
                self.status = format!(
                    "{} rendered in {:.0} ms",
                    tab.engine.name(),
                    started.elapsed().as_secs_f64() * 1000.0
                );
            }
            Err(error) => {
                tab.output = None;
                tab.error = Some(error.to_string());
                tab.rendered_key = key;
            }
        }
    }

    fn ensure_rendered(&mut self, choice: AbChoice) {
        if let AbChoice::Engine(index) = choice
            && self.tabs[index].rendered_key != self.render_key()
        {
            self.render_tab(index);
        }
    }

    fn clip_for(&self, choice: AbChoice) -> Option<Arc<AudioClip>> {
        match choice {
            AbChoice::Source => self.excerpt().map(|clip| Arc::new(clip)),
            AbChoice::Engine(index) => self.tabs[index].output.as_ref().map(|o| o.clip.clone()),
        }
    }

    fn current_choice(&self) -> AbChoice {
        if self.ab_active {
            if self.ab_showing_b {
                self.ab_b
            } else {
                self.ab_a
            }
        } else {
            AbChoice::Engine(self.active_tab)
        }
    }

    fn start_playback(&mut self, from_scratch: bool) {
        let choice = self.current_choice();
        self.ensure_rendered(choice);
        let Some(clip) = self.clip_for(choice) else {
            self.status = "nothing rendered to play".into();
            return;
        };
        let Some(playback) = &self.playback else {
            self.status = "no audio device: rendering and metrics still work".into();
            return;
        };
        let buffer = clip.for_device(playback.channels).interleaved();
        let current = playback.stats();
        let start = if from_scratch { 0 } else { current.position };
        playback.set_buffer(Arc::new(buffer), start);
        playback.play();
    }

    fn switch_ab(&mut self) {
        if !self.ab_active {
            return;
        }
        self.ab_showing_b = !self.ab_showing_b;
        let choice = self.current_choice();
        self.ensure_rendered(choice);
        let Some(clip) = self.clip_for(choice) else {
            return;
        };
        if let Some(playback) = &self.playback {
            let stats = playback.stats();
            let buffer = clip.for_device(playback.channels).interleaved();
            playback.set_buffer(Arc::new(buffer), stats.position.min(clip.frames()));
            if stats.playing {
                playback.play();
            }
        }
        self.status = format!("A/B: {}", choice.label(&self.tabs));
    }

    fn write_report(&mut self) {
        let Some(excerpt) = self.excerpt() else {
            return;
        };
        let speeds = self
            .report_speeds
            .split(',')
            .filter_map(|s| s.trim().parse::<f64>().ok())
            .collect::<Vec<_>>();
        if speeds.is_empty() {
            self.status = "report speeds: expected e.g. 0.1,0.25,0.5,1".into();
            return;
        }
        let mut vectors: Vec<MetricVector> = Vec::new();
        for tab in &mut self.tabs {
            for &speed in &speeds {
                if let Ok(measurement) =
                    engine::measure_render(tab.engine.as_mut(), &excerpt, speed)
                {
                    vectors.push(measurement.vector);
                }
            }
        }
        let path = "bench-results.md";
        let mut markdown = String::from("# Time-stretch bench — measurements from the GUI\n\n");
        markdown.push_str(&format!(
            "- excerpt: {:.2} s at {:.2} s, {} Hz\n- factors: {}\n",
            excerpt.duration_secs(),
            self.excerpt_start_s,
            excerpt.sample_rate,
            speeds
                .iter()
                .map(|s| format!("{s}x"))
                .collect::<Vec<_>>()
                .join(", ")
        ));
        markdown.push_str(&measurements_markdown(&vectors));
        match std::fs::write(path, markdown) {
            Ok(()) => self.status = format!("wrote {path} ({} rows)", vectors.len()),
            Err(error) => self.status = format!("could not write {path}: {error}"),
        }
    }

    fn open_dialog(&mut self) {
        if let Some(path) = rfd::FileDialog::new()
            .add_filter(
                "audio",
                &["m4a", "mp3", "wav", "flac", "ogg", "opus", "aac", "aiff"],
            )
            .pick_file()
        {
            self.load_file(path);
        }
    }

    fn transport(&mut self, ui: &mut egui::Ui) {
        let stats = self.playback.as_ref().map(|p| p.stats());
        let playing = stats.as_ref().is_some_and(|s| s.playing);
        ui.horizontal(|ui| {
            let play_hint = if playing {
                "Pause the excerpt (space)"
            } else {
                "Play the rendered excerpt from the current position (space)"
            };
            if ui
                .button(if playing { "⏸ Pause" } else { "▶ Play" })
                .on_hover_text(play_hint)
                .clicked()
            {
                if playing {
                    if let Some(playback) = &self.playback {
                        playback.pause();
                    }
                } else {
                    self.start_playback(false);
                }
            }
            if ui
                .button("⏹ Stop")
                .on_hover_text("Stop and return to the start of the excerpt (s)")
                .clicked()
            {
                if let Some(playback) = &self.playback {
                    playback.stop();
                }
            }
            if ui
                .button("⏮ Excerpt start")
                .on_hover_text("Seek to the start of the excerpt, without stopping (no shortcut)")
                .clicked()
                && let Some(playback) = &self.playback
            {
                playback.seek(0);
            }
            ui.separator();
            ui.checkbox(&mut self.ab_active, "A/B").on_hover_text(
                "Compare two engines on the same excerpt and factor; b swaps them while this is on",
            );
            if self.ab_active {
                ui.label("A");
                egui::ComboBox::from_id_salt("ab-a")
                    .selected_text(self.ab_a.label(&self.tabs))
                    .show_ui(ui, |ui| {
                        ui.selectable_value(&mut self.ab_a, AbChoice::Source, "Source (1.0x)");
                        for (index, tab) in self.tabs.iter().enumerate() {
                            ui.selectable_value(
                                &mut self.ab_a,
                                AbChoice::Engine(index),
                                tab.engine.name(),
                            );
                        }
                    })
                    .response
                    .on_hover_text("Engine played while the switch shows A");
                ui.label("B");
                egui::ComboBox::from_id_salt("ab-b")
                    .selected_text(self.ab_b.label(&self.tabs))
                    .show_ui(ui, |ui| {
                        ui.selectable_value(&mut self.ab_b, AbChoice::Source, "Source (1.0x)");
                        for (index, tab) in self.tabs.iter().enumerate() {
                            ui.selectable_value(
                                &mut self.ab_b,
                                AbChoice::Engine(index),
                                tab.engine.name(),
                            );
                        }
                    })
                    .response
                    .on_hover_text("Engine played while the switch shows B");
                let label = if self.ab_showing_b {
                    "A ← (show A)"
                } else {
                    "B → (show B)"
                };
                if ui
                    .button(label)
                    .on_hover_text("Swap A and B at the current position (b)")
                    .clicked()
                {
                    self.switch_ab();
                }
            }
            if ui
                .checkbox(&mut self.looping, "🔁 Loop")
                .on_hover_text("Restart the excerpt at its end instead of stopping (l)")
                .changed()
                && let Some(playback) = &self.playback
            {
                playback.set_looping(self.looping);
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.weak("space play/pause · s stop · b A/B · l loop");
            });
        });
    }

    fn overview(&mut self, ui: &mut egui::Ui) {
        let Some(source) = &self.source else {
            ui.label("Open an audio file to start.");
            return;
        };
        let available = ui.available_width();
        let height = 70.0;
        let (rect, response) =
            ui.allocate_exact_size(Vec2::new(available, height), Sense::click_and_drag());
        let painter = ui.painter_at(rect);
        painter.rect_filled(rect, 2.0, Color32::from_gray(18));

        let columns = rect.width().max(1.0) as usize;
        let peaks = waveform_peaks(&source.clip, columns);
        let mid = rect.center().y;
        for (index, (lo, hi)) in peaks.iter().enumerate() {
            let x = rect.left() + index as f32;
            painter.line_segment(
                [
                    egui::pos2(x, mid - hi * height * 0.45),
                    egui::pos2(x, mid - lo * height * 0.45),
                ],
                Stroke::new(1.0, Color32::from_gray(120)),
            );
        }

        let duration = source.clip.duration_secs().max(1e-9);
        let excerpt_x = |seconds: f64| rect.left() + (seconds / duration) as f32 * rect.width();
        let excerpt_rect = Rect::from_min_max(
            egui::pos2(excerpt_x(self.excerpt_start_s), rect.top()),
            egui::pos2(
                excerpt_x((self.excerpt_start_s + self.excerpt_len_s).min(duration)),
                rect.bottom(),
            ),
        );
        painter.rect_filled(
            excerpt_rect,
            0.0,
            Color32::from_rgba_unmultiplied(70, 140, 220, 45),
        );
        painter.rect_stroke(
            excerpt_rect,
            0.0,
            Stroke::new(1.0, Color32::from_rgb(110, 170, 240)),
            egui::StrokeKind::Inside,
        );

        if response.clicked() || response.dragged() {
            if let Some(pos) = response.interact_pointer_pos() {
                let fraction = ((pos.x - rect.left()) / rect.width()).clamp(0.0, 1.0) as f64;
                let centre = fraction * duration;
                self.excerpt_start_s =
                    (centre - self.excerpt_len_s / 2.0).clamp(0.0, (duration - 1.0).max(0.0));
                self.needs_render = true;
            }
        }

        // Playhead: output time maps back to source time through the factor.
        if let (Some(playback), Some(_)) = (&self.playback, &self.source) {
            let stats = playback.stats();
            let played_s = stats.position as f64 / playback.sample_rate as f64;
            let source_s = self.excerpt_start_s + played_s * self.speed;
            let x = excerpt_x(source_s.min(duration));
            painter.line_segment(
                [egui::pos2(x, rect.top()), egui::pos2(x, rect.bottom())],
                Stroke::new(1.5, Color32::from_rgb(250, 200, 80)),
            );
        }
    }
}

impl eframe::App for BenchApp {
    fn ui(&mut self, root: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = root.ctx().clone();
        // Never swallow typing: while a TextEdit has focus, `s`, `b` and space belong to it.
        let typing = ctx.text_edit_focused();
        if !self.raised {
            // The compositor may leave a freshly launched window behind the terminal; ask for
            // focus once. Nothing here steals input mid-session.
            ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(false));
            ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
            self.raised = true;
        }
        // Keyboard: space plays/pauses, B swaps A/B, S stops. Consume the key so it cannot also
        // activate whatever widget happens to have focus (space on a focused checkbox used to
        // toggle A/B at the same time as it started playback).
        let (space, ab_key, stop_key, loop_key) = if typing {
            (false, false, false, false)
        } else {
            ctx.input_mut(|i| {
                (
                    i.consume_key(egui::Modifiers::NONE, egui::Key::Space),
                    i.consume_key(egui::Modifiers::NONE, egui::Key::B),
                    i.consume_key(egui::Modifiers::NONE, egui::Key::S),
                    i.consume_key(egui::Modifiers::NONE, egui::Key::L),
                )
            })
        };
        if space && !typing {
            let playing = self.playback.as_ref().is_some_and(|p| p.stats().playing);
            if playing {
                if let Some(playback) = &self.playback {
                    playback.pause();
                }
            } else {
                self.start_playback(false);
            }
        }
        if ab_key && self.ab_active && !typing {
            self.switch_ab();
        }
        if stop_key
            && !typing
            && let Some(playback) = &self.playback
        {
            playback.stop();
        }
        if loop_key {
            self.looping = !self.looping;
            if let Some(playback) = &self.playback {
                playback.set_looping(self.looping);
            }
        }

        egui::Panel::top("controls").show(root, |ui| {
            ui.horizontal(|ui| {
                if ui.button("📂 Open audio…").clicked() {
                    self.open_dialog();
                }
                match &self.source {
                    Some(source) => {
                        ui.label(&source.label);
                        ui.weak(format!(
                            "{} Hz, {} ch, {:.1} s",
                            source.clip.sample_rate,
                            source.clip.channels(),
                            source.clip.duration_secs()
                        ));
                    }
                    None => {
                        ui.label("no file open");
                    }
                }
                if let Some(error) = &self.playback_error {
                    ui.colored_label(Color32::from_rgb(230, 120, 100), format!("audio: {error}"));
                }
            });
            ui.horizontal(|ui| {
                let speed_response = ui.add(
                    egui::Slider::new(&mut self.speed, 0.1..=4.0)
                        .logarithmic(true)
                        .suffix("x")
                        .text("speed"),
                );
                if speed_response.changed() {
                    self.needs_render = true;
                }
                let len_response = ui.add(
                    egui::Slider::new(&mut self.excerpt_len_s, 1.0..=30.0)
                        .suffix(" s")
                        .text("excerpt"),
                );
                if len_response.changed() {
                    self.needs_render = true;
                }
                ui.separator();
                ui.label("report factors");
                ui.add(egui::TextEdit::singleline(&mut self.report_speeds).desired_width(110.0));
                if ui.button("Write measurements").clicked() {
                    self.write_report();
                }
            });
            self.transport(ui);
            ui.add_space(2.0);
            self.overview(ui);
            if !self.status.is_empty() {
                ui.weak(&self.status);
            }
        });

        egui::Panel::bottom("position").show(root, |ui| {
            let stats = self.playback.as_ref().map(|p| p.stats());
            let duration = self
                .playback
                .as_ref()
                .map(|p| p.stats().total as f64 / p.sample_rate as f64)
                .unwrap_or(0.0);
            let mut position = stats.as_ref().map_or(0.0, |s| s.position as f64 / 1.0)
                / self.playback.as_ref().map_or(1.0, |p| p.sample_rate as f64);
            ui.horizontal(|ui| {
                ui.label(format!("{position:.2} s / {duration:.2} s"));
                let response = ui.add(
                    egui::Slider::new(&mut position, 0.0..=duration.max(0.001)).show_value(false),
                );
                if response.changed()
                    && let Some(playback) = &self.playback
                {
                    let frame = (position * playback.sample_rate as f64) as usize;
                    playback.seek(frame);
                }
                if let Some(stats) = &stats {
                    ui.weak(format!("{} frames buffered", stats.total));
                }
                if let Some(playback) = &self.playback {
                    ui.weak(&playback.device_name);
                }
            });
            if stats.as_ref().is_some_and(|s| s.playing) {
                ctx.request_repaint_after(Duration::from_millis(33));
            }
        });

        egui::CentralPanel::default().show(root, |ui| {
            if self.source.is_none() {
                ui.heading("Desktop time-stretch bench");
                ui.label("Open an audio file, pick an engine tab, and drag the speed slider.");
                ui.label(
                    "Measurements appear as a named vector: envelope modulation in dB per band, \
                 transient ratios, realtime factor.",
                );
                ui.label("The A/B switch compares two engines on the same excerpt and factor.");
                return;
            }

            // Render the active tab when its excerpt/factor changed.
            if self.needs_render {
                let key = self.render_key();
                let stale = self.tabs[self.active_tab].rendered_key != key;
                if stale {
                    self.render_tab(self.active_tab);
                }
                if key.is_some() {
                    self.needs_render = false;
                }
            }

            let engine_names: Vec<String> = self
                .tabs
                .iter()
                .map(|tab| {
                    let mark = if tab.error.is_some() {
                        "⚠ "
                    } else if tab.output.is_some() {
                        "● "
                    } else {
                        ""
                    };
                    format!("{mark}{}", tab.engine.name())
                })
                .collect();
            let mut selected = self.active_tab;
            ui.horizontal_wrapped(|ui| {
                for (index, name) in engine_names.iter().enumerate() {
                    if ui.selectable_label(selected == index, name).clicked() {
                        selected = index;
                    }
                }
            });
            if selected != self.active_tab {
                self.active_tab = selected;
                self.needs_render = true;
                ctx.request_repaint();
            }

            let tab = &mut self.tabs[self.active_tab];
            if let Some(error) = &tab.error {
                ui.colored_label(
                    Color32::from_rgb(230, 120, 100),
                    format!("this engine did not render: {error}"),
                );
                return;
            }
            let Some(output) = &mut tab.output else {
                ui.label("not rendered yet");
                return;
            };

            let vector = &output.measurement.vector;
            ui.horizontal_wrapped(|ui| {
                ui.strong(vector.engine.clone());
                ui.weak(format!("licence: {}", vector.license));
                ui.separator();
                ui.label(format!(
                    "output {:.2} s for {:.2} s input at {:.3}x",
                    vector.get("output_duration_s").unwrap_or(f64::NAN),
                    vector.get("output_duration_s").unwrap_or(f64::NAN) * self.speed,
                    self.speed
                ));
            });
            ui.add_space(4.0);

            egui::Grid::new("metrics")
                .num_columns(3)
                .striped(true)
                .show(ui, |ui| {
                    ui.strong("metric");
                    ui.strong("value");
                    ui.strong("unit");
                    ui.end_row();
                    for metric in &vector.metrics {
                        ui.label(metric.key);
                        if metric.value.is_finite() {
                            ui.label(format!("{:.3}", metric.value));
                        } else {
                            ui.weak("not measurable");
                        }
                        ui.weak(metric.unit);
                        ui.end_row();
                    }
                });

            ui.add_space(6.0);
            ui.label("Spectrogram of the rendered excerpt (40 Hz – 8 kHz, log frequency)");
            let size = Vec2::new(ui.available_width(), 220.0);
            let (rect, response) = ui.allocate_exact_size(size, Sense::click_and_drag());
            if output.texture.is_none() {
                let image = spectrogram_image(&output.clip, 8000.0);
                output.texture = Some(ui.ctx().load_texture(
                    format!("spectrogram-{}", self.active_tab),
                    image.as_color_image(),
                    egui::TextureOptions::LINEAR,
                ));
            }
            if let Some(texture) = &output.texture {
                ui.painter().image(
                    texture.id(),
                    rect,
                    Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                    Color32::WHITE,
                );
            }
            if let Some(playback) = &self.playback {
                let stats = playback.stats();
                let duration = stats.total as f64 / playback.sample_rate as f64;
                if duration > 0.0 && output.clip.frames() > 0 {
                    let played = stats.position as f64 / playback.sample_rate as f64;
                    let x = rect.left()
                        + (played / output.clip.duration_secs().max(1e-9)) as f32 * rect.width();
                    ui.painter().line_segment(
                        [egui::pos2(x, rect.top()), egui::pos2(x, rect.bottom())],
                        Stroke::new(1.5, Color32::from_rgb(250, 200, 80)),
                    );
                }
            }
            if response.clicked()
                && let Some(pos) = response.interact_pointer_pos()
                && let Some(playback) = &self.playback
            {
                let fraction = ((pos.x - rect.left()) / rect.width()).clamp(0.0, 1.0) as f64;
                let frame =
                    (fraction * output.clip.duration_secs() * playback.sample_rate as f64) as usize;
                playback.seek(frame);
            }

            if output.measurement.wall_time.as_secs_f64() > 0.0 {
                ui.weak(format!(
                    "rendered in {:.0} ms ({:.1}x realtime)",
                    output.measurement.wall_time.as_secs_f64() * 1000.0,
                    vector.get("realtime_factor").unwrap_or(f64::NAN)
                ));
            }
            ui.weak(format!(
                "excerpt {:.2} s at {:.2} s, factor {:.3}x",
                self.excerpt_len_s, self.excerpt_start_s, self.speed
            ));
        });
    }
}

pub fn run(initial_file: Option<PathBuf>) -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([1180.0, 820.0]),
        ..Default::default()
    };
    eframe::run_native(
        "stretch-bench",
        options,
        Box::new(|cc| Ok(Box::new(BenchApp::new(cc, initial_file)))),
    )
}

pub fn default_file() -> Option<PathBuf> {
    let path = PathBuf::from(std::env::var("HOME").ok()?)
        .join("Music/Transcription/Erroll Garner - Like It Is.m4a");
    path.exists().then_some(path)
}
