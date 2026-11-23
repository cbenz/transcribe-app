//! Ticket 09 — how the workspace is arranged.
//!
//! The canvas is one surface with two views:
//!
//! - `Fit` — the whole piece as stacked lines at one global time scale (ticket 08). This is the
//!   default and the only view that shows the piece whole.
//! - `Detail` — one line with a free horizontal window: the wheel pans, `ctrl+wheel` zooms. It
//!   is what "mono-line" means here, and the only thing it adds over `Fit` at a large line
//!   height is that the window can be narrower than the piece. Without a horizontal offset the
//!   two views would be the same canvas at different zoom.
//!
//! Around the canvas: the tracks. There is no separate track area. In both views the extra
//! tracks are rows **inside each line** — a chord row above the waveform, a spectrum row below
//! it — because a strip above a stacked canvas cannot stay aligned with it. The structure keeps
//! living inside the block where ticket 08 put it.
//!
//! The document is a **panel**, not a mode: a right-hand split, or a bottom split, that holds
//! the written form of the piece — one block per part, its chords at their free timecodes, its
//! notes — while the order the parts are played in sits in the margin. The panel is where a
//! marks or structure editor will live (ticket 16); the mode version of the same idea, an
//! atelier that replaces the canvas, is what this pass dropped.
//!
//! Demo content (chords, notes) is generated: the prototype judges a layout, not a project file.

use super::*;

// ------------------------------------------------------------------ arrangement

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Canvas {
    Fit,
    Detail,
}

impl Canvas {
    pub fn all() -> [Canvas; 2] {
        [Canvas::Fit, Canvas::Detail]
    }

    pub fn label(self) -> &'static str {
        match self {
            Canvas::Fit => "Fit piece",
            Canvas::Detail => "Mono-line",
        }
    }

    pub fn hint(self) -> &'static str {
        match self {
            Canvas::Fit => {
                "The whole piece as stacked lines at one time scale, the ticket 08 view. \n\
                 Use it for the overview and for any work that keeps the piece in sight."
            }
            Canvas::Detail => {
                "One line with a free window: the wheel pans horizontally, ctrl+wheel zooms. \n\
                 The window follows the playhead; nothing wraps, so a long piece is a window."
            }
        }
    }
}

/// Where the written form lives. `Off` is there to measure what the panel costs.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DocPanel {
    Off,
    Right,
    Bottom,
}

impl DocPanel {
    pub fn all() -> [DocPanel; 3] {
        [DocPanel::Off, DocPanel::Right, DocPanel::Bottom]
    }

    pub fn label(self) -> &'static str {
        match self {
            DocPanel::Off => "off",
            DocPanel::Right => "right",
            DocPanel::Bottom => "bottom",
        }
    }

    pub fn hint(self) -> &'static str {
        match self {
            DocPanel::Off => "The canvas alone, for the baseline.",
            DocPanel::Right => {
                "A right-hand split: the piece keeps its width, the document takes the height \
                 beside it. The shape a marks or structure editor can reuse."
            }
            DocPanel::Bottom => {
                "A bottom split: the piece keeps the height, the document gets long lines and \
                 little of them."
            }
        }
    }
}

/// Window sizes the views are judged at. The multi-line waveform wants height, so the small
/// preset is the actual test.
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

// ------------------------------------------------------------------ rows

/// Which rows live inside each line. A row costs its height on every line at once, so the chord
/// row is off by default and turned on to be judged.
#[derive(Clone, Copy, Debug)]
pub struct Tracks {
    pub chords: bool,
    pub chord_h: f32,
}

impl Default for Tracks {
    fn default() -> Self {
        Self {
            chords: false,
            chord_h: 16.0,
        }
    }
}

impl Tracks {
    /// Rows the canvas has to reserve above the waveform inside each line.
    pub fn per_line_top(&self) -> f32 {
        if self.chords { self.chord_h } else { 0.0 }
    }
}

/// What the pointer is on, in the panel or on the canvas. One value for the whole window, so a
/// hover in one place can light the same thing up in the other.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Hover {
    /// A part, from its header in the panel.
    Part(usize),
    /// One pass of a part, from the canvas.
    Occurrence(usize),
    /// A chord attack of a part.
    Chord(usize, usize),
    /// A mark of a layer.
    Mark(usize, usize),
}

