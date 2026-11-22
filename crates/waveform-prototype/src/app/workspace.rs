//! Ticket 09 — how the workspace is arranged.
//!
//! Three arrangements share one canvas and one session, so only what surrounds the waveform
//! changes. That is the question: what wins the height, and where the commands live.
//!
//! - `OneCanvas`: the waveform stack keeps the whole window; the other "tracks" become rows
//!   inside each line. Nothing competes with the multi-line fit.
//! - `Strips`: the video-editor shape the author imagined. Tracks are strips stacked above a
//!   single-line canvas, each with a header on the left. The strips need one line, so the
//!   multi-line fit is off and the canvas pans horizontally — a horizontal offset the stacked
//!   model does not have.
//! - `Ateliers`: marking and transcription are modes. The marking atelier is the canvas; the
//!   transcription atelier gives the height to a notes document and keeps the canvas as a strip,
//!   with a minibuffer at the bottom for commands.
//!
//! Demo content (chords, notes) is generated, like the structure and the marks: the prototype
//! judges a layout, not a project file.

use super::*;

// ------------------------------------------------------------------ arrangement

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Layout {
    OneCanvas,
    Strips,
    Ateliers,
}

impl Layout {
    pub fn all() -> [Layout; 3] {
        [Layout::OneCanvas, Layout::Strips, Layout::Ateliers]
    }

    pub fn label(self) -> &'static str {
        match self {
            Layout::OneCanvas => "One canvas",
            Layout::Strips => "Track strips",
            Layout::Ateliers => "Ateliers",
        }
    }

    pub fn hint(self) -> &'static str {
        match self {
            Layout::OneCanvas => {
                "The waveform stack keeps the window; the other tracks are rows inside each line."
            }
            Layout::Strips => {
                "Structure, chords, waveform, marks and spectrum as strips above one line, each \
                 with a header. Needs one line, so it pans horizontally."
            }
            Layout::Ateliers => {
                "Marking and transcription are modes: the canvas for one, a notes document for the \
                 other, a minibuffer for commands."
            }
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Atelier {
    Marking,
    Transcription,
}

impl Atelier {
    pub fn all() -> [Atelier; 2] {
        [Atelier::Marking, Atelier::Transcription]
    }

    pub fn label(self) -> &'static str {
        match self {
            Atelier::Marking => "Balisage",
            Atelier::Transcription => "Transcription",
        }
    }

    pub fn hint(self) -> &'static str {
        match self {
            Atelier::Marking => "Parts, marks, loop and selection: the canvas has the height.",
            Atelier::Transcription => {
                "The canvas becomes a strip, the notes document takes the height, the minibuffer \
                 takes the commands."
            }
        }
    }
}

/// Window sizes the arrangements are judged at. A 13-inch laptop is the constraint the ticket
/// names; the multi-line waveform wants height, so the small preset is the real test.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Screen {
    Wide,
    Laptop13,
    Dense,
}

impl Screen {
    pub fn all() -> [Screen; 3] {
        [Screen::Wide, Screen::Laptop13, Screen::Dense]
    }

    pub fn label(self) -> &'static str {
        match self {
            Screen::Wide => "1440×900",
            Screen::Laptop13 => "13\" 1280×800",
            Screen::Dense => "13\" dense 1024×640",
        }
    }

    pub fn size(self) -> egui::Vec2 {
        match self {
            Screen::Wide => vec2(1440.0, 900.0),
            Screen::Laptop13 => vec2(1280.0, 800.0),
            Screen::Dense => vec2(1024.0, 640.0),
        }
    }
}

// ------------------------------------------------------------------ tracks

/// Which rows exist in the workspace, and how tall each one is. Both arrangements that show
/// tracks read this; the third (Ateliers) ignores it and re-lays out instead.
#[derive(Clone, Copy, Debug)]
pub struct Tracks {
    pub chords: bool,
    pub spectrum: bool,
    pub marks_lane: bool,
    pub headers: bool,
    pub structure_h: f32,
    pub chord_h: f32,
    pub marks_h: f32,
    pub spectrum_h: f32,
}

impl Default for Tracks {
    fn default() -> Self {
        Self {
            // Off by default: without it the window is exactly what ticket 08 left, so that
            // prototype's screenshots still describe this build.
            chords: false,
            spectrum: false,
            marks_lane: false,
            headers: true,
            structure_h: 22.0,
            chord_h: 16.0,
            marks_h: 11.0,
            spectrum_h: 64.0,
        }
    }
}

impl Tracks {
    /// Rows the canvas has to reserve above the waveform inside each line.
    pub fn per_line_top(&self, layout: Layout) -> f32 {
        if layout != Layout::OneCanvas {
            return 0.0;
        }
        if self.chords { self.chord_h } else { 0.0 }
    }
}

// ------------------------------------------------------------------ demo content

pub struct Chord {
    pub start: f64,
    pub end: f64,
    pub label: String,
}

pub struct NoteEntry {
    pub time: f64,
    pub part: String,
    pub chord: String,
    pub text: String,
}

const CHORDS: [&str; 8] = ["Cmaj7", "Dm7", "G7", "Em7", "A7", "Fmaj7", "Bm7♭5", "E7♭9"];