impl Hover {
    /// The part this hover belongs to, when it has one: the panel groups by part.
    pub fn part(self, structure: &Structure) -> Option<usize> {
        match self {
            Hover::Part(part) => Some(part),
            Hover::Occurrence(index) => structure.occurrences.get(index).map(|it| it.part),
            Hover::Chord(part, _) => Some(part),
            Hover::Mark(_, _) => None,
        }
    }
}

/// What the document panel shows. The dock is one; the views inside it are the question.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DocView {
    /// The written form: one block per part, its chords, its notes, the order in the margin.
    Structure,
    /// The layers and their marks, as the panel of the archived Transcrinote did.
    Marks,
}

impl DocView {
    pub fn all() -> [DocView; 2] {
        [DocView::Structure, DocView::Marks]
    }

    pub fn label(self) -> &'static str {
        match self {
            DocView::Structure => "structure",
            DocView::Marks => "marks",
        }
    }

    pub fn hint(self) -> &'static str {
        match self {
            DocView::Structure => {
                "The written form: parts, their chords and notes, the play order in the margin."
            }
            DocView::Marks => {
                "The layers and their marks, one block per layer, each in its own colour. \
                 The editing gestures stay in ticket 16."
            }
        }
    }
}

// ------------------------------------------------------------------ demo content

/// A note of the written form: anchored on a part, not on an occurrence, so the same A carries
/// the same note every time it comes round.
pub struct NoteEntry {
    pub part: usize,
    pub offset: f64,
    pub text: String,
}

/// Demo labels for the marks, generated from the layer and the mark index: the prototype has no
/// project file, so a mark's label is content like the notes are.
pub fn demo_mark_label(layer: usize, index: usize) -> Option<&'static str> {
    const PHRASES: [&str; 8] = [
        "head",
        "turnaround",
        "run",
        "held note",
        "stop-time",
        "the lick",
        "vamp",
        "coda",
    ];
    const HARD: [&str; 4] = [
        "the chord is unclear",
        "double octave?",
        "check the bass",
        "voicing",
    ];
    match layer {
        0 => Some(PHRASES[index % PHRASES.len()]),
        1 => Some(HARD[index % HARD.len()]),
        _ => None,
    }
}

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

pub fn demo_notes(structure: &Structure) -> Vec<NoteEntry> {
    let mut notes = Vec::new();
    for (index, part) in structure.parts.iter().enumerate() {
        if part.name == "Ignored" || part.nominal < 3.0 {
            continue;
        }
        let count = ((part.nominal / 9.0) as usize).clamp(1, 3);
        for k in 0..count {
            let offset = part.nominal * ((k as f64 + 0.37) / count as f64);
            notes.push(NoteEntry {
                part: index,
                offset: (offset * 10.0).round() / 10.0,
                text: NOTE_TEXTS[(hash(index, k) as usize) % NOTE_TEXTS.len()].to_owned(),
            });
        }
    }
    notes
}

// ------------------------------------------------------------------ commands

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Command {
    Fit,
    Detail,
    ZoomSelection,
    LoopSelection,
    Isolate,
    AddMark,
    PanelRight,
    PanelBottom,
    PanelOff,
    Help,
    ScreenWide,
    ScreenLaptop13,
    ScreenDense,
}

impl Command {
    pub const ALL: [Command; 13] = [
        Command::Fit,
        Command::Detail,
        Command::ZoomSelection,
        Command::LoopSelection,
        Command::Isolate,
        Command::AddMark,
        Command::PanelRight,
        Command::PanelBottom,
        Command::PanelOff,
        Command::Help,
        Command::ScreenWide,
        Command::ScreenLaptop13,
        Command::ScreenDense,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Command::Fit => "Canvas: fit the piece",
            Command::Detail => "Canvas: mono-line window",
            Command::ZoomSelection => "Zoom the selection to one line",
            Command::LoopSelection => "Loop the selection",
            Command::Isolate => "Isolate the selection",
            Command::AddMark => "Add a mark at the playhead",
            Command::PanelRight => "Panel: document on the right",
            Command::PanelBottom => "Panel: document at the bottom",
            Command::PanelOff => "Panel: off",
            Command::Help => "Help",
            Command::ScreenWide => "Window: 1440×900",
            Command::ScreenLaptop13 => "Window: 13\" 1280×800",
            Command::ScreenDense => "Window: 13\" dense 1024×640",
        }
    }

    pub fn shortcut(self) -> &'static str {
        match self {
            Command::Fit => "tab",
            Command::Detail => "tab",
            Command::ZoomSelection => "z",
            Command::LoopSelection => "l",
            Command::Isolate => "i",
            Command::AddMark => "m",
            Command::PanelRight => "alt+2",
            Command::PanelBottom => "alt+3",
            Command::PanelOff => "alt+1",
            Command::Help => "h",
            Command::ScreenWide | Command::ScreenLaptop13 | Command::ScreenDense => "—",
        }
    }
}

impl Prototype {
    /// A layer is drawn and listed when it is visible; `only` hides the others without touching
    /// their own switch.
    pub(super) fn layer_visible(&self, index: usize) -> bool {
        self.layers.get(index).is_some_and(|layer| layer.visible)
            && self.solo_layer.is_none_or(|solo| solo == index)
    }

    /// The colour a part is drawn with: its palette hue, or one discreet neutral when the user
    /// hides the part colours to concentrate on the marks.
    pub(super) fn part_colour(&self, occurrence: usize) -> Color32 {
        if self.part_colours {
            self.structure.color_of(occurrence)
        } else {
            self.palette().line_edge
        }
    }

    pub fn run_command(&mut self, command: Command, ctx: &egui::Context) {
        match command {
            Command::Fit => self.set_canvas(Canvas::Fit),
            Command::Detail => self.set_canvas(Canvas::Detail),
            Command::ZoomSelection => self.zoom_to_range(),
            Command::LoopSelection => self.loop_from_selection(),
            Command::Isolate => self.toggle_isolate(),
            Command::AddMark => self.add_mark(),
            Command::PanelRight => self.panel = DocPanel::Right,
            Command::PanelBottom => self.panel = DocPanel::Bottom,
            Command::PanelOff => self.panel = DocPanel::Off,
            Command::Help => self.show_help = !self.show_help,
            Command::ScreenWide => apply_screen(ctx, Screen::Wide),
            Command::ScreenLaptop13 => apply_screen(ctx, Screen::Laptop13),
            Command::ScreenDense => apply_screen(ctx, Screen::Dense),
        }
    }

    pub fn set_canvas(&mut self, canvas: Canvas) {
        if self.canvas == canvas {
            return;
        }
        self.canvas = canvas;
        self.scroll = 0.0;
        self.scroll_shown = 0.0;
        self.scroll_velocity = 0.0;
        if canvas == Canvas::Fit {
            self.opened = false;
        }
    }

    /// Chords of one occurrence, in absolute time: each chord holds until the next one, and
    /// the last holds to the end of the pass. A part shorter than its grid drops the chords
    /// that fall outside it.
    pub(super) fn occurrence_chords(&self, index: usize) -> Vec<(usize, f64, f64, &str)> {
        let occurrence = &self.structure.occurrences[index];
        let part = &self.structure.parts[occurrence.part];
        let end = self.structure.end_of(index);
        let mut chords = Vec::new();
        for (position, chord) in part.chords.iter().enumerate() {
            let start = occurrence.start + chord.offset;
            let stop = part
                .chords
                .get(position + 1)
                .map_or(end, |next| occurrence.start + next.offset)
                .min(end);
            if stop > start && start < end {
                chords.push((position, start, stop, chord.label.as_str()));
            }
        }
        chords
    }