const NOTE_TEXTS: [&str; 6] = [
    "melody: the 9th, held over the bar",
    "left hand: stride, rootless voicing",
    "run at the turnaround, start slow",
    "TODO: chord under this line?",
    "two-bar cell to loop",
    "the bass walks here, listen to the third",
];

fn hash(a: usize, b: usize) -> u32 {
    let mut h = (a as u32).wrapping_mul(2_654_435_761) ^ (b as u32).wrapping_mul(40_503);
    h ^= h >> 13;
    h = h.wrapping_mul(0x9e37_79b1);
    h ^ (h >> 16)
}

pub fn demo_chords(structure: &Structure) -> Vec<Chord> {
    let mut chords = Vec::new();
    for (index, occurrence) in structure.occurrences.iter().enumerate() {
        if structure.is_ignored(index) {
            continue;
        }
        let start = occurrence.start;
        let end = structure.end_of(index);
        let mut t = start;
        let mut step = 0;
        while t < end - 0.2 {
            let next = (t + 2.0).min(end);
            let pick = (hash(occurrence.part, step) as usize) % CHORDS.len();
            chords.push(Chord {
                start: t,
                end: next,
                label: CHORDS[pick].to_owned(),
            });
            t = next;
            step += 1;
        }
    }
    chords
}

pub fn demo_notes(structure: &Structure, chords: &[Chord]) -> Vec<NoteEntry> {
    let mut notes = Vec::new();
    for (index, occurrence) in structure.occurrences.iter().enumerate() {
        if structure.is_ignored(index) {
            continue;
        }
        let start = occurrence.start;
        let end = structure.end_of(index);
        let span = end - start;
        if span < 3.0 {
            continue;
        }
        let count = ((span / 8.0) as usize).clamp(1, 3);
        for k in 0..count {
            let fraction = (k as f64 + 0.5) / count as f64;
            let time = start + span * fraction;
            let chord = chords
                .iter()
                .find(|chord| chord.start <= time && time < chord.end)
                .map(|chord| chord.label.clone())
                .unwrap_or_default();
            notes.push(NoteEntry {
                time,
                part: structure.parts[occurrence.part].name.clone(),
                chord,
                text: NOTE_TEXTS[(hash(index, k) as usize) % NOTE_TEXTS.len()].to_owned(),
            });
        }
    }
    notes.sort_by(|a, b| a.time.partial_cmp(&b.time).expect("finite note times"));
    notes
}

// ------------------------------------------------------------------ commands

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Command {
    Fit,
    ZoomSelection,
    LoopSelection,
    Isolate,
    AddMark,
    Help,
    NextLayout,
    NextAtelier,
    ScreenWide,
    ScreenLaptop13,
    ScreenDense,
}

impl Command {
    pub const ALL: [Command; 11] = [
        Command::Fit,
        Command::ZoomSelection,
        Command::LoopSelection,
        Command::Isolate,
        Command::AddMark,
        Command::Help,
        Command::NextLayout,
        Command::NextAtelier,
        Command::ScreenWide,
        Command::ScreenLaptop13,
        Command::ScreenDense,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Command::Fit => "Fit piece",
            Command::ZoomSelection => "Zoom the selection to one line",
            Command::LoopSelection => "Loop the selection",
            Command::Isolate => "Isolate the selection",
            Command::AddMark => "Add a mark at the playhead",
            Command::Help => "Help",
            Command::NextLayout => "Next workspace arrangement",
            Command::NextAtelier => "Next atelier",
            Command::ScreenWide => "Window: 1440×900",
            Command::ScreenLaptop13 => "Window: 13\" 1280×800",
            Command::ScreenDense => "Window: 13\" dense 1024×640",
        }
    }

    pub fn shortcut(self) -> &'static str {
        match self {
            Command::Fit => "f",
            Command::ZoomSelection => "z",
            Command::LoopSelection => "l",
            Command::Isolate => "i",
            Command::AddMark => "m",
            Command::Help => "h",
            Command::NextLayout => "tab",
            Command::NextAtelier => "alt+tab",
            Command::ScreenWide | Command::ScreenLaptop13 | Command::ScreenDense => "—",
        }
    }
}

impl Prototype {
    pub fn run_command(&mut self, command: Command, ctx: &egui::Context) {
        match command {
            Command::Fit => self.fit_to_screen(),
            Command::ZoomSelection => self.zoom_to_range(),
            Command::LoopSelection => self.loop_from_selection(),
            Command::Isolate => self.toggle_isolate(),
            Command::AddMark => self.add_mark(),
            Command::Help => self.show_help = !self.show_help,
            Command::NextLayout => {
                let all = Layout::all();
                let next = all
                    .iter()
                    .position(|l| *l == self.layout)
                    .map(|i| (i + 1) % all.len())
                    .unwrap_or(0);
                self.set_layout(all[next]);
            }
            Command::NextAtelier => {
                self.atelier = match self.atelier {
                    Atelier::Marking => Atelier::Transcription,
                    Atelier::Transcription => Atelier::Marking,
                };
            }
            Command::ScreenWide => apply_screen(ctx, Screen::Wide),
            Command::ScreenLaptop13 => apply_screen(ctx, Screen::Laptop13),
            Command::ScreenDense => apply_screen(ctx, Screen::Dense),
        }
    }