    /// What is under the pointer on the canvas: a chord in the chord row, a mark's bead, or the
    /// part's card. Called once a frame, before the panel of the next frame reads it.
    pub(super) fn hover_on_canvas(&mut self, ui: &egui::Ui, view: &View, rect: Rect) {
        let Some(pos) = ui.input(|i| i.pointer.hover_pos()) else {
            return;
        };
        if !rect.contains(pos) {
            return;
        }
        let row = ((pos.y - rect.top() + view.scroll) / view.line_height).floor();
        if row < 0.0 {
            return;
        }
        let Some(line) = view.lines.get(row as usize) else {
            return;
        };
        let row_top = rect.top() + row * view.line_height - view.scroll;
        let time = layout::x_to_time(pos.x - view.wave.left(), line, view.zoom);
        let (region_start, region_end) = self.region();
        if time < region_start || time > region_end {
            return;
        }
        // The chord row: the part at that instant, and the chord holding at that instant.
        let chord_row = self.tracks.per_line_top();
        if chord_row > 0.0 && pos.y < row_top + 1.0 + chord_row {
            if let Some(occurrence) = self.structure.occurrence_at(time) {
                let part = self.structure.occurrences[occurrence].part;
                for (index, start, stop, _) in self.occurrence_chords(occurrence) {
                    if time >= start && time < stop {
                        self.hover = Some(Hover::Chord(part, index));
                        return;
                    }
                }
            }
            return;
        }
        // A mark's bead wins over the card it sits on.
        for (layer_index, layer) in self.layers.iter().enumerate() {
            if !self.layer_visible(layer_index) {
                continue;
            }
            for (mark_index, mark) in layer.marks.iter().enumerate() {
                if *mark < line.start || *mark >= line.end {
                    continue;
                }
                let x = view.wave.left() + layout::time_to_x(*mark, line, view.zoom);
                if (pos.x - x).abs() <= 6.0 {
                    self.hover = Some(Hover::Mark(layer_index, mark_index));
                    return;
                }
            }
        }
        if let Some(index) = self.structure.occurrence_at(time) {
            self.hover = Some(Hover::Occurrence(index));
        }
    }

    /// Seek to an offset inside a part: the occurrence nearest the playhead, so clicking a note
    /// in the document lands where the user already is in the piece.
    fn seek_in_part(&mut self, part: usize, offset: f64) {
        let playhead = self.session.playhead;
        let best = self
            .structure
            .occurrences
            .iter()
            .enumerate()
            .filter(|(_, occurrence)| occurrence.part == part)
            .map(|(index, occurrence)| (occurrence.start + offset, index))
            .min_by(|a, b| {
                (a.0 - playhead)
                    .abs()
                    .partial_cmp(&(b.0 - playhead).abs())
                    .expect("finite times")
            });
        if let Some((time, index)) = best {
            let time = time.min(self.structure.end_of(index));
            self.seek(time);
        }
    }
}

pub fn apply_screen(ctx: &egui::Context, screen: Screen) {
    ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(screen.size()));
}

// ------------------------------------------------------------------ the switches

impl Prototype {
    pub fn workspace_row(&mut self, ui: &mut egui::Ui) {
        let p = self.palette();
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new("WORKSPACE").size(9.0).color(p.text_dim));
            ui.separator();
            ui.label(egui::RichText::new("canvas").size(10.0).color(p.text_dim));
            for canvas in Canvas::all() {
                if ui
                    .selectable_label(self.canvas == canvas, canvas.label())
                    .on_hover_text(canvas.hint())
                    .clicked()
                {
                    self.set_canvas(canvas);
                }
            }
            ui.separator();
            ui.checkbox(&mut self.tracks.chords, "chords")
                .on_hover_text("A chord row above every line, at the timecodes the chords have");
            ui.checkbox(&mut self.part_colours, "part colours")
                .on_hover_text(
                    "Off: every part in one discreet neutral, so the marks are what stands out",
                );
            ui.separator();
            ui.label(egui::RichText::new("panel").size(10.0).color(p.text_dim));
            for panel in DocPanel::all() {
                if ui
                    .selectable_label(self.panel == panel, panel.label())
                    .on_hover_text(panel.hint())
                    .clicked()
                {
                    self.panel = panel;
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
}

// ------------------------------------------------------------------ mono-line canvas

impl Prototype {
    /// One line, one window. The wheel pans the window horizontally — the horizontal offset the
    /// stacked model does not have — and `ctrl+wheel` zooms it around the pointer.
    pub fn detail_canvas(&mut self, ui: &mut egui::Ui) {
        let p = self.palette();
        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(p.bg))
            .show(ui, |ui| {
                let available = ui.available_rect_before_wrap();
                // Leave the hint bar its strip: the canvas must not run under it.
                let rect = Rect::from_min_max(
                    available.min,
                    pos2(
                        available.right(),
                        (available.bottom() - 34.0).max(available.top() + 80.0),
                    ),
                );
                let (region_start, region_end) = self.region();
                let region_span = (region_end - region_start).max(1e-3);
                self.clamp_zoom();
                let wave_left = rect.left() + self.gutter();
                let usable = (rect.right() - wave_left).max(1.0);
                // A screenshot uses the canvas size of the frame it captures.
                if let Some(span) = self.capture_span.filter(|span| *span > 0.0) {
                    self.zoom = usable / span as f32;
                }
                let window = ((usable / self.zoom.max(1e-3)) as f64).min(region_span);
                let max_offset = (region_span - window).max(0.0);
                self.detail_offset = self.detail_offset.clamp(0.0, max_offset);
                let start = region_start + self.detail_offset;
                let line = layout::Line {
                    start,
                    end: start + window,
                    occurrence: self.structure.occurrence_at(start),
                };
                self.line_height = rect.height();
                let view = View {
                    wave: Rect::from_min_max(pos2(wave_left, rect.top()), rect.max),
                    lines: vec![line],
                    line_height: self.line_height,
                    scroll: 0.0,
                    zoom: self.zoom,
                };
                let response = ui.interact(
                    rect,
                    ui.scope_id().with("detail-canvas"),
                    Sense::click_and_drag(),
                );
                self.canvas_rect = rect;
                self.canvas_width = usable;
                self.canvas_height = rect.height();
                ui.painter().rect_filled(rect, 0.0, p.bg);
                self.detail_wheel(ui, response.hovered(), rect);
                self.hover_on_canvas(ui, &view, rect);
                self.wave_input(&response, &view);
                self.paint_waveform(ui, rect, &view);
            });
    }

    fn detail_wheel(&mut self, ui: &egui::Ui, hovered: bool, rect: Rect) {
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
                        // A mouse wheel gives y, a touchpad gives a two-finger pan as x and y.
                        // One line has a single axis, so both pan the window.
                        scroll += (delta.y + delta.x) * scale;
                    }
                }
            }
            (scroll, ctrl_scroll, i.modifiers.ctrl || i.modifiers.command)
        });
        let (region_start, region_end) = self.region();
        let region_span = (region_end - region_start).max(1e-3);
        let usable = (rect.width() - self.gutter()).max(1.0);
        let pointer = ui.input(|i| i.pointer.hover_pos());
        if ctrl || ctrl_scroll != 0.0 {
            let anchor = pointer.map(|pos| {
                (
                    pos.x,
                    self.detail_offset
                        + f64::from((pos.x - rect.left() - self.gutter()).max(0.0))
                            / f64::from(self.zoom.max(1e-3)),
                )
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
                self.detail_offset = (time
                    - f64::from((x - rect.left() - self.gutter()).max(0.0))
                        / f64::from(self.zoom.max(1e-3)))
                .clamp(0.0, (region_span - window).max(0.0));
            }
            ui.ctx().request_repaint();
        } else if scroll != 0.0 {
            let window = ((usable / self.zoom.max(1e-3)) as f64).min(region_span);
            let step = f64::from(scroll) / f64::from(self.zoom.max(1e-3)) * 0.5;
            self.detail_offset =
                (self.detail_offset - step).clamp(0.0, (region_span - window).max(0.0));
            self.follow_playhead = false;
            ui.ctx().request_repaint();
        }
    }
}

// ------------------------------------------------------------------ rows of a line