    pub fn set_layout(&mut self, layout: Layout) {
        self.layout = layout;
        // The two arrangements that show strips need them on; Ateliers ignores the flags.
        if layout == Layout::Strips {
            self.tracks.chords = true;
            self.tracks.marks_lane = true;
        }
        self.scroll = 0.0;
        self.scroll_shown = 0.0;
        self.scroll_velocity = 0.0;
        self.opened = false;
    }
}

pub fn apply_screen(ctx: &egui::Context, screen: Screen) {
    ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(screen.size()));
}

// ------------------------------------------------------------------ frames

impl Prototype {
    /// The switches: arrangement, ateliers, tracks, screen. One row, above the prototype
    /// variables, because it decides what the rest of the window is.
    pub fn workspace_row(&mut self, ui: &mut egui::Ui) {
        let p = self.palette();
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new("WORKSPACE").size(9.0).color(p.text_dim));
            ui.separator();
            for layout in Layout::all() {
                if ui
                    .selectable_label(self.layout == layout, layout.label())
                    .on_hover_text(layout.hint())
                    .clicked()
                {
                    self.set_layout(layout);
                }
            }
            if self.layout == Layout::Ateliers {
                ui.separator();
                for atelier in Atelier::all() {
                    if ui
                        .selectable_label(self.atelier == atelier, atelier.label())
                        .on_hover_text(atelier.hint())
                        .clicked()
                    {
                        self.atelier = atelier;
                    }
                }
            }
            if self.layout != Layout::Ateliers {
                ui.separator();
                ui.checkbox(&mut self.tracks.chords, "chords")
                    .on_hover_text(
                        "A chord row inside each line, or a chord strip above the stack",
                    );
                ui.checkbox(&mut self.tracks.marks_lane, "marks lane");
                ui.checkbox(&mut self.tracks.spectrum, "spectrum")
                    .on_hover_text("Out of v1; shown only to measure what it would cost in height");
                if self.layout == Layout::Strips {
                    ui.checkbox(&mut self.tracks.headers, "headers");
                }
            }
            ui.separator();
            ui.label(egui::RichText::new("window").size(10.0).color(p.text_dim));
            for screen in Screen::all() {
                if ui
                    .button(screen.label())
                    .on_hover_text("Resize the window to the constraint the layout is judged at")
                    .clicked()
                {
                    apply_screen(ui.ctx(), screen);
                }
            }
            ui.separator();
            if ui
                .button("⌘ commands  :")
                .on_hover_text("The command surface: filter, then Enter")
                .clicked()
            {
                self.open_palette();
            }
        });
    }

    pub fn open_palette(&mut self) {
        self.palette_open = true;
        self.palette_query.clear();
        self.palette_cursor = 0;
    }

    // ---------------------------------------------------------- track strips

    pub fn strips_frame(&mut self, ui: &mut egui::Ui) {
        let p = self.palette();
        self.rail(ui);
        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(p.bg))
            .show(ui, |ui| {
                // Leave the hint bar its strip: the last track must not run under it.
                let available = ui.available_rect_before_wrap();
                let full = Rect::from_min_max(
                    available.min,
                    pos2(
                        available.right(),
                        (available.bottom() - 34.0).max(available.top() + 120.0),
                    ),
                );
                let header_w = if self.tracks.headers { 152.0 } else { 0.0 };
                let ruler_h = 17.0;
                let lane_heights = self
                    .layers
                    .iter()
                    .filter(|layer| layer.visible && self.tracks.marks_lane)
                    .count() as f32
                    * self.tracks.marks_h;
                let bottom_h = lane_heights
                    + if self.tracks.spectrum {
                        self.tracks.spectrum_h
                    } else {
                        0.0
                    };
                // Rows top to bottom: ruler, structure, chords, waveform, marks lanes, spectrum.
                let mut y = full.top();
                let ruler = Rect::from_min_size(pos2(full.left(), y), vec2(full.width(), ruler_h));
                y += ruler_h;
                let structure = Some({
                    let rect = Rect::from_min_size(
                        pos2(full.left() + header_w, y),
                        vec2(full.width() - header_w, self.tracks.structure_h),
                    );
                    y += self.tracks.structure_h;
                    rect
                });
                let chords = Some({
                    let rect = Rect::from_min_size(
                        pos2(full.left() + header_w, y),
                        vec2(full.width() - header_w, self.tracks.chord_h),
                    );
                    y += self.tracks.chord_h;
                    rect
                });
                let wave_height = (full.bottom() - y - bottom_h).max(72.0);
                let wave = Rect::from_min_size(
                    pos2(full.left() + header_w, y),
                    vec2(full.width() - header_w, wave_height),
                );
                y += wave_height;
                let mut lanes: Vec<(usize, Rect)> = Vec::new();
                if self.tracks.marks_lane {
                    for (index, layer) in self.layers.iter().enumerate() {
                        if !layer.visible {
                            continue;
                        }
                        let rect = Rect::from_min_size(
                            pos2(full.left() + header_w, y),
                            vec2(wave.width(), self.tracks.marks_h),
                        );
                        lanes.push((index, rect));
                        y += self.tracks.marks_h;
                    }
                }
                let spectrum = if self.tracks.spectrum {
                    let rect = Rect::from_min_size(
                        pos2(full.left() + header_w, y),
                        vec2(wave.width(), self.tracks.spectrum_h),
                    );
                    Some(rect)
                } else {
                    None
                };

                // One line = a window of the region; the strips are drawn on the same axis.
                let (region_start, region_end) = self.region();
                let region_span = (region_end - region_start).max(1e-3);
                self.clamp_zoom();
                let wave_left = wave.left() + self.gutter();
                let usable = (wave.right() - wave_left).max(1.0);
                let window = ((usable / self.zoom.max(1e-3)) as f64).min(region_span);
                let max_offset = (region_span - window).max(0.0);
                self.strip_offset = self.strip_offset.clamp(0.0, max_offset);
                let start = region_start + self.strip_offset;
                let line = layout::Line {
                    start,
                    end: start + window,
                    occurrence: self.structure.occurrence_at(start),
                };
                self.line_height = wave.height();
                let view = View {
                    wave: Rect::from_min_max(pos2(wave_left, wave.top()), wave.max),
                    lines: vec![line],
                    line_height: self.line_height,
                    scroll: 0.0,
                    zoom: self.zoom,
                };
                let painter = ui.painter_at(full);
                painter.rect_filled(full, 0.0, p.bg);

                self.paint_headers(
                    &painter, full, header_w, &structure, &chords, &lanes, spectrum,
                );
                self.paint_ruler(&painter, ruler, wave_left, &line, usable);
                if let Some(rect) = structure {
                    self.paint_parts_strip(&painter, rect, &line);
                }
                if let Some(rect) = chords {
                    self.paint_chords_strip(&painter, rect, &line);
                }
                for (index, rect) in &lanes {
                    self.paint_marks_lane(&painter, *rect, *index, &line);
                }
                if let Some(rect) = spectrum {
                    self.paint_spectrum(&painter, rect, &line, self.zoom, true);
                }

                // The canvas: same interaction as the other arrangements, on one line.
                let response = ui.interact(
                    wave,
                    ui.scope_id().with("strip-canvas"),
                    Sense::click_and_drag(),
                );
                self.canvas_rect = wave;
                self.canvas_width = (wave.width() - self.gutter()).max(1.0);
                self.canvas_height = wave.height();
                self.strips_wheel(ui, response.hovered(), wave);
                self.wave_input(&response, &view);
                self.paint_waveform(ui, wave, &view);

                // The strips obey the same wheel and drag as the canvas, not the other way.
                let strip_hit = ui.input(|i| i.pointer.hover_pos()).is_some_and(|pos| {
                    structure.is_some_and(|rect| rect.contains(pos))
                        || chords.is_some_and(|rect| rect.contains(pos))
                        || lanes.iter().any(|(_, rect)| rect.contains(pos))
                        || spectrum.is_some_and(|rect| rect.contains(pos))
                        || ruler.contains(pos)
                });
                if strip_hit && ui.input(|i| i.pointer.primary_clicked()) {
                    // Clicking any strip seeks: the strips are one axis with the canvas.
                    if let Some(pos) = ui.input(|i| i.pointer.hover_pos()) {
                        let t = layout::x_to_time(pos.x - wave_left, &line, self.zoom);
                        self.seek(t);
                    }
                }
            });
    }

    /// The strips have no vertical scroll to give the wheel, so the wheel pans the window and
    /// ctrl+wheel zooms it. This is the horizontal offset the stacked model does not have.
    fn strips_wheel(&mut self, ui: &egui::Ui, hovered: bool, rect: Rect) {
        if !hovered {
            return;
        }
        let (scroll, ctrl_scroll, ctrl) = ui.input(|i| {
            let mut scroll = 0.0;
            let mut ctrl_scroll = 0.0;
            for event in &i.events {
                if let egui::Event::MouseWheel {
                    unit,
                    delta,
                    modifiers,
                    ..
                } = event
                {
                    let scale = match unit {
                        egui::MouseWheelUnit::Point => 1.0,
                        egui::MouseWheelUnit::Line => 24.0,
                        egui::MouseWheelUnit::Page => 200.0,
                    };
                    if modifiers.ctrl || modifiers.command {
                        ctrl_scroll += delta.y * scale;
                    } else {
                        scroll += delta.y * scale;
                    }
                }
            }
            (scroll, ctrl_scroll, i.modifiers.ctrl || i.modifiers.command)
        });
        let (region_start, region_end) = self.region();
        let region_span = (region_end - region_start).max(1e-3);
        let usable = (rect.width() - self.gutter()).max(1.0);
        if ctrl || ctrl_scroll != 0.0 {
            // The pointer is over one instant: keep it under the pointer when the zoom changes.
            let anchor = ui.input(|i| i.pointer.hover_pos()).map(|pos| {
                let before = self.strip_offset
                    + f64::from((pos.x - rect.left() - self.gutter()).max(0.0) / self.zoom);
                (pos.x, before)
            });
            let factor = if ctrl_scroll != 0.0 {
                (ctrl_scroll * 0.002).exp()
            } else {
                1.0
            };
            self.zoom = (self.zoom * factor).clamp(1e-3, 1.0e6);
            self.clamp_zoom();
            if let Some((x, time)) = anchor {
                let window = ((usable / self.zoom.max(1e-3)) as f64).min(region_span);
                self.strip_offset = (time
                    - f64::from((x - rect.left() - self.gutter()).max(0.0)) / f64::from(self.zoom))
                .clamp(0.0, (region_span - window).max(0.0));
            }
            ui.ctx().request_repaint();
        } else if scroll != 0.0 {
            let window = ((usable / self.zoom.max(1e-3)) as f64).min(region_span);
            let step = f64::from(scroll) / f64::from(self.zoom.max(1e-3)) * 0.5;
            self.strip_offset =
                (self.strip_offset - step).clamp(0.0, (region_span - window).max(0.0));
            self.follow_playhead = false;
            ui.ctx().request_repaint();
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn paint_headers(
        &self,
        painter: &egui::Painter,
        full: Rect,
        header_w: f32,
        structure: &Option<Rect>,
        chords: &Option<Rect>,
        lanes: &[(usize, Rect)],
        spectrum: Option<Rect>,
    ) {
        let p = self.palette();
        if header_w <= 0.0 {
            return;
        }
        let column = Rect::from_min_size(full.min, vec2(header_w, full.height()));
        painter.rect_filled(column, 0.0, p.panel);
        painter.line_segment(
            [
                pos2(column.right(), full.top()),
                pos2(column.right(), full.bottom()),
            ],
            Stroke::new(1.0, p.line_edge),
        );
        let row = |rect: Rect, label: &str, dim: bool| {
            painter.text(
                pos2(column.left() + 10.0, rect.center().y),
                Align2::LEFT_CENTER,
                label,
                FontId::proportional(10.5),
                if dim { p.text_dim } else { p.text },
            );
        };
        if let Some(rect) = structure {
            row(*rect, "Structure", false);
        }
        if let Some(rect) = chords {
            row(*rect, "Chords", false);
        }
        row(
            Rect::from_min_max(
                pos2(
                    full.left(),
                    structure.map_or(full.top() + 17.0, |r| r.top()),
                ),
                pos2(
                    full.left(),
                    lanes.first().map_or(full.bottom(), |(_, r)| r.top()),
                ),
            ),
            "Waveform",
            false,
        );
        for (index, rect) in lanes {
            row(*rect, &self.layers[*index].name, false);
        }
        if let Some(rect) = spectrum {
            row(rect, "Spectrum", true);
        }
        painter.text(
            pos2(full.left() + 10.0, full.top() + 8.0),
            Align2::LEFT_CENTER,
            "one line · wheel pans",
            FontId::proportional(9.0),
            p.text_dim,
        );
    }

    fn paint_ruler(
        &self,
        painter: &egui::Painter,
        rect: Rect,
        left: f32,
        line: &Line,
        usable: f32,
    ) {
        let p = self.palette();
        painter.rect_filled(rect, 0.0, p.panel);
        let step_seconds = [0.5, 1.0, 2.0, 5.0, 10.0, 15.0, 30.0, 60.0, 120.0]
            .into_iter()
            .find(|step| f64::from(usable) / f64::from(self.zoom) / step <= 12.0)
            .unwrap_or(240.0);
        let mut t = (line.start / step_seconds).ceil() * step_seconds;
        while t < line.end {
            let x = left + layout::time_to_x(t, line, self.zoom);
            if x >= left && x <= rect.right() {
                painter.line_segment(
                    [pos2(x, rect.top()), pos2(x, rect.bottom())],
                    Stroke::new(1.0, p.line_edge),
                );
                painter.text(
                    pos2(x + 3.0, rect.center().y),
                    Align2::LEFT_CENTER,
                    layout::timecode(t),
                    FontId::monospace(8.5),
                    p.text_dim,
                );
            }
            t += step_seconds;
        }
    }

    fn paint_parts_strip(&self, painter: &egui::Painter, rect: Rect, line: &Line) {
        let p = self.palette();
        painter.rect_filled(rect, 0.0, p.surface);
        let first = self
            .structure
            .occurrences
            .partition_point(|occurrence| occurrence.start <= line.start)
            .saturating_sub(1);
        for index in first..self.structure.occurrences.len() {
            let occurrence = &self.structure.occurrences[index];
            if occurrence.start >= line.end {
                break;
            }
            let lo = occurrence.start.max(line.start);
            let hi = self.structure.end_of(index).min(line.end);
            if hi <= lo {
                continue;
            }
            let x1 = rect.left() + layout::time_to_x(lo, line, self.zoom);
            let x2 = rect.left() + layout::time_to_x(hi, line, self.zoom);
            let colour = self.structure.color_of(index);
            let ignored = self.structure.is_ignored(index);
            painter.rect_filled(
                Rect::from_min_max(
                    pos2(x1 + 1.0, rect.top() + 1.0),
                    pos2((x2 - 1.0).max(x1 + 2.0), rect.bottom() - 1.0),
                ),
                CornerRadius::same(2),
                if ignored { alpha(colour, 120) } else { colour },
            );
            let name = &self.structure.parts[occurrence.part].name;
            if x2 - x1 > 30.0 {
                painter.text(
                    pos2(x1 + 6.0, rect.center().y),
                    Align2::LEFT_CENTER,
                    name,
                    FontId::proportional(10.0),
                    contrasting_text(colour),
                );
            }
        }
    }

    fn paint_chords_strip(&self, painter: &egui::Painter, rect: Rect, line: &Line) {
        let p = self.palette();
        painter.rect_filled(rect, 0.0, p.panel);
        for chord in &self.chords {
            if chord.end <= line.start || chord.start >= line.end {
                continue;
            }
            let lo = chord.start.max(line.start);
            let hi = chord.end.min(line.end);
            let x1 = rect.left() + layout::time_to_x(lo, line, self.zoom);
            let x2 = rect.left() + layout::time_to_x(hi, line, self.zoom);
            painter.line_segment(
                [pos2(x1, rect.top() + 1.0), pos2(x1, rect.bottom() - 1.0)],
                Stroke::new(1.0, p.line_edge),
            );
            if x2 - x1 > 22.0 {
                painter.text(
                    pos2(x1 + 4.0, rect.center().y),
                    Align2::LEFT_CENTER,
                    &chord.label,
                    FontId::monospace(9.0),
                    p.text,
                );
            }
        }
    }

    fn paint_marks_lane(
        &self,
        painter: &egui::Painter,
        rect: Rect,
        layer_index: usize,
        line: &Line,
    ) {
        let p = self.palette();
        let layer = &self.layers[layer_index];
        painter.rect_filled(rect, 0.0, p.panel);
        painter.line_segment(
            [
                pos2(rect.left(), rect.bottom()),
                pos2(rect.right(), rect.bottom()),
            ],
            Stroke::new(1.0, p.line_edge),
        );
        let y = rect.center().y;
        painter.line_segment(
            [pos2(rect.left(), y), pos2(rect.right(), y)],
            Stroke::new(1.0, alpha(layer.color, 60)),
        );
        for mark in &layer.marks {
            if *mark < line.start || *mark >= line.end {
                continue;
            }
            let x = rect.left() + layout::time_to_x(*mark, line, self.zoom);
            painter.circle_filled(pos2(x, y), 2.6, layer.color);
        }
    }

    pub(super) fn paint_spectrum(
        &self,
        painter: &egui::Painter,
        rect: Rect,
        line: &Line,
        zoom: f32,
        label: bool,
    ) {
        let p = self.palette();
        painter.rect_filled(rect, 0.0, p.surface);
        let step = 3.0;
        let mut x = rect.left();
        while x < rect.right() {
            let t = layout::x_to_time(x - rect.left(), line, zoom);
            for band in 0..4 {
                let noise = (hash((t * 2.0).max(0.0) as usize, band) % 1000) as f32 / 1000.0;
                let y = rect.bottom() - (0.08 + 0.84 * noise) * rect.height();
                // A muted ramp: the spectrum is a later concern, drawn only to be measured.
                let colour = Color32::from_rgb(
                    (26.0 + 90.0 * noise) as u8,
                    (46.0 + 100.0 * (1.0 - noise)) as u8,
                    (86.0 + 70.0 * noise) as u8,
                );
                painter.circle_filled(pos2(x, y), 0.8 + 1.2 * noise, alpha(colour, 170));
            }
            x += step;
        }
        if label {
            painter.text(
                pos2(rect.left() + 4.0, rect.top() + 2.0),
                Align2::LEFT_TOP,
                "fake spectrogram — out of v1, shown for its height",
                FontId::proportional(8.5),
                p.text_dim,
            );
        }
    }

    // ---------------------------------------------------------- ateliers

    pub fn ateliers_frame(&mut self, ui: &mut egui::Ui) {
        let p = self.palette();
        self.rail(ui);
        match self.atelier {
            Atelier::Marking => {
                egui::CentralPanel::default()
                    .frame(egui::Frame::new().fill(p.bg))
                    .show(ui, |ui| self.waveform(ui));
            }
            Atelier::Transcription => {
                egui::Panel::top("atelier-canvas")
                    .resizable(true)
                    .default_size(210.0)
                    .min_size(96.0)
                    .frame(egui::Frame::new().fill(p.bg))
                    .show(ui, |ui| self.waveform(ui));
                egui::Panel::bottom("minibuffer")
                    .exact_size(30.0)
                    .frame(
                        egui::Frame::new()
                            .fill(p.panel)
                            .inner_margin(egui::Margin::symmetric(10, 5)),
                    )
                    .show(ui, |ui| self.minibuffer(ui));
                egui::CentralPanel::default()
                    .frame(
                        egui::Frame::new()
                            .fill(p.bg)
                            .inner_margin(egui::Margin::symmetric(14, 8)),
                    )
                    .show(ui, |ui| self.notes_document(ui));
            }
        }
    }

    fn notes_document(&mut self, ui: &mut egui::Ui) {
        let p = self.palette();
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new("NOTES").size(9.0).color(p.text_dim));
            ui.separator();
            ui.label(
                egui::RichText::new(format!(
                    "{} entries · the notes follow the structure, none is stored",
                    self.notes.len()
                ))
                .size(10.0)
                .color(p.text_dim),
            );
        });
        ui.separator();
        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                let count = self.notes.len();
                let mut seek_to = None;
                for index in 0..count {
                    let (time, part, chord, text) = {
                        let note = &self.notes[index];
                        (
                            note.time,
                            note.part.clone(),
                            note.chord.clone(),
                            note.text.clone(),
                        )
                    };
                    let near = self
                        .session
                        .selection
                        .is_some_and(|(a, b)| time >= a && time <= b);
                    let playing = time <= self.session.playhead
                        && self
                            .notes
                            .get(index + 1)
                            .is_none_or(|next| self.session.playhead < next.time);
                    let mut rich = egui::RichText::new(format!(
                        "{:>7}   {:<6} {:<7} {}",
                        layout::timecode(time),
                        part,
                        chord,
                        text
                    ))
                    .size(11.0)
                    .monospace();
                    if playing {
                        rich = rich.color(p.playhead).strong();
                    } else if near {
                        rich = rich.color(p.loop_colour);
                    } else {
                        rich = rich.color(p.text);
                    }
                    let label = ui.add(egui::Label::new(rich).sense(Sense::click()));
                    if label.clicked() {
                        seek_to = Some(time);
                    }
                }
                if let Some(time) = seek_to {
                    self.seek(time);
                }
            });
    }

    /// A chord row inside one line: the labels sit at the instant they start, the way a chord
    /// chart reads over the bar, and they are clipped to the line like everything else.
    pub(super) fn paint_chord_row(
        &self,
        painter: &egui::Painter,
        rect: Rect,
        line: &Line,
        zoom: f32,
    ) {
        let p = self.palette();
        painter.rect_filled(rect, 0.0, p.surface);
        painter.line_segment(
            [
                pos2(rect.left(), rect.bottom() - 0.5),
                pos2(rect.right(), rect.bottom() - 0.5),
            ],
            Stroke::new(1.0, alpha(p.line_edge, 160)),
        );
        for chord in &self.chords {
            if chord.end <= line.start || chord.start >= line.end {
                continue;
            }
            let lo = chord.start.max(line.start);
            let hi = chord.end.min(line.end);
            let x1 = rect.left() + layout::time_to_x(lo, line, zoom);
            let x2 = rect.left() + layout::time_to_x(hi, line, zoom);
            if x2 - x1 > 20.0 {
                painter.text(
                    pos2(x1 + 3.0, rect.center().y),
                    Align2::LEFT_CENTER,
                    &chord.label,
                    FontId::monospace(8.5),
                    alpha(p.text, 220),
                );
            }
        }
    }

    /// Marks in a row of their own, below the waveform: the active layer only, because a line
    /// has one row and a stack of layers would need one row each.
    pub(super) fn paint_marks_row(
        &self,
        painter: &egui::Painter,
        rect: Rect,
        line: &Line,
        zoom: f32,
    ) {
        let p = self.palette();
        painter.rect_filled(rect, 0.0, p.surface);
        let Some(layer) = self.layers.get(self.active_layer) else {
            return;
        };
        let y = rect.center().y;
        painter.line_segment(
            [pos2(rect.left(), y), pos2(rect.right(), y)],
            Stroke::new(1.0, alpha(layer.color, 70)),
        );
        for mark in &layer.marks {
            if *mark < line.start || *mark >= line.end {
                continue;
            }
            let x = rect.left() + layout::time_to_x(*mark, line, zoom);
            painter.circle_filled(pos2(x, y), 2.4, layer.color);
        }
    }

    fn minibuffer(&mut self, ui: &mut egui::Ui) {
        let p = self.palette();
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new(":").size(12.0).color(p.text_dim));
            let field = ui.add(
                egui::TextEdit::singleline(&mut self.palette_query)
                    .hint_text("command — write to filter, enter to run: z loop i m f tab")
                    .desired_width(340.0)
                    .text_color(p.text),
            );
            if !field.has_focus() && self.palette_query.is_empty() {
                field.request_focus();
            }
            if field.changed() {
                self.palette_cursor = 0;
            }
            let matches = self.matching_commands();
            if let Some(command) = matches.get(self.palette_cursor) {
                ui.label(
                    egui::RichText::new(format!("→ {}", command.label()))
                        .size(10.0)
                        .color(p.text),
                );
            }
        });
    }

    pub fn matching_commands(&self) -> Vec<Command> {
        let query = self.palette_query.trim().to_lowercase();
        Command::ALL
            .into_iter()
            .filter(|command| query.is_empty() || command.label().to_lowercase().contains(&query))
            .collect()
    }

    /// The command surface. In the strips and the canvas arrangements it is an overlay; in the
    /// transcription atelier the minibuffer is already there, so it is not drawn twice.
    pub fn command_palette(&mut self, ctx: &egui::Context) {
        if !self.palette_open {
            return;
        }
        if self.layout == Layout::Ateliers && self.atelier == Atelier::Transcription {
            return;
        }
        let p = self.palette();
        let mut close = false;
        #[allow(deprecated)]
        egui::Area::new(egui::Id::new("command-palette"))
            .anchor(Align2::CENTER_TOP, vec2(0.0, 96.0))
            .order(egui::Order::Foreground)
            .show(ctx, |ui| {
                egui::Frame::new()
                    .fill(alpha(p.panel, 250))
                    .stroke(Stroke::new(1.0, p.line_edge))
                    .corner_radius(CornerRadius::same(8))
                    .inner_margin(egui::Margin::symmetric(12, 10))
                    .show(ui, |ui| {
                        ui.set_width(420.0);
                        let field = ui.add(
                            egui::TextEdit::singleline(&mut self.palette_query)
                                .hint_text("command")
                                .desired_width(f32::INFINITY),
                        );
                        if !field.has_focus() {
                            field.request_focus();
                        }
                        if field.changed() {
                            self.palette_cursor = 0;
                        }
                        ui.add_space(6.0);
                        let matches = self.matching_commands();
                        if matches.is_empty() {
                            ui.label(
                                egui::RichText::new("no command")
                                    .size(11.0)
                                    .color(p.text_dim),
                            );
                        }
                        for (index, command) in matches.iter().enumerate() {
                            let selected = index == self.palette_cursor;
                            let row = ui.horizontal(|ui| {
                                ui.add_space(4.0);
                                ui.label(
                                    egui::RichText::new(command.label())
                                        .size(12.0)
                                        .color(p.text),
                                );
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        ui.label(
                                            egui::RichText::new(command.shortcut())
                                                .size(10.0)
                                                .color(p.text_dim),
                                        );
                                    },
                                );
                            });
                            let row = row.response.interact(Sense::click());
                            if selected {
                                ui.painter().rect_filled(
                                    row.rect.expand2(vec2(6.0, 2.0)),
                                    CornerRadius::same(4),
                                    alpha(p.selection, 40),
                                );
                            }
                            if row.clicked() {
                                self.run_command(*command, ctx);
                                close = true;
                            }
                        }
                        ui.add_space(2.0);
                        ui.label(
                            egui::RichText::new("↑ ↓  enter  esc")
                                .size(9.0)
                                .color(p.text_dim),
                        );
                    });
            });
        if close {
            self.palette_open = false;
            self.palette_query.clear();
        }
    }

    /// Keys the palette and the minibuffer own while they are open: everything else is off.
    pub fn palette_keys(&mut self, ctx: &egui::Context) {
        let matches = self.matching_commands().len();
        ctx.input(|i| {
            for event in &i.events {
                if let egui::Event::Key {
                    key,
                    pressed: true,
                    modifiers,
                    ..
                } = event
                {
                    match key {
                        egui::Key::Escape => self.palette_open = false,
                        egui::Key::ArrowDown => {
                            if matches > 0 {
                                self.palette_cursor = (self.palette_cursor + 1) % matches;
                            }
                        }
                        egui::Key::ArrowUp => {
                            if matches > 0 {
                                self.palette_cursor = (self.palette_cursor + matches - 1) % matches;
                            }
                        }
                        egui::Key::Enter if !modifiers.shift => {
                            if let Some(command) =
                                self.matching_commands().get(self.palette_cursor).copied()
                            {
                                self.palette_cursor = 0;
                                self.palette_query.clear();
                                if self.layout == Layout::Ateliers
                                    && self.atelier == Atelier::Transcription
                                {
                                    // The minibuffer stays open for the next command.
                                } else {
                                    self.palette_open = false;
                                }
                                self.run_command(command, ctx);
                            }
                        }
                        _ => {}
                    }
                }
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn app() -> Prototype {
        let mut app = Prototype::new(crate::peaks::synthetic(120.0, 1));
        app.opened = true;
        app.show_help = false;
        app
    }

    #[test]
    fn the_palette_filters_on_the_command_label() {
        let mut app = app();
        app.palette_query.clear();
        assert_eq!(app.matching_commands().len(), Command::ALL.len());
        app.palette_query = "zoom".into();
        let matched = app.matching_commands();
        assert_eq!(matched.len(), 1);
        assert_eq!(matched[0], Command::ZoomSelection);
        app.palette_query = "nonsense".into();
        assert!(app.matching_commands().is_empty());
    }

    #[test]
    fn the_strips_need_one_line_and_a_horizontal_window() {
        let mut app = app();
        app.set_layout(Layout::Strips);
        app.zoom = 200.0;
        app.strip_offset = 4.0;
        let (start, end) = app.region();
        assert!(end > start);
        // The window is what the zoom allows, clamped to the region.
        let span = (1200.0 / app.zoom) as f64;
        assert!(span < end - start);
        assert!(app.strip_offset >= 0.0 && app.strip_offset + span <= end - start + 1e-6);
    }

    #[test]
    fn the_chord_grid_covers_the_musical_part_of_the_piece() {
        let app = app();
        let mut covered = 0.0;
        let mut previous = 0.0;
        for chord in &app.chords {
            assert!(chord.end > chord.start);
            assert!(chord.start >= previous - 1e-9);
            previous = chord.start;
            covered += chord.end - chord.start;
        }
        let ignored: f64 = (0..app.structure.occurrences.len())
            .filter(|index| app.structure.is_ignored(*index))
            .map(|index| app.structure.end_of(index) - app.structure.occurrences[index].start)
            .sum();
        let musical = app.structure.duration() - ignored;
        assert!(
            (covered - musical).abs() < 2.0,
            "covered {covered} of {musical}"
        );
    }

    #[test]
    fn the_notes_follow_the_playhead_order() {
        let app = app();
        assert!(!app.notes.is_empty());
        for pair in app.notes.windows(2) {
            assert!(pair[0].time <= pair[1].time);
        }
    }
}