impl Prototype {
    /// The chord row of one line. Labels sit at the attack and a hairline under them carries to
    /// the next attack, because a chord holds until the next one and the attacks are free.
    pub(super) fn paint_chord_row(
        &self,
        painter: &egui::Painter,
        rect: Rect,
        line: &Line,
        zoom: f32,
    ) {
        let p = self.palette();
        painter.rect_filled(rect, 0.0, p.surface);
        // One divider above the chord row, none below: the chords belong to the block under
        // them, and a line between the two would cut them off from the music they name.
        painter.line_segment(
            [
                pos2(rect.left(), rect.top()),
                pos2(rect.right(), rect.top()),
            ],
            Stroke::new(1.0, alpha(p.line_edge, 200)),
        );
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
            for (chord_index, start, stop, label) in self.occurrence_chords(index) {
                if stop <= line.start || start >= line.end {
                    continue;
                }
                let lo = start.max(line.start);
                let hi = stop.min(line.end);
                let x1 = rect.left() + layout::time_to_x(lo, line, zoom);
                let x2 = rect.left() + layout::time_to_x(hi, line, zoom);
                if x2 - x1 > 18.0 {
                    // A chip behind the label: the chord row is now the top of the part's card,
                    // so the label has to read on whatever colour is under it.
                    let galley =
                        painter.layout_no_wrap(label.to_owned(), FontId::monospace(8.5), p.text);
                    let chip = Rect::from_min_size(
                        pos2(x1 + 3.0, rect.center().y - galley.size().y * 0.5 - 1.0),
                        galley.size() + vec2(4.0, 2.0),
                    );
                    painter.rect_filled(chip, CornerRadius::same(2), alpha(p.surface, 205));
                    painter.galley(chip.min + vec2(2.0, 1.0), galley, p.text);
                    // The same chord in the panel lights this chip up, and the reverse.
                    if self.hover == Some(Hover::Chord(occurrence.part, chord_index)) {
                        painter.rect_stroke(
                            chip.expand(1.0),
                            CornerRadius::same(3),
                            Stroke::new(1.0, p.text),
                            StrokeKind::Inside,
                        );
                    }
                }
            }
        }
    }
}

// ------------------------------------------------------------------ document panel

impl Prototype {
    pub fn document_panel(&mut self, ui: &mut egui::Ui) {
        let p = self.palette();
        let frame = egui::Frame::new()
            .fill(p.panel)
            .inner_margin(egui::Margin::symmetric(10, 8));
        match self.panel {
            DocPanel::Off => {}
            DocPanel::Right => {
                // A distinct id per side: a shared one restores the other side's stored rect
                // and the panel comes back at the width of the whole window.
                egui::Panel::right("document-right")
                    .resizable(true)
                    .default_size(380.0)
                    .min_size(280.0)
                    .frame(frame)
                    .show(ui, |ui| self.document(ui));
            }
            DocPanel::Bottom => {
                egui::Panel::bottom("document-bottom")
                    .resizable(true)
                    .default_size(240.0)
                    .min_size(120.0)
                    .frame(frame)
                    .show(ui, |ui| self.document(ui));
            }
        }
    }

    /// The written form: one block per part, with the order the parts are played in in the
    /// margin. The structure is the arrangement, the parts are the music.
    fn document(&mut self, ui: &mut egui::Ui) {
        // The tabs say which view it is; no title above them repeating it.
        ui.horizontal(|ui| {
            for view in DocView::all() {
                if ui
                    .selectable_label(self.doc_view == view, view.label())
                    .on_hover_text(view.hint())
                    .clicked()
                {
                    self.doc_view = view;
                }
            }
        });
        ui.add_space(2.0);
        match self.doc_view {
            DocView::Structure => self.structure_view(ui),
            DocView::Marks => self.marks_view(ui),
        }
    }

    fn structure_view(&mut self, ui: &mut egui::Ui) {
        egui::ScrollArea::vertical()
            .id_salt("written-form")
            .auto_shrink([false, false])
            .show(ui, |ui| self.part_blocks(ui));
    }

    /// The layers and their marks: one line per mark, its timecode and its label, with a switch
    /// per layer and a way to show one layer alone.
    fn marks_view(&mut self, ui: &mut egui::Ui) {
        let p = self.palette();
        let mut seek_to = None;
        let mut toggle_visible: Option<usize> = None;
        let mut toggle_solo: Option<usize> = None;
        egui::ScrollArea::vertical()
            .id_salt("mark-lists")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                for (index, layer) in self.layers.iter().enumerate() {
                    ui.horizontal(|ui| {
                        let (rect, _) = ui.allocate_exact_size(vec2(9.0, 9.0), Sense::hover());
                        ui.painter().circle_filled(rect.center(), 4.0, layer.color);
                        ui.label(egui::RichText::new(&layer.name).size(11.5).strong().color(
                            if self.layer_visible(index) {
                                p.text
                            } else {
                                p.text_dim
                            },
                        ));
                        let shown = self.layer_visible(index);
                        if ui
                            .selectable_label(shown, if shown { "shown" } else { "hidden" })
                            .on_hover_text("Show or hide this list of marks on the canvas")
                            .clicked()
                        {
                            toggle_visible = Some(index);
                        }
                        let alone = self.solo_layer == Some(index);
                        if ui
                            .selectable_label(alone, "only")
                            .on_hover_text("Show this list alone, the others stay as they are")
                            .clicked()
                        {
                            toggle_solo = Some(index);
                        }
                        ui.label(
                            egui::RichText::new(format!("{} marks", layer.marks.len()))
                                .size(9.5)
                                .color(p.text_dim),
                        );
                    });
                    // A hidden list stays listed: greyed out and not clickable, so the panel
                    // does not jump when a switch is flipped.
                    let shown = self.layer_visible(index);
                    for (mark_index, mark) in layer.marks.iter().enumerate() {
                        let label = workspace::demo_mark_label(index, mark_index).unwrap_or("");
                        let text = egui::RichText::new(format!(
                            "{:>7}  {}",
                            layout::timecode(*mark),
                            label
                        ))
                        .size(10.0)
                        .monospace();
                        let response = ui.add_enabled(
                            shown,
                            egui::Button::new(text).small().fill(Color32::TRANSPARENT),
                        );
                        let response = response.on_hover_text("Seek to this mark");
                        if response.hovered() {
                            self.hover = Some(Hover::Mark(index, mark_index));
                        }
                        if self.hover == Some(Hover::Mark(index, mark_index)) {
                            ui.painter().rect_stroke(
                                response.rect.expand(1.0),
                                CornerRadius::same(4),
                                Stroke::new(1.0, p.text),
                                StrokeKind::Inside,
                            );
                        }
                        if response.clicked() {
                            seek_to = Some(*mark);
                        }
                    }
                    ui.add_space(4.0);
                    ui.separator();
                    ui.add_space(2.0);
                }
            });
        if let Some(time) = seek_to {
            self.seek(time);
        }
        if let Some(layer) = toggle_visible.and_then(|index| self.layers.get_mut(index)) {
            layer.visible = !layer.visible;
        }
        if let Some(index) = toggle_solo {
            self.solo_layer = if self.solo_layer == Some(index) {
                None
            } else {
                Some(index)
            };
        }
    }

    fn part_blocks(&mut self, ui: &mut egui::Ui) {
        let p = self.palette();
        let mut seek_to: Option<(usize, f64)> = None;
        for (index, part) in self.structure.parts.iter().enumerate() {
            if part.name == "Ignored" {
                continue;
            }
            let passes = self
                .structure
                .occurrences
                .iter()
                .filter(|occurrence| occurrence.part == index)
                .count();
            if passes == 0 {
                continue;
            }
            // The part's header is a button: a square chip, its name, and a click that seeks to
            // the occurrence of that part nearest the playhead.
            // The chip is inside the button, so the hover highlight wraps the colour with the
            // name instead of leaving it out.
            let mut job = egui::text::LayoutJob::default();
            job.append(
                "■  ",
                0.0,
                egui::TextFormat {
                    font_id: FontId::proportional(9.5),
                    color: part.color,
                    valign: egui::Align::Center,
                    ..Default::default()
                },
            );
            job.append(
                &part.name,
                0.0,
                egui::TextFormat {
                    font_id: FontId::proportional(11.5),
                    color: p.text,
                    valign: egui::Align::Center,
                    ..Default::default()
                },
            );
            let header = ui
                .scope(|ui| {
                    ui.spacing_mut().button_padding = vec2(5.0, 4.0);
                    ui.add(egui::Button::new(job).small().fill(Color32::TRANSPARENT))
                })
                .inner;
            if header.hovered() {
                self.hover = Some(Hover::Part(index));
            }
            let lit = self
                .hover
                .is_some_and(|hover| hover.part(&self.structure) == Some(index));
            if lit {
                ui.painter().rect_stroke(
                    header.rect.expand(1.0),
                    CornerRadius::same(4),
                    Stroke::new(1.0, p.text),
                    StrokeKind::Inside,
                );
            }
            if header
                .on_hover_text("Seek to this part in the occurrence nearest the playhead")
                .clicked()
            {
                seek_to = Some((index, 0.0));
            }
            // The chord line of the part, at the timecodes the chords have.
            if part.chords.is_empty() {
                ui.label(
                    egui::RichText::new("no chords")
                        .size(10.0)
                        .italics()
                        .color(p.text_dim),
                );
            } else {
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().button_padding = vec2(4.0, 5.0);
                    for chord in &part.chords {
                        if ui
                            .add(
                                egui::Button::new(
                                    egui::RichText::new(&chord.label)
                                        .size(10.5)
                                        .monospace()
                                        .color(p.text),
                                )
                                .small(),
                            )
                            .on_hover_text(format!(
                                "{} — seek to this chord in the pass nearest the playhead",
                                layout::timecode(chord.offset)
                            ))
                            .clicked()
                        {
                            seek_to = Some((index, chord.offset));
                        }
                    }
                });
            }
            // The notes of the part, same rule: written once, played every pass.
            for note in self.notes.iter().filter(|note| note.part == index) {
                let text = egui::RichText::new(format!(
                    "{:>7}  {}",
                    layout::timecode(note.offset),
                    note.text
                ))
                .size(10.5)
                .color(p.text);
                if ui
                    .add(egui::Label::new(text).sense(Sense::click()))
                    .clicked()
                {
                    seek_to = Some((index, note.offset));
                }
            }
            ui.add_space(6.0);
            ui.separator();
            ui.add_space(4.0);
        }
        if let Some((part, offset)) = seek_to {
            self.seek_in_part(part, offset);
        }
    }
}

// ------------------------------------------------------------------ command surface

impl Prototype {
    pub fn matching_commands(&self) -> Vec<Command> {
        let query = self.palette_query.trim().to_lowercase();
        Command::ALL
            .into_iter()
            .filter(|command| query.is_empty() || command.label().to_lowercase().contains(&query))
            .collect()
    }

    pub fn command_palette(&mut self, ctx: &egui::Context) {
        if !self.palette_open {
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

    /// Keys the palette owns while it is open: everything else is off.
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
                                self.palette_open = false;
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
    fn two_passes_of_a_part_share_their_chords_and_their_length() {
        let app = app();
        let passes: Vec<usize> = (0..app.structure.occurrences.len())
            .filter(|index| app.structure.occurrences[*index].part == model::PART_A)
            .collect();
        assert!(passes.len() >= 2, "the demo form repeats A");
        let first = app.occurrence_chords(passes[0]);
        let second = app.occurrence_chords(passes[1]);
        assert_eq!(first.len(), second.len());
        let shift =
            app.structure.occurrences[passes[1]].start - app.structure.occurrences[passes[0]].start;
        for (a, b) in first.iter().zip(&second) {
            // Same labels at the same offsets; the absolute times differ by the distance between
            // the two occurrences.
            assert_eq!(a.3, b.3);
            assert!(((a.1 + shift) - b.1).abs() < 1e-9);
        }
        let length =
            |index: usize| app.structure.end_of(index) - app.structure.occurrences[index].start;
        assert!((length(passes[0]) - length(passes[1])).abs() < 1e-9);
    }

    #[test]
    fn chords_are_entered_at_free_timecodes() {
        let app = app();
        let chords = app.occurrence_chords(1);
        assert!(chords.len() > 2);
        let on_grid = chords
            .iter()
            .filter(|(_, start, _, _)| {
                let tenths = (start * 10.0).round();
                (tenths / 10.0 - start).abs() < 1e-6 && ((tenths as i64) % 20 == 0)
            })
            .count();
        // A regular two-second grid would land every chord on the grid; the generator must not.
        assert!(on_grid < chords.len() / 2, "chords look gridded");
    }

    #[test]
    fn the_notes_belong_to_a_part_not_to_a_pass() {
        let app = app();
        assert!(!app.notes.is_empty());
        for note in &app.notes {
            assert!(note.part < app.structure.parts.len());
            assert!(note.offset < app.structure.parts[note.part].nominal);
        }
    }
}
