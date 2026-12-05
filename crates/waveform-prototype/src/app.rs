//! The prototype window. Throwaway: no persistence, no audio playback, no error handling beyond
//! what makes it runnable. The layout decision it exists to settle lives in `layout.rs`, which is
//! pure and tested.

use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use egui::{
    Align2, Color32, CornerRadius, CursorIcon, FontId, PointerButton, Pos2, Rect, Sense, Stroke,
    StrokeKind, pos2, vec2,
};

use crate::layout::{self, Breaker, Line, MIN_SPAN_SECS};
use crate::model::{self, Layer, Session, Structure};
use crate::peaks::Peaks;

/// Ticket 09: the arrangement around the canvas. A child module, so it can reach the same
/// private state the rest of the window touches.
mod workspace;
use workspace::{DocPanel, DocView, Hover, NoteEntry, Tracks};

const GUTTER_WIDTH: f32 = 56.0;
const DEFAULT_LINE_HEIGHT: f32 = 56.0;
const MIN_LINE_HEIGHT: f32 = 18.0;
const MAX_LINE_HEIGHT: f32 = 140.0;
const EDGE_GRAB_PX: f32 = 7.0;

const BLACK: Color32 = Color32::from_rgb(0, 0, 0);

/// Colours of one theme. Blocks is a dark surface of its own and keeps the dark palette even in
/// light mode; Wash and Ribbon follow the theme.
#[derive(Clone, Copy)]
struct Palette {
    bg: Color32,
    /// Background of the Blocks look: black in the dark theme, white in the light one.
    surface: Color32,
    gutter_bg: Color32,
    panel: Color32,
    line_edge: Color32,
    text: Color32,
    text_dim: Color32,
    wave: Color32,
    wave_peak: Color32,
    playhead: Color32,
    loop_colour: Color32,
    selection: Color32,
    isolate: Color32,
}

impl Palette {
    fn github_dark() -> Self {
        Self {
            bg: Color32::from_rgb(13, 17, 23),
            surface: Color32::from_rgb(1, 4, 9),
            gutter_bg: Color32::from_rgb(1, 4, 9),
            panel: Color32::from_rgb(22, 27, 34),
            line_edge: Color32::from_rgb(48, 54, 61),
            text: Color32::from_rgb(230, 237, 243),
            text_dim: Color32::from_rgb(139, 148, 158),
            wave: Color32::from_rgb(121, 192, 255),
            wave_peak: Color32::from_rgb(165, 214, 255),
            playhead: Color32::from_rgb(240, 246, 252),
            loop_colour: Color32::from_rgb(227, 179, 65),
            selection: Color32::from_rgb(88, 166, 255),
            isolate: Color32::from_rgb(188, 140, 255),
        }
    }

    fn github_light() -> Self {
        Self {
            bg: Color32::from_rgb(255, 255, 255),
            surface: Color32::from_rgb(255, 255, 255),
            gutter_bg: Color32::from_rgb(246, 248, 250),
            panel: Color32::from_rgb(246, 248, 250),
            line_edge: Color32::from_rgb(208, 215, 222),
            text: Color32::from_rgb(31, 35, 40),
            text_dim: Color32::from_rgb(89, 99, 110),
            wave: Color32::from_rgb(9, 105, 218),
            wave_peak: Color32::from_rgb(5, 80, 174),
            playhead: Color32::from_rgb(130, 80, 223),
            loop_colour: Color32::from_rgb(154, 103, 0),
            selection: Color32::from_rgb(9, 105, 218),
            isolate: Color32::from_rgb(130, 80, 223),
        }
    }

    fn mocha() -> Self {
        Self {
            bg: Color32::from_rgb(30, 30, 46),
            surface: Color32::from_rgb(17, 17, 27),
            gutter_bg: Color32::from_rgb(24, 24, 37),
            panel: Color32::from_rgb(24, 24, 37),
            line_edge: Color32::from_rgb(49, 50, 68),
            text: Color32::from_rgb(205, 214, 244),
            text_dim: Color32::from_rgb(166, 173, 200),
            wave: Color32::from_rgb(137, 180, 250),
            wave_peak: Color32::from_rgb(180, 190, 254),
            playhead: Color32::from_rgb(245, 224, 220),
            loop_colour: Color32::from_rgb(249, 226, 175),
            selection: Color32::from_rgb(137, 180, 250),
            isolate: Color32::from_rgb(203, 166, 247),
        }
    }

    fn latte() -> Self {
        Self {
            bg: Color32::from_rgb(239, 241, 245),
            surface: Color32::from_rgb(255, 255, 255),
            gutter_bg: Color32::from_rgb(230, 233, 239),
            panel: Color32::from_rgb(230, 233, 239),
            line_edge: Color32::from_rgb(204, 208, 218),
            text: Color32::from_rgb(76, 79, 105),
            text_dim: Color32::from_rgb(108, 111, 133),
            wave: Color32::from_rgb(30, 102, 245),
            wave_peak: Color32::from_rgb(32, 159, 181),
            playhead: Color32::from_rgb(136, 57, 239),
            loop_colour: Color32::from_rgb(223, 142, 29),
            selection: Color32::from_rgb(30, 102, 245),
            isolate: Color32::from_rgb(136, 57, 239),
        }
    }
}

/// How a selection or loop range is drawn.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SelectionStyle {
    /// A translucent fill with an outline.
    Fill,
    /// No fill: a bracket at each end and a rule on the first and last line.
    Brackets,
    /// A softer fill with rounded corners.
    Rounded,
    /// A thick band along the top of the rows, like a range bar in a DAW.
    TopBar,
}

impl SelectionStyle {
    pub fn all() -> [SelectionStyle; 4] {
        [
            SelectionStyle::Fill,
            SelectionStyle::Brackets,
            SelectionStyle::Rounded,
            SelectionStyle::TopBar,
        ]
    }

    pub fn label(self) -> &'static str {
        match self {
            SelectionStyle::Fill => "Fill",
            SelectionStyle::Brackets => "Brackets",
            SelectionStyle::Rounded => "Rounded",
            SelectionStyle::TopBar => "Top bar",
        }
    }
}

/// Whether the loop is its own range or just the current selection.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SelectionModel {
    /// A selection for looking, a loop range for repeating; two bands.
    Separate,
    /// One range: the selection is what plays in a loop; one amber band.
    Unified,
}

impl SelectionModel {
    pub fn all() -> [SelectionModel; 2] {
        [SelectionModel::Separate, SelectionModel::Unified]
    }

    pub fn label(self) -> &'static str {
        match self {
            SelectionModel::Separate => "Separate",
            SelectionModel::Unified => "Unified",
        }
    }
}

/// How the playhead is marked at the top of its block.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PlayheadStyle {
    /// A plain vertical line.
    Line,
    /// The line plus a filled triangle pointing down at the top of the block.
    Triangle,
    /// The line plus a chevron notch at the top.
    Caret,
}

impl PlayheadStyle {
    pub fn all() -> [PlayheadStyle; 3] {
        [
            PlayheadStyle::Line,
            PlayheadStyle::Triangle,
            PlayheadStyle::Caret,
        ]
    }

    pub fn label(self) -> &'static str {
        match self {
            PlayheadStyle::Line => "Line",
            PlayheadStyle::Triangle => "Triangle",
            PlayheadStyle::Caret => "Caret",
        }
    }
}

/// How a mark is detached from the block behind it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MarkStyle {
    /// A surface-coloured halo on each side of the layer colour.
    Halo,
    /// A bite of the surface colour at the top edge, the rest of the line in the layer colour.
    Notch,
    /// A disc at the top edge, outlined in the layer colour, plus a beveled hairline.
    Dot,
}

impl MarkStyle {
    pub fn all() -> [MarkStyle; 3] {
        [MarkStyle::Halo, MarkStyle::Notch, MarkStyle::Dot]
    }

    pub fn label(self) -> &'static str {
        match self {
            MarkStyle::Halo => "Halo",
            MarkStyle::Notch => "Notch",
            MarkStyle::Dot => "Dot",
        }
    }
}

/// What a wheel notch does between the input and the pixels.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ScrollModel {
    /// The offset moves by exactly the wheel delta, no animation.
    Instant,
    /// The offset eases toward a target; reversing waits for the ease to unwind.
    Smooth,
    /// The offset moves at once, then glides on a velocity with friction; a notch the other
    /// way reverses at once.
    Inertia,
}

impl ScrollModel {
    pub fn all() -> [ScrollModel; 3] {
        [
            ScrollModel::Instant,
            ScrollModel::Smooth,
            ScrollModel::Inertia,
        ]
    }

    pub fn label(self) -> &'static str {
        match self {
            ScrollModel::Instant => "Instant",
            ScrollModel::Smooth => "Smooth",
            ScrollModel::Inertia => "Inertia",
        }
    }
}

/// Whether `ctrl+wheel` moves the time zoom alone, or both zoom factors together.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ZoomLink {
    /// Time zoom only; the line height is set by its own slider.
    Time,
    /// Both factors move by the same ratio.
    Both,
    /// Both move, the line height more slowly (square root of the ratio).
    Gentle,
}

impl ZoomLink {
    pub fn all() -> [ZoomLink; 3] {
        [ZoomLink::Time, ZoomLink::Both, ZoomLink::Gentle]
    }

    pub fn label(self) -> &'static str {
        match self {
            ZoomLink::Time => "Time only",
            ZoomLink::Both => "Both",
            ZoomLink::Gentle => "Both, gentle",
        }
    }
}

/// Themes to compare. `System` follows the OS and uses the GitHub palettes, which are the two
/// the author kept; Catppuccin stays as the alternative.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ThemePreset {
    System,
    GitHubDark,
    GitHubLight,
    Mocha,
    Latte,
}

impl ThemePreset {
    pub fn all() -> [ThemePreset; 5] {
        [
            ThemePreset::System,
            ThemePreset::GitHubDark,
            ThemePreset::GitHubLight,
            ThemePreset::Mocha,
            ThemePreset::Latte,
        ]
    }

    pub fn label(self) -> &'static str {
        match self {
            ThemePreset::System => "System",
            ThemePreset::GitHubDark => "GitHub dark",
            ThemePreset::GitHubLight => "GitHub light",
            ThemePreset::Mocha => "Catppuccin Mocha",
            ThemePreset::Latte => "Catppuccin Latte",
        }
    }

    pub fn is_dark(self, system_dark: Option<bool>) -> bool {
        match self {
            ThemePreset::System => system_dark.unwrap_or(true),
            ThemePreset::GitHubDark | ThemePreset::Mocha => true,
            ThemePreset::GitHubLight | ThemePreset::Latte => false,
        }
    }

    fn palette(self, system_dark: Option<bool>) -> Palette {
        match self {
            ThemePreset::System if system_dark.unwrap_or(true) => Palette::github_dark(),
            ThemePreset::System => Palette::github_light(),
            ThemePreset::GitHubDark => Palette::github_dark(),
            ThemePreset::GitHubLight => Palette::github_light(),
            ThemePreset::Mocha => Palette::mocha(),
            ThemePreset::Latte => Palette::latte(),
        }
    }
}

fn alpha(color: Color32, a: u8) -> Color32 {
    Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), a)
}

/// egui's stock light theme draws a very faint slider; the prototype paints its own panel, so it
/// gives the slider the palette's colours instead.
fn style_sliders(ui: &mut egui::Ui, p: Palette) {
    let visuals = &mut ui.style_mut().visuals;
    visuals.widgets.inactive.bg_fill = p.text_dim;
    visuals.widgets.hovered.bg_fill = p.text;
    visuals.widgets.active.bg_fill = p.text;
    visuals.selection.bg_fill = p.wave;
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0, p.bg);
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0, p.bg);
    visuals.widgets.active.fg_stroke = Stroke::new(1.0, p.bg);
    visuals.slider_trailing_fill = true;
}

/// Read the desktop's light/dark preference when the windowing backend does not report it.
fn detect_system_dark() -> Option<bool> {
    let gsettings = |key: &str| {
        std::process::Command::new("gsettings")
            .args(["get", "org.gnome.desktop.interface", key])
            .output()
            .ok()
            .filter(|out| out.status.success())
            .map(|out| String::from_utf8_lossy(&out.stdout).to_lowercase())
    };
    if let Some(scheme) = gsettings("color-scheme") {
        if scheme.contains("prefer-dark") {
            return Some(true);
        }
        if scheme.contains("prefer-light") {
            return Some(false);
        }
    }
    if let Some(theme) = gsettings("gtk-theme") {
        let theme = theme.trim();
        if !theme.is_empty() {
            return Some(theme.contains("dark"));
        }
    }
    std::env::var("GTK_THEME")
        .ok()
        .map(|theme| theme.to_lowercase().contains("dark"))
}

pub struct Prototype {
    pub peaks: Peaks,
    pub structure: Structure,
    pub layers: Vec<Layer>,
    pub session: Session,
    pub breaker: Breaker,
    /// The theme preset under test.
    pub theme_preset: ThemePreset,
    /// The scroll model under test.
    pub scroll_model: ScrollModel,
    /// Whether the two zoom factors move together.
    pub zoom_link: ZoomLink,
    /// The playhead style under test.
    pub playhead_style: PlayheadStyle,
    /// The mark style under test.
    pub mark_style: MarkStyle,
    /// Whether selection and loop are one range or two.
    pub selection_model: SelectionModel,
    /// How the range is drawn.
    pub selection_style: SelectionStyle,
    /// Whether the OS reports a dark preference; `None` when nothing could be read.
    system_dark: Option<bool>,
    /// Effective theme this frame, cached for the painters.
    dark: bool,
    /// How the parts are painted: tint, solid blocks, or a ribbon.
    pub look: Look,
    /// The colours of the parts, independent of the UI theme.
    pub part_palette: model::PartPalette,
    /// The layer a new mark lands on.
    pub active_layer: usize,
    /// The mark the keyboard acts on: (layer index, time).
    selected_mark: Option<(usize, f64)>,
    dragging_mark: Option<(usize, f64)>,
    /// Whether the current mark drag has already opened an undo step.
    mark_dragged: bool,
    /// Offset inside the minimap thumb while it is dragged.
    minimap_grab: Option<f32>,
    undo_stack: Vec<Snapshot>,
    redo_stack: Vec<Snapshot>,
    /// Whether the left gutter with the line numbers is shown.
    pub numbers: bool,
    /// Zoom as pixels per second, the same scale on every line.
    pub zoom: f32,
    pub line_height: f32,
    pub scroll: f32,
    /// Smoothed copy of `scroll`, drawn instead of it so a wheel notch glides.
    scroll_shown: f32,
    /// Velocity for the inertia scroll model, in pixels per frame.
    scroll_velocity: f32,
    /// Whether the first fit-on-open has run.
    opened: bool,
    pub playing: bool,
    pub show_help: bool,
    pub status: String,
    pub error: Option<String>,
    /// Whether the canvas should bring the playhead back into view on the next frame.
    follow_playhead: bool,
    dragging_edge: Option<Edge>,
    drag_anchor: Option<f64>,
    /// Height of the canvas last frame, so the minimap can show the window.
    canvas_height: f32,
    /// The canvas rect last frame, so the minimap can zoom around the pointer too.
    canvas_rect: Rect,
    canvas_width: f32,
    rendered_frames: u32,
    /// In capture mode, the span the shot asks for, re-applied against the real canvas size.
    capture_span: Option<f64>,
    pub capture: Option<Capture>,

    // ---- ticket 09: the rows inside a line and the document panel
    /// Where the written form lives.
    pub panel: DocPanel,
    /// Which view the document panel shows.
    pub doc_view: DocView,
    /// Which rows live inside each line, and how tall they are.
    pub tracks: Tracks,
    /// Generated notes of the written form, one block per part.
    pub notes: Vec<NoteEntry>,
    /// One layer shown alone, the others hidden without touching their own switch.
    pub solo_layer: Option<usize>,
    /// Whether the parts keep their palette colours or fall back to one neutral tint.
    pub part_colours: bool,
    /// What the pointer is on, shared by the panel and the canvas so a hover lights both.
    pub hover: Option<Hover>,
    /// Canvas width last frame, to re-fit when the panel or the window changes it.
    last_canvas_width: f32,
    /// A hover a screenshot wants to show; `None` in normal use.
    forced_hover: Option<Hover>,
    /// Whether the command palette (or the minibuffer) owns the keyboard.
    pub palette_open: bool,
    pub palette_query: String,
    pub palette_cursor: usize,
}

/// How the parts are painted. Crossed with the line numbers in the top bar, this is the matrix
/// of visual variants the author asked for.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Look {
    /// A tint of the part colour behind the waveform.
    Wash,
    /// Pure black, saturated blocks a few pixels apart: parts strung on a rail.
    Blocks,
    /// A saturated ribbon along the top of each part, the waveform below it.
    Ribbon,
}

impl Look {
    pub fn all() -> [Look; 3] {
        [Look::Wash, Look::Blocks, Look::Ribbon]
    }

    pub fn label(self) -> &'static str {
        match self {
            Look::Wash => "Wash",
            Look::Blocks => "Blocks",
            Look::Ribbon => "Ribbon",
        }
    }

    pub fn hint(self) -> &'static str {
        match self {
            Look::Wash => {
                "A tint of the part colour behind the waveform; the colour change is the boundary."
            }
            Look::Blocks => {
                "Pure black, saturated blocks a few pixels apart: the parts read as beads on a rail."
            }
            Look::Ribbon => "A saturated ribbon along the top of each part, the waveform below it.",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Edge {
    LoopStart,
    LoopEnd,
    SelectionStart,
    SelectionEnd,
}

/// Scripted screenshots (`--shots`): a throwaway way to look at the prototype without a human at
/// the keyboard. Not part of the design.
pub struct Capture {
    pub dir: PathBuf,
    pub stage: usize,
    applied: bool,
    settle: u32,
    pending: Option<Arc<Mutex<Option<Arc<egui::ColorImage>>>>>,
}

struct Shot {
    name: &'static str,
    breaker: Breaker,
    theme: ThemePreset,
    look: Look,
    part_palette: model::PartPalette,
    numbers: bool,
    line_height: f32,
    /// Seconds a line should hold, from which the zoom is derived. Zero means "fit the screen".
    span: f64,
    playhead_fraction: f64,
    /// Selection and loop, in seconds after the playhead.
    selection: Option<f64>,
    loop_secs: Option<f64>,
    /// Narrow the view to the occurrence under the playhead.
    isolate: bool,
    /// Select the mark nearest the playhead, to show the editing affordance.
    select_mark: bool,
    /// The range drawing under test.
    selection_style: SelectionStyle,
    help: bool,
    /// Ticket 09: the rows inside a line and the document panel.
    panel: DocPanel,
    doc_view: DocView,
    chords: bool,
    part_colours: bool,
    /// A hover to force, so a screenshot can show the cross-highlight.
    forced_hover: Option<Hover>,
    /// A layer to hide, to show that a hidden list stays listed but disabled.
    hide_layer: Option<usize>,
}

fn shots() -> Vec<Shot> {
    let plain = Shot {
        name: "",
        breaker: Breaker::Parts,
        theme: ThemePreset::GitHubDark,
        look: Look::Wash,
        part_palette: model::PartPalette::Sorbet,
        numbers: false,
        line_height: 56.0,
        span: 16.0,
        playhead_fraction: 0.38,
        selection: Some(6.5),
        loop_secs: Some(16.0),
        isolate: false,
        select_mark: false,
        selection_style: SelectionStyle::Brackets,
        help: false,
        panel: DocPanel::Off,
        doc_view: DocView::Structure,
        chords: false,
        part_colours: true,
        forced_hover: None,
        hide_layer: None,
    };
    let mut shots = Vec::new();
    let mut add = |name: &'static str, mutate: &dyn Fn(&mut Shot)| {
        let mut shot = Shot {
            name,
            breaker: plain.breaker,
            theme: plain.theme,
            look: plain.look,
            part_palette: plain.part_palette,
            numbers: plain.numbers,
            line_height: plain.line_height,
            span: plain.span,
            playhead_fraction: plain.playhead_fraction,
            selection: plain.selection,
            loop_secs: plain.loop_secs,
            isolate: plain.isolate,
            select_mark: plain.select_mark,
            selection_style: plain.selection_style,
            help: plain.help,
            panel: plain.panel,
            doc_view: plain.doc_view,
            chords: plain.chords,
            part_colours: plain.part_colours,
            forced_hover: plain.forced_hover,
            hide_layer: plain.hide_layer,
        };
        mutate(&mut shot);
        shots.push(shot);
    };
    add("01-continuous-wash", &|shot| {
        shot.breaker = Breaker::TimeGrid;
        shot.look = Look::Wash;
        shot.numbers = true;
        shot.span = 12.0;
    });
    add("02-parts-wash", &|shot| {
        shot.look = Look::Wash;
    });
    add("03-parts-blocks", &|shot| {
        shot.look = Look::Blocks;
    });
    add("04-parts-blocks-numbers", &|shot| {
        shot.look = Look::Blocks;
        shot.numbers = true;
    });
    add("05-parts-ribbon", &|shot| {
        shot.look = Look::Ribbon;
        shot.numbers = true;
    });
    add("06-fine-loop-blocks", &|shot| {
        shot.look = Look::Blocks;
        shot.line_height = 72.0;
        shot.span = 2.5;
        shot.selection = None;
        shot.loop_secs = Some(2.5);
    });
    add("07-fit-blocks", &|shot| {
        shot.look = Look::Blocks;
        shot.line_height = 40.0;
        shot.span = 0.0;
    });
    add("08-isolated-ribbon", &|shot| {
        shot.look = Look::Ribbon;
        shot.numbers = true;
        shot.line_height = 64.0;
        shot.span = 6.0;
        shot.selection = None;
        shot.loop_secs = Some(4.0);
        shot.isolate = true;
    });
    add("09-light-wash", &|shot| {
        shot.theme = ThemePreset::GitHubLight;
        shot.look = Look::Wash;
        shot.numbers = true;
    });
    add("10-light-ribbon", &|shot| {
        shot.theme = ThemePreset::GitHubLight;
        shot.look = Look::Ribbon;
        shot.numbers = true;
        shot.line_height = 64.0;
        shot.span = 8.0;
    });
    add("11-light-blocks", &|shot| {
        shot.theme = ThemePreset::GitHubLight;
        shot.look = Look::Blocks;
        shot.numbers = true;
    });
    add("12-mark-editing", &|shot| {
        shot.look = Look::Blocks;
        shot.line_height = 72.0;
        shot.span = 8.0;
        shot.selection = None;
        shot.loop_secs = Some(8.0);
        shot.select_mark = true;
    });
    add("13-palette-muted", &|shot| {
        shot.theme = ThemePreset::GitHubDark;
        shot.look = Look::Blocks;
        shot.part_palette = model::PartPalette::Muted;
        shot.line_height = 40.0;
        shot.span = 0.0;
        shot.selection = None;
        shot.loop_secs = None;
    });
    add("14-palette-mineral", &|shot| {
        shot.theme = ThemePreset::GitHubDark;
        shot.look = Look::Blocks;
        shot.part_palette = model::PartPalette::Mineral;
        shot.line_height = 40.0;
        shot.span = 0.0;
        shot.selection = None;
        shot.loop_secs = None;
    });
    add("15-palette-signal", &|shot| {
        shot.theme = ThemePreset::GitHubDark;
        shot.look = Look::Blocks;
        shot.part_palette = model::PartPalette::Signal;
        shot.line_height = 40.0;
        shot.span = 0.0;
        shot.selection = None;
        shot.loop_secs = None;
    });
    add("16-palette-sorbet-light", &|shot| {
        shot.theme = ThemePreset::GitHubLight;
        shot.look = Look::Blocks;
        shot.part_palette = model::PartPalette::Sorbet;
        shot.line_height = 40.0;
        shot.span = 0.0;
        shot.selection = None;
        shot.loop_secs = None;
    });
    for (name, preset) in [
        ("17-github-dark", ThemePreset::GitHubDark),
        ("18-github-light", ThemePreset::GitHubLight),
        ("19-catppuccin-mocha", ThemePreset::Mocha),
        ("20-catppuccin-latte", ThemePreset::Latte),
    ] {
        add(name, &|shot| {
            shot.theme = preset;
            shot.look = Look::Blocks;
            shot.part_palette = model::PartPalette::Sorbet;
            shot.line_height = 40.0;
            shot.span = 0.0;
            shot.selection = None;
            shot.loop_secs = None;
        });
    }
    add("21-range-rounded", &|shot| {
        shot.look = Look::Blocks;
        shot.selection_style = SelectionStyle::Rounded;
        shot.line_height = 56.0;
        shot.span = 16.0;
    });
    add("22-range-topbar", &|shot| {
        shot.look = Look::Blocks;
        shot.selection_style = SelectionStyle::TopBar;
        shot.line_height = 56.0;
        shot.span = 16.0;
    });
    add("23-help", &|shot| {
        shot.help = true;
    });
    // Ticket 09: the canvas views, the rows inside a line, and the document panel.
    add("24-layout-fit-chords", &|shot| {
        shot.look = Look::Blocks;
        shot.chords = true;
        shot.line_height = 64.0;
        shot.span = 0.0;
        shot.selection = None;
        shot.loop_secs = None;
    });
    add("25-layout-fit-chords-high", &|shot| {
        shot.look = Look::Blocks;
        shot.chords = true;
        shot.line_height = 140.0;
        shot.span = 20.0;
        shot.selection = None;
        shot.loop_secs = None;
    });
    add("26-layout-panel-right", &|shot| {
        shot.look = Look::Blocks;
        shot.panel = DocPanel::Right;
        shot.chords = true;
        shot.line_height = 56.0;
        shot.span = 0.0;
        shot.selection = None;
        shot.loop_secs = None;
    });
    add("27-layout-panel-bottom", &|shot| {
        shot.look = Look::Blocks;
        shot.panel = DocPanel::Bottom;
        shot.chords = true;
        shot.line_height = 64.0;
        shot.span = 0.0;
        shot.selection = None;
        shot.loop_secs = None;
    });
    add("29-layout-neutral-parts", &|shot| {
        shot.look = Look::Blocks;
        shot.panel = DocPanel::Right;
        shot.doc_view = DocView::Marks;
        shot.chords = false;
        shot.part_colours = false;
        shot.line_height = 64.0;
        shot.span = 0.0;
        shot.selection = None;
        shot.loop_secs = None;
        // The second list is switched off: it stays listed, greyed out and not clickable.
        shot.hide_layer = Some(1);
    });
    add("30-hover-chord", &|shot| {
        shot.look = Look::Blocks;
        shot.panel = DocPanel::Right;
        shot.doc_view = DocView::Structure;
        shot.chords = true;
        shot.line_height = 72.0;
        shot.span = 16.0;
        shot.selection = None;
        shot.loop_secs = None;
        // The same chord, lit on the canvas and in the panel.
        shot.forced_hover = Some(Hover::Chord(model::PART_A, 1));
    });
    add("28-layout-panel-marks", &|shot| {
        shot.look = Look::Blocks;
        shot.panel = DocPanel::Right;
        shot.doc_view = DocView::Marks;
        shot.chords = true;
        shot.line_height = 64.0;
        shot.span = 0.0;
        shot.selection = None;
        shot.loop_secs = None;
    });
    shots
}

impl Prototype {
    pub fn new(peaks: Peaks) -> Self {
        let structure = model::demo_structure(peaks.duration, 7);
        let duration = structure.duration();
        let layers = model::demo_layers(&structure, duration, 7);
        let notes = workspace::demo_notes(&structure);
        let playhead = (duration * 0.38).min(duration - 1.0);
        let occurrence = structure.occurrence_at(playhead).unwrap_or(0);
        let loop_range = Some((
            structure.occurrences[occurrence].start,
            structure.end_of(occurrence),
        ));
        Self {
            peaks,
            structure,
            layers,
            session: Session {
                playhead,
                loop_range,
                ..Session::default()
            },
            breaker: Breaker::Parts,
            theme_preset: ThemePreset::System,
            scroll_model: ScrollModel::Inertia,
            zoom_link: ZoomLink::Time,
            playhead_style: PlayheadStyle::Triangle,
            mark_style: MarkStyle::Dot,
            selection_model: SelectionModel::Unified,
            selection_style: SelectionStyle::Brackets,
            system_dark: detect_system_dark(),
            dark: true,
            look: Look::Blocks,
            part_palette: model::PartPalette::Sorbet,
            active_layer: 0,
            selected_mark: None,
            dragging_mark: None,
            mark_dragged: false,
            minimap_grab: None,
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
            numbers: false,
            zoom: 90.0,
            line_height: DEFAULT_LINE_HEIGHT,
            scroll: 0.0,
            playing: false,
            show_help: true,
            status: String::new(),
            error: None,
            follow_playhead: false,
            dragging_edge: None,
            drag_anchor: None,
            canvas_height: 0.0,
            canvas_rect: Rect::NOTHING,
            canvas_width: 1400.0,
            scroll_shown: 0.0,
            scroll_velocity: 0.0,
            opened: false,
            rendered_frames: 0,
            capture_span: None,
            capture: None,
            panel: DocPanel::Right,
            doc_view: DocView::Structure,
            tracks: Tracks::default(),
            notes,
            solo_layer: None,
            part_colours: true,
            hover: None,
            last_canvas_width: 0.0,
            forced_hover: None,
            palette_open: false,
            palette_query: String::new(),
            palette_cursor: 0,
        }
    }

    pub fn with_capture(mut self, dir: PathBuf) -> Self {
        self.capture = Some(Capture {
            dir,
            stage: 0,
            applied: false,
            settle: 0,
            pending: None,
        });
        self.show_help = false;
        self
    }

    fn apply_part_palette(&mut self) {
        let colours = self.part_palette.colours();
        for (part, colour) in self.structure.parts.iter_mut().zip(colours) {
            part.color = colour;
        }
    }

    pub fn open(&mut self, path: PathBuf) {
        match crate::peaks::load(&path) {
            Ok(peaks) => {
                let duration = peaks.duration;
                self.peaks = peaks;
                self.structure = model::demo_structure(duration, 7);
                self.apply_part_palette();
                self.layers = model::demo_layers(&self.structure, duration, 7);
                self.notes = workspace::demo_notes(&self.structure);
                self.session = Session {
                    playhead: 0.0,
                    ..Session::default()
                };
                self.scroll = 0.0;
                self.playing = false;
                self.opened = false;
                self.status = format!("opened {} ({})", path.display(), layout::timecode(duration));
                self.error = None;
            }
            Err(error) => self.error = Some(format!("{error:#}")),
        }
    }

    fn apply_shot(&mut self, stage: usize) {
        let Some(shot) = shots().into_iter().nth(stage) else {
            return;
        };
        let duration = self.peaks.duration;
        let (region_start, region_end) = self.session.region(duration);
        self.breaker = shot.breaker;
        self.theme_preset = shot.theme;
        self.look = shot.look;
        self.part_palette = shot.part_palette;
        self.apply_part_palette();
        self.numbers = shot.numbers;
        self.line_height = shot.line_height;
        self.session.playhead = (duration * shot.playhead_fraction).clamp(region_start, region_end);
        self.session.selection = shot
            .selection
            .map(|secs| (self.session.playhead, self.session.playhead + secs));
        self.session.loop_range = shot
            .loop_secs
            .map(|secs| (self.session.playhead, self.session.playhead + secs));
        self.session.loop_on = shot.loop_secs.is_some();
        self.session.isolate = if shot.isolate {
            self.structure
                .occurrence_at(self.session.playhead)
                .map(|index| {
                    (
                        self.structure.occurrences[index].start,
                        self.structure.end_of(index),
                    )
                })
        } else {
            None
        };
        self.selection_style = shot.selection_style;
        self.show_help = shot.help;
        self.panel = shot.panel;
        self.doc_view = shot.doc_view;
        self.tracks.chords = shot.chords;
        self.part_colours = shot.part_colours;
        self.forced_hover = shot.forced_hover;
        for (index, layer) in self.layers.iter_mut().enumerate() {
            layer.visible = Some(index) != shot.hide_layer;
        }
        self.playing = false;
        self.selected_mark = None;
        self.dragging_mark = None;
        if shot.select_mark {
            if let Some(layer) = self.layers.get(self.active_layer) {
                let playhead = self.session.playhead;
                let nearest = layer.marks.iter().copied().min_by(|a, b| {
                    (a - playhead)
                        .abs()
                        .partial_cmp(&(b - playhead).abs())
                        .expect("finite mark times")
                });
                self.selected_mark = nearest.map(|time| (self.active_layer, time));
            }
        }
        self.status.clear();
        self.opened = true;
        self.capture_span = Some(shot.span);
        if shot.span > 0.0 {
            self.zoom = self.canvas_width / shot.span as f32;
        } else {
            self.fit_to_screen();
        }
        self.follow_playhead = false;
        self.scroll_to_playhead();
    }

    // ---------------------------------------------------------------- frame

    pub fn frame(&mut self, ui: &mut egui::Ui) {
        let p = self.palette();
        let ctx = ui.ctx().clone();
        // `system_theme` is None under some Linux backends; keep the value read from the session.
        if let Some(theme) = ctx.system_theme() {
            self.system_dark = Some(theme == egui::Theme::Dark);
        }
        self.dark = self.theme_preset.is_dark(self.system_dark);
        ctx.set_theme(if self.dark {
            egui::Theme::Dark
        } else {
            egui::Theme::Light
        });
        self.hover = self.forced_hover;
        self.animate_scroll(&ctx);
        self.advance_clock(&ctx);
        self.keyboard(&ctx);
        self.top_bar(ui);
        self.rail(ui);
        self.document_panel(ui);
        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(p.bg))
            .show(ui, |ui| self.waveform(ui));
        self.hint_bar(&ctx);
        self.command_palette(&ctx);
        self.help_window(&ctx);
        self.capture_step(&ctx);
    }

    fn palette(&self) -> Palette {
        self.theme_preset.palette(self.system_dark)
    }

    fn region(&self) -> (f64, f64) {
        self.session.region(self.peaks.duration)
    }

    /// The range playback repeats, whichever model is in force.
    fn loop_range(&self) -> Option<(f64, f64)> {
        match self.selection_model {
            SelectionModel::Separate => self.session.loop_range,
            SelectionModel::Unified => self.session.selection,
        }
    }

    fn advance_clock(&mut self, ctx: &egui::Context) {
        if !self.playing {
            return;
        }
        let dt = ctx.input(|i| i.stable_dt).min(0.1) as f64;
        let (region_start, region_end) = self.region();
        self.session.playhead += dt;
        if self.session.loop_on {
            if let Some((start, end)) = self.loop_range() {
                if self.session.playhead >= end {
                    self.session.playhead = start.max(region_start);
                }
            }
        } else if self.session.playhead >= region_end {
            self.session.playhead = region_end;
            self.playing = false;
        }
        ctx.request_repaint();
    }

    // ------------------------------------------------------------- keyboard

    fn keyboard(&mut self, ctx: &egui::Context) {
        // The command surface owns the keyboard while it is open: in the transcription atelier
        // the minibuffer is always focused, so the single-letter shortcuts are dead there. That
        // is one of the things the arrangements are judged on.
        if self.palette_open {
            self.palette_keys(ctx);
            return;
        }
        if ctx.egui_wants_keyboard_input() {
            return;
        }
        let (keys, modifiers) = ctx.input(|i| (i.events.clone(), i.modifiers));
        let pressed = |key| {
            keys.iter().any(|event| {
                matches!(event, egui::Event::Key { key: k, pressed: true, .. } if *k == key)
            })
        };
        let step = if modifiers.shift { 5.0 } else { 1.0 };
        if pressed(egui::Key::Space) {
            if !self.playing {
                // Play from the selection when the playhead is not already inside it: the range
                // the user just drew is what they want to hear.
                if let Some((start, end)) = self.session.selection {
                    if self.session.playhead < start || self.session.playhead >= end {
                        self.seek(start);
                    }
                }
            }
            self.playing = !self.playing;
        }
        if pressed(egui::Key::S) {
            self.playing = false;
            self.seek(
                self.session
                    .loop_range
                    .filter(|_| self.session.loop_on)
                    .map_or(self.region().0, |(start, _)| start),
            );
        }
        if pressed(egui::Key::L) {
            self.loop_from_selection();
        }
        if pressed(egui::Key::C) {
            match self.selection_model {
                SelectionModel::Separate => self.session.loop_range = None,
                SelectionModel::Unified => self.session.selection = None,
            }
            self.session.loop_on = false;
            self.status = "loop cleared".into();
        }
        if pressed(egui::Key::OpenBracket) {
            self.seek_mark(-1.0);
        }
        if pressed(egui::Key::CloseBracket) {
            self.seek_mark(1.0);
        }
        if pressed(egui::Key::I) {
            self.toggle_isolate();
        }
        let command = modifiers.ctrl || modifiers.command;
        if pressed(egui::Key::Z) && command {
            if modifiers.shift {
                self.redo();
            } else {
                self.undo();
            }
        } else if pressed(egui::Key::Z) {
            self.zoom_to_range();
        }
        if pressed(egui::Key::Y) && command {
            self.redo();
        }
        if pressed(egui::Key::Delete) || pressed(egui::Key::Backspace) {
            self.delete_selected_mark();
        }
        if pressed(egui::Key::F) {
            self.fit_to_screen();
        }
        if pressed(egui::Key::Escape) {
            self.session.selection = None;
        }
        if pressed(egui::Key::Plus) || pressed(egui::Key::Equals) {
            self.zoom = self.zoom * 1.35;
        }
        if pressed(egui::Key::Minus) {
            self.zoom = self.zoom / 1.35;
        }
        if pressed(egui::Key::M) {
            self.add_mark();
        }
        if pressed(egui::Key::H) || pressed(egui::Key::Questionmark) {
            self.show_help = !self.show_help;
        }
        let command = modifiers.ctrl || modifiers.command;
        if pressed(egui::Key::Colon) || (command && pressed(egui::Key::K)) {
            self.open_palette();
        }
        // The panel is a layout choice, so it sits on the modifiers rather than the letters the
        // canvas uses for navigation.
        for (key, panel) in [
            (egui::Key::Num1, DocPanel::Off),
            (egui::Key::Num2, DocPanel::Right),
            (egui::Key::Num3, DocPanel::Bottom),
        ] {
            if pressed(key) && modifiers.alt {
                self.panel = panel;
            }
        }
        for (key, breaker) in [
            (egui::Key::Num1, Breaker::TimeGrid),
            (egui::Key::Num2, Breaker::Parts),
        ] {
            if pressed(key) {
                self.breaker = breaker;
            }
        }
        if pressed(egui::Key::ArrowLeft) {
            self.seek(self.session.playhead - step);
        }
        if pressed(egui::Key::ArrowRight) {
            self.seek(self.session.playhead + step);
        }
        let (region_start, region_end) = self.region();
        if pressed(egui::Key::Home) {
            if modifiers.ctrl || modifiers.command {
                self.seek(region_start);
            } else {
                self.seek(self.current_line().0);
            }
        }
        if pressed(egui::Key::End) {
            if modifiers.ctrl || modifiers.command {
                self.seek(region_end);
            } else {
                self.seek(self.current_line().1);
            }
        }
        // Up and down move to the same column of the line above or below, the way a text editor
        // moves the caret between wrapped lines.
        if pressed(egui::Key::ArrowDown) {
            self.move_line(1);
        }
        if pressed(egui::Key::ArrowUp) {
            self.move_line(-1);
        }
        if pressed(egui::Key::N) {
            self.seek_next_occurrence(1.0);
        }
        if pressed(egui::Key::P) {
            self.seek_next_occurrence(-1.0);
        }
    }

    fn seek(&mut self, t: f64) {
        let (region_start, region_end) = self.region();
        self.session.playhead = t.clamp(region_start, region_end);
        self.follow_playhead = true;
    }

    fn move_line(&mut self, direction: i32) {
        let lines = self.lines_at(self.zoom);
        let Some(index) = layout::line_index_at(&lines, self.session.playhead) else {
            return;
        };
        let offset = self.session.playhead - lines[index].start;
        let target = (index as i32 + direction).clamp(0, lines.len() as i32 - 1) as usize;
        let line = lines[target];
        self.seek((line.start + offset).min(line.end));
    }

    /// Skip to the previous or next mark of the active layer, the bracket keys.
    fn seek_mark(&mut self, direction: f64) {
        let Some(layer) = self.layers.get(self.active_layer) else {
            return;
        };
        let name = layer.name.clone();
        let t = self.session.playhead;
        let target = if direction > 0.0 {
            layer.marks.iter().copied().find(|mark| *mark > t + 0.01)
        } else {
            layer
                .marks
                .iter()
                .rev()
                .copied()
                .find(|mark| *mark < t - 0.01)
        };
        match target {
            Some(mark) => {
                self.seek(mark);
                self.status = format!("{} on {}", layout::timecode(mark), name);
            }
            None => self.status = "no mark that way".into(),
        }
    }

    fn seek_next_occurrence(&mut self, direction: f64) {
        let t = self.session.playhead;
        let (region_start, region_end) = self.region();
        let target = if direction > 0.0 {
            self.structure
                .occurrences
                .iter()
                .map(|o| o.start)
                .find(|start| *start > t + 0.05 && *start < region_end)
        } else {
            self.structure
                .occurrences
                .iter()
                .rev()
                .map(|o| o.start)
                .find(|start| *start < t - 0.05 && *start >= region_start)
        };
        if let Some(target) = target {
            self.seek(target);
        }
    }

    fn snapshot(&self) -> Snapshot {
        Snapshot {
            marks: self
                .layers
                .iter()
                .map(|layer| layer.marks.clone())
                .collect(),
        }
    }

    fn restore(&mut self, snapshot: Snapshot) {
        for (layer, marks) in self.layers.iter_mut().zip(snapshot.marks) {
            layer.marks = marks;
        }
        self.selected_mark = None;
        self.dragging_mark = None;
    }

    fn push_undo(&mut self) {
        self.undo_stack.push(self.snapshot());
        if self.undo_stack.len() > 200 {
            self.undo_stack.remove(0);
        }
        self.redo_stack.clear();
    }

    fn undo(&mut self) {
        if let Some(snapshot) = self.undo_stack.pop() {
            self.redo_stack.push(self.snapshot());
            self.restore(snapshot);
            self.status = "undo".into();
        }
    }

    fn redo(&mut self) {
        if let Some(snapshot) = self.redo_stack.pop() {
            self.undo_stack.push(self.snapshot());
            self.restore(snapshot);
            self.status = "redo".into();
        }
    }

    /// The mark closest to the pointer, if one is under it: (layer, time).
    fn mark_at(&self, view: &View, pos: Pos2, rect: Rect) -> Option<(usize, f64)> {
        if view.lines.is_empty() {
            return None;
        }
        let row = ((pos.y - rect.top() + view.scroll) / view.line_height)
            .floor()
            .max(0.0) as usize;
        let line = view.lines[row.min(view.lines.len() - 1)];
        let x = pos.x - view.wave.left();
        if x < 0.0 || x > layout::line_width(&line, view.zoom) {
            return None;
        }
        let time = layout::x_to_time(x, &line, view.zoom);
        let mut best: Option<(f32, usize, f64)> = None;
        for (layer_index, layer) in self.layers.iter().enumerate() {
            if !self.layer_visible(layer_index) {
                continue;
            }
            for mark in &layer.marks {
                if *mark < line.start || *mark >= line.end {
                    continue;
                }
                let distance = ((*mark - time) as f32 * view.zoom).abs();
                if distance <= 6.0 && best.is_none_or(|(d, _, _)| distance < d) {
                    best = Some((distance, layer_index, *mark));
                }
            }
        }
        best.map(|(_, layer, time)| (layer, time))
    }

    fn add_mark_at(&mut self, layer_index: usize, time: f64) {
        let (region_start, region_end) = self.region();
        let time = time.clamp(region_start, region_end);
        self.push_undo();
        let layer = &mut self.layers[layer_index];
        layer.marks.push(time);
        layer
            .marks
            .sort_by(|a, b| a.partial_cmp(b).expect("finite mark times"));
        self.active_layer = layer_index;
        self.selected_mark = Some((layer_index, time));
        self.status = format!(
            "mark {} on {}",
            layout::timecode(time),
            self.layers[layer_index].name
        );
    }

    fn delete_selected_mark(&mut self) {
        let Some((layer_index, time)) = self.selected_mark else {
            return;
        };
        self.push_undo();
        let layer = &mut self.layers[layer_index];
        if let Some(position) = layer
            .marks
            .iter()
            .position(|mark| (*mark - time).abs() < 1e-9)
        {
            layer.marks.remove(position);
        }
        self.selected_mark = None;
        self.status = format!("mark {} deleted", layout::timecode(time));
    }

    fn move_mark(&mut self, layer_index: usize, from: f64, to: f64) {
        let (region_start, region_end) = self.region();
        let to = to.clamp(region_start, region_end);
        let layer = &mut self.layers[layer_index];
        if let Some(position) = layer
            .marks
            .iter()
            .position(|mark| (*mark - from).abs() < 1e-9)
        {
            layer.marks[position] = to;
        }
        layer
            .marks
            .sort_by(|a, b| a.partial_cmp(b).expect("finite mark times"));
    }

    fn add_mark(&mut self) {
        if self.active_layer < self.layers.len() {
            self.add_mark_at(self.active_layer, self.session.playhead);
        }
    }

    fn loop_from_selection(&mut self) {
        match self.selection_model {
            SelectionModel::Unified => {
                let Some(range) = self.session.selection else {
                    self.status = "select a range first".into();
                    return;
                };
                self.session.loop_on = !self.session.loop_on;
                self.session.playhead = range.0;
                self.follow_playhead = true;
                self.status = format!(
                    "selection {} → {}, loop {}",
                    layout::timecode(range.0),
                    layout::timecode(range.1),
                    if self.session.loop_on { "on" } else { "off" }
                );
            }
            SelectionModel::Separate => match self.session.selection {
                Some(range) => {
                    self.session.loop_range = Some(range);
                    self.session.loop_on = true;
                    self.session.playhead = range.0;
                    self.follow_playhead = true;
                    self.status = format!(
                        "loop on {} → {}",
                        layout::timecode(range.0),
                        layout::timecode(range.1)
                    );
                }
                None => {
                    self.session.loop_on = !self.session.loop_on;
                    if self.session.loop_on && self.session.loop_range.is_none() {
                        self.session.loop_range = Some(self.current_line());
                    }
                    self.status =
                        format!("loop {}", if self.session.loop_on { "on" } else { "off" });
                }
            },
        }
    }

    fn toggle_isolate(&mut self) {
        if self.session.isolate.is_some() {
            self.session.isolate = None;
            self.status = "isolation off".into();
            return;
        }
        let range = self
            .session
            .selection
            .or(self.session.loop_range)
            .or_else(|| {
                self.structure
                    .occurrence_at(self.session.playhead)
                    .map(|index| {
                        (
                            self.structure.occurrences[index].start,
                            self.structure.end_of(index),
                        )
                    })
            });
        if let Some((start, end)) = range {
            self.session.isolate = Some((start, end));
            self.status = format!(
                "isolated {} → {}",
                layout::timecode(start),
                layout::timecode(end)
            );
            self.seek(self.session.playhead.clamp(start, end));
            self.scroll = 0.0;
            self.follow_playhead = true;
        }
    }

    fn current_line(&self) -> (f64, f64) {
        let lines = self.lines_at(self.zoom);
        let index = layout::line_index_at(&lines, self.session.playhead).unwrap_or(0);
        lines
            .get(index)
            .map_or(self.region(), |line| (line.start, line.end))
    }

    fn lines_at(&self, zoom: f32) -> Vec<Line> {
        let width = self.canvas_width;
        let span = (width / zoom.max(1e-3)) as f64;
        layout::build_lines(self.region(), self.breaker, span, &self.structure)
    }

    fn zoom_bounds(&self) -> (f32, f32) {
        let (start, end) = self.region();
        let span = (end - start).max(0.1);
        let min = self.canvas_width / span as f32;
        let max = self.canvas_width / MIN_SPAN_SECS as f32;
        (min, max.max(min * 1.0001))
    }

    /// Show the whole region: the largest zoom whose line stack fits the window at the current
    /// line height. With part-aligned lines the widest part fills the width, and if the stack is
    /// too tall the line height shrinks instead of the zoom (the author's own move).
    /// Put the whole piece in the window. Two intents exist and they do not share a solution:
    /// seeing the whole piece (this) and seeing one passage (`z`). Here both factors move: the
    /// time zoom so the widest line fills the canvas, the line height so the stack fills the
    /// window. A DAW keeps those on separate commands; the prototype keeps one button and says
    /// so.
    fn fit_to_screen(&mut self) {
        let height = (self.canvas_height - 4.0).max(MIN_LINE_HEIGHT);
        let (min, max) = self.zoom_bounds();
        let fits = |zoom: f32, line_height: f32| {
            let lines = self.lines_at(zoom);
            (lines.len() as f32 * line_height) <= height
        };
        let mut lo = min;
        let mut hi = max;
        for _ in 0..48 {
            let mid = (lo * hi).sqrt();
            if fits(mid, self.line_height) {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        if self.breaker == Breaker::Parts {
            let (region_start, region_end) = self.region();
            let longest = self
                .structure
                .occurrences
                .iter()
                .enumerate()
                .filter(|(_, occurrence)| occurrence.start < region_end)
                .map(|(index, occurrence)| {
                    self.structure.end_of(index).min(region_end)
                        - occurrence.start.max(region_start)
                })
                .fold(0.0_f64, f64::max)
                .max(MIN_SPAN_SECS);
            lo = lo.min(self.canvas_width / longest as f32);
        }
        self.zoom = lo;
        // Fill the vertical space with the line height rather than leaving a fifth of the
        // window empty on the right of short blocks.
        let count = self.lines_at(self.zoom).len() as f32;
        if count > 0.0 {
            self.line_height = (height / count).clamp(MIN_LINE_HEIGHT, MAX_LINE_HEIGHT);
        }
        self.scroll = 0.0;
        self.scroll_shown = 0.0;
        self.scroll_velocity = 0.0;
        self.follow_playhead = false;
        self.status = format!("fit piece · {} lines", self.lines_at(self.zoom).len());
    }

    fn zoom_to_range(&mut self) {
        let range = self.session.selection.or(self.session.loop_range);
        if let Some((start, end)) = range {
            if end > start {
                self.zoom = self.canvas_width / (end - start) as f32;
                self.session.playhead = start;
                self.follow_playhead = true;
                self.status = "zoomed to the selection".into();
            }
        }
    }

    fn scroll_to_playhead(&mut self) {
        let lines = self.lines_at(self.zoom);
        if let Some(index) = layout::line_index_at(&lines, self.session.playhead) {
            self.scroll = (index.saturating_sub(2) as f32 * self.line_height).max(0.0);
        }
    }

    // -------------------------------------------------------------- panels

    fn top_bar(&mut self, ui: &mut egui::Ui) {
        let p = self.palette();
        egui::Panel::top("top")
            .frame(
                egui::Frame::new()
                    .fill(p.panel)
                    .inner_margin(egui::Margin::symmetric(12, 8)),
            )
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new("WAVEFORM PROTOTYPE")
                            .size(10.0)
                            .color(p.text_dim),
                    );
                    ui.separator();
                    ui.label(
                        egui::RichText::new(format!(
                            "{}  {}",
                            self.peaks.source,
                            layout::timecode(self.peaks.duration)
                        ))
                        .color(p.text),
                    );
                    if ui
                        .button("Open audio…")
                        .on_hover_text("MP3, OGG, OPUS, FLAC, M4A, WAV, AIFF — whatever symphonia reads")
                        .clicked()
                    {
                        if let Some(path) = rfd::FileDialog::new()
                            .add_filter(
                                "audio",
                                &["mp3", "ogg", "opus", "flac", "m4a", "wav", "aiff"],
                            )
                            .pick_file()
                        {
                            self.open(path);
                        }
                    }
                    ui.separator();
                    ui.label("Line break");
                    egui::ComboBox::from_id_salt("breaker")
                        .selected_text(self.breaker.label())
                        .show_ui(ui, |ui| {
                            for breaker in Breaker::all() {
                                ui.selectable_value(&mut self.breaker, breaker, breaker.label())
                                    .on_hover_text(breaker.hint());
                            }
                        })
                        .response
                        .on_hover_text(self.breaker.hint());
                    ui.separator();
                    ui.label("Look");
                    egui::ComboBox::from_id_salt("look")
                        .selected_text(self.look.label())
                        .show_ui(ui, |ui| {
                            for look in Look::all() {
                                ui.selectable_value(&mut self.look, look, look.label())
                                    .on_hover_text(look.hint());
                            }
                        })
                        .response
                        .on_hover_text(self.look.hint());
                    ui.checkbox(&mut self.numbers, "line numbers");
                    ui.separator();
                    ui.label("Part colours");
                    egui::ComboBox::from_id_salt("part-palette")
                        .selected_text(self.part_palette.label())
                        .show_ui(ui, |ui| {
                            for palette in model::PartPalette::all() {
                                if ui
                                    .selectable_value(
                                        &mut self.part_palette,
                                        palette,
                                        palette.label(),
                                    )
                                    .on_hover_text(palette.hint())
                                    .clicked()
                                {
                                    self.apply_part_palette();
                                }
                            }
                        })
                        .response
                        .on_hover_text(self.part_palette.hint());
                    ui.separator();
                    ui.label("Theme");
                    egui::ComboBox::from_id_salt("theme")
                        .selected_text(self.theme_preset.label())
                        .show_ui(ui, |ui| {
                            for preset in ThemePreset::all() {
                                ui.selectable_value(
                                    &mut self.theme_preset,
                                    preset,
                                    preset.label(),
                                );
                            }
                        });
                });
                ui.horizontal(|ui| {
                    let (min_zoom, max_zoom) = self.zoom_bounds();
                    let mut zoom = self.zoom.clamp(min_zoom, max_zoom);
                    let zoom_response = ui
                        .scope(|ui| {
                            style_sliders(ui, p);
                            ui.add(
                                egui::Slider::new(&mut zoom, min_zoom..=max_zoom)
                                    .logarithmic(true)
                                    .show_value(false)
                                    .trailing_fill(true)
                                    .text("zoom"),
                            )
                        })
                        .inner;
                    if zoom_response
                        .on_hover_text(
                            "Ctrl+wheel or pinch. Left: the whole region in one line. Right: 0.1 s per line.",
                        )
                        .changed()
                    {
                        self.zoom = zoom;
                        self.follow_playhead = true;
                    }
                    let nominal =
                        f64::from(self.canvas_width) / f64::from(self.zoom.max(1e-3));
                    let prefix = if self.breaker == Breaker::Parts { "≤ " } else { "" };
                    ui.label(
                        egui::RichText::new(format!(
                            "{prefix}{:.2}s/line",
                            nominal.max(MIN_SPAN_SECS)
                        ))
                        .color(p.text_dim)
                        .size(11.0),
                    );
                    if ui
                        .button("Fit piece")
                        .on_hover_text("Whole piece in the window: time zoom and line height (f)")
                        .clicked()
                    {
                        self.fit_to_screen();
                    }
                    ui.separator();
                    ui.scope(|ui| {
                        style_sliders(ui, p);
                        ui.add(
                            egui::Slider::new(
                                &mut self.line_height,
                                MIN_LINE_HEIGHT..=MAX_LINE_HEIGHT,
                            )
                            .show_value(false)
                            .trailing_fill(true)
                            .text("line height"),
                        );
                    });
                    ui.separator();
                    for (index, layer) in self.layers.iter_mut().enumerate() {
                        ui.checkbox(&mut layer.visible, "");
                        let (rect, _) = ui.allocate_exact_size(vec2(9.0, 9.0), Sense::hover());
                        let painter = ui.painter().clone();
                        painter.rect_filled(rect, 2.0, layer.color);
                        let active = index == self.active_layer;
                        let label = egui::RichText::new(format!(
                            "{} ({})",
                            layer.name,
                            layer.marks.len()
                        ))
                        .size(11.0);
                        let label = if active {
                            label.color(p.text).strong()
                        } else {
                            label.color(p.text_dim)
                        };
                        if ui
                            .selectable_label(active, label)
                            .on_hover_text("Active layer: new marks land here")
                            .clicked()
                        {
                            self.active_layer = index;
                        }
                    }
                });
                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new(format!(
                            "{}   selection {}   loop {}",
                            layout::timecode(self.session.playhead),
                            self.session
                                .selection
                                .map(|(a, b)| format!(
                                    "{} → {}",
                                    layout::timecode(a),
                                    layout::timecode(b)
                                ))
                                .unwrap_or_else(|| "—".into()),
                            match (self.loop_range(), self.session.loop_on) {
                                (Some((a, b)), on) => format!(
                                    "{} → {} {}",
                                    layout::timecode(a),
                                    layout::timecode(b),
                                    if on { "on" } else { "off" }
                                ),
                                _ => "—".into(),
                            }
                        ))
                        .size(11.0)
                        .color(p.text),
                    );
                    ui.separator();
                    let scroll_max = self.max_scroll();
                    let scroll_text = if scroll_max <= 0.5 {
                        "scroll · fits".to_string()
                    } else {
                        format!(
                            "scroll {:.0}/{:.0}",
                            self.scroll_shown.clamp(0.0, scroll_max),
                            scroll_max
                        )
                    };
                    ui.label(
                        egui::RichText::new(scroll_text)
                            .size(11.0)
                            .color(p.text_dim),
                    );
                    if let Some((layer, time)) = self.selected_mark {
                        ui.separator();
                        ui.label(
                            egui::RichText::new(format!(
                                "mark {} on {}",
                                layout::timecode(time),
                                self.layers[layer].name
                            ))
                            .size(11.0)
                            .color(p.text),
                        );
                    }
                    if let Some((start, end)) = self.session.isolate {
                        ui.separator();
                        if ui
                            .button(
                                egui::RichText::new(format!(
                                    "isolated {} → {}  ✕",
                                    layout::timecode(start),
                                    layout::timecode(end)
                                ))
                                .color(p.isolate),
                            )
                            .on_hover_text("Show the whole piece again (i)")
                            .clicked()
                        {
                            self.toggle_isolate();
                        }
                    }
                    if !self.status.is_empty() {
                        ui.separator();
                        ui.label(
                            egui::RichText::new(&self.status)
                                .size(11.0)
                                .color(Color32::from_rgb(150, 200, 160)),
                        );
                    }
                    if let Some(error) = &self.error {
                        ui.separator();
                        ui.label(egui::RichText::new(error).size(11.0).color(p.loop_colour));
                    }
                });
                self.workspace_row(ui);
                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new("PROTOTYPE VARIABLES")
                            .size(9.0)
                            .color(p.text_dim),
                    );
                    ui.separator();
                    ui.label("Scroll");
                    egui::ComboBox::from_id_salt("scroll-model")
                        .selected_text(self.scroll_model.label())
                        .show_ui(ui, |ui| {
                            for model in ScrollModel::all() {
                                ui.selectable_value(
                                    &mut self.scroll_model,
                                    model,
                                    model.label(),
                                );
                            }
                        });
                    ui.label("Zoom link");
                    egui::ComboBox::from_id_salt("zoom-link")
                        .selected_text(self.zoom_link.label())
                        .show_ui(ui, |ui| {
                            for link in ZoomLink::all() {
                                ui.selectable_value(&mut self.zoom_link, link, link.label());
                            }
                        });
                    ui.label("Playhead");
                    egui::ComboBox::from_id_salt("playhead-style")
                        .selected_text(self.playhead_style.label())
                        .show_ui(ui, |ui| {
                            for style in PlayheadStyle::all() {
                                ui.selectable_value(
                                    &mut self.playhead_style,
                                    style,
                                    style.label(),
                                );
                            }
                        });
                    ui.label("Marks");
                    egui::ComboBox::from_id_salt("mark-style")
                        .selected_text(self.mark_style.label())
                        .show_ui(ui, |ui| {
                            for style in MarkStyle::all() {
                                ui.selectable_value(&mut self.mark_style, style, style.label());
                            }
                        });
                    ui.label("Selection/loop");
                    egui::ComboBox::from_id_salt("selection-model")
                        .selected_text(self.selection_model.label())
                        .show_ui(ui, |ui| {
                            for model in SelectionModel::all() {
                                ui.selectable_value(
                                    &mut self.selection_model,
                                    model,
                                    model.label(),
                                );
                            }
                        });
                    ui.label("Range look");
                    egui::ComboBox::from_id_salt("selection-style")
                        .selected_text(self.selection_style.label())
                        .show_ui(ui, |ui| {
                            for style in SelectionStyle::all() {
                                ui.selectable_value(
                                    &mut self.selection_style,
                                    style,
                                    style.label(),
                                );
                            }
                        });
                });
            });
    }
    fn rail(&mut self, ui: &mut egui::Ui) {
        let p = self.palette();
        egui::Panel::right("minimap")
            .resizable(false)
            .exact_size(52.0)
            .frame(egui::Frame::new().fill(p.panel))
            .show(ui, |ui| {
                let (rect, response) =
                    ui.allocate_exact_size(ui.available_size(), Sense::click_and_drag());
                let painter = ui.painter_at(rect);
                painter.rect_filled(rect, 0.0, p.bg);
                let (region_start, region_end) = self.region();
                let span = (region_end - region_start).max(1e-6);
                let y_of = |t: f64| {
                    rect.top() + ((t - region_start) / span).clamp(0.0, 1.0) as f32 * rect.height()
                };
                // Part colours as whole bands, not one strip per sampled row.
                let first_occurrence = self
                    .structure
                    .occurrences
                    .partition_point(|occurrence| occurrence.start <= region_start)
                    .saturating_sub(1);
                for index in first_occurrence..self.structure.occurrences.len() {
                    let occurrence = &self.structure.occurrences[index];
                    if occurrence.start >= region_end {
                        break;
                    }
                    let start = occurrence.start.max(region_start);
                    let end = self.structure.end_of(index).min(region_end);
                    if end <= start {
                        continue;
                    }
                    let colour = self.part_colour(index);
                    painter.rect_filled(
                        Rect::from_min_max(
                            pos2(rect.left(), y_of(start)),
                            pos2(rect.right(), y_of(end)),
                        ),
                        0.0,
                        alpha(colour, 70),
                    );
                }
                // The waveform: a continuous silhouette, one row per pixel, one muted colour.
                let rows = (rect.height().ceil() as usize).max(1);
                let row_height = rect.height() / rows as f32;
                let half = (rect.width() - 4.0).max(4.0) * 0.5;
                let centre = rect.center().x;
                for row in 0..rows {
                    let t0 = region_start + span * row as f64 / rows as f64;
                    let t1 = region_start + span * (row + 1) as f64 / rows as f64;
                    let (lo, hi) = self.peaks.range(t0, t1);
                    let amplitude = lo.abs().max(hi).clamp(0.0, 1.0) * half;
                    let y = rect.top() + row as f32 * row_height;
                    painter.rect_filled(
                        Rect::from_min_max(
                            pos2(centre - amplitude, y),
                            pos2(centre + amplitude, y + row_height),
                        ),
                        0.0,
                        alpha(p.wave_peak, 170),
                    );
                }
                match self.selection_model {
                    SelectionModel::Unified => {
                        if let Some((start, end)) = self.session.selection {
                            let band = Rect::from_min_max(
                                pos2(rect.left(), y_of(start)),
                                pos2(rect.right(), y_of(end)),
                            );
                            painter.rect_filled(band, 0.0, alpha(p.loop_colour, 40));
                            painter.rect_stroke(
                                band,
                                0.0,
                                Stroke::new(2.0, p.loop_colour),
                                StrokeKind::Inside,
                            );
                        }
                    }
                    SelectionModel::Separate => {
                        for (range, colour, width) in [
                            (self.session.loop_range, p.loop_colour, 2.0),
                            (self.session.selection, p.selection, 1.5),
                        ] {
                            let Some((start, end)) = range else { continue };
                            let band = Rect::from_min_max(
                                pos2(rect.left(), y_of(start)),
                                pos2(rect.right(), y_of(end)),
                            );
                            painter.rect_filled(band, 0.0, alpha(colour, 34));
                            painter.rect_stroke(
                                band,
                                0.0,
                                Stroke::new(width, colour),
                                StrokeKind::Inside,
                            );
                        }
                    }
                }
                // The view: an elevator thumb, full width, no margin.
                let lines = self.lines_at(self.zoom);
                let content = lines.len() as f32 * self.line_height;
                let visible = self.canvas_height.max(1.0);
                let fraction = (visible / content.max(1.0)).clamp(0.04, 1.0);
                let thumb_height = rect.height() * fraction;
                let scroll = self.scroll_shown.clamp(0.0, (content - visible).max(0.0));
                let thumb_top = rect.top() + (scroll / content.max(1.0)) * rect.height();
                let thumb = Rect::from_min_size(
                    pos2(rect.left(), thumb_top),
                    vec2(rect.width(), thumb_height),
                );
                painter.rect_filled(thumb, 0.0, alpha(p.text, 18));
                painter.rect_stroke(
                    thumb,
                    0.0,
                    Stroke::new(1.0, alpha(p.text, 150)),
                    StrokeKind::Inside,
                );
                // The playhead, over the thumb.
                let playhead_y = y_of(self.session.playhead);
                painter.line_segment(
                    [
                        pos2(rect.left(), playhead_y),
                        pos2(rect.right(), playhead_y),
                    ],
                    Stroke::new(1.5, p.playhead),
                );

                let page = visible.max(self.line_height);
                let clamp_scroll = |value: f32| value.clamp(0.0, (content - visible).max(0.0));
                if response.drag_started_by(PointerButton::Primary) {
                    if let Some(pos) = response
                        .ctx
                        .input(|i| i.pointer.press_origin())
                        .or_else(|| response.interact_pointer_pos())
                    {
                        if thumb.contains(pos) {
                            self.minimap_grab = Some(pos.y - thumb_top);
                        } else {
                            // A click beside the thumb pages, like a scrollbar.
                            self.scroll = clamp_scroll(if pos.y < thumb_top {
                                self.scroll - page
                            } else {
                                self.scroll + page
                            });
                            self.scroll_shown = self.scroll;
                            self.follow_playhead = false;
                        }
                    }
                }
                if response.dragged_by(PointerButton::Primary) {
                    if let (Some(grab), Some(pos)) =
                        (self.minimap_grab, response.interact_pointer_pos())
                    {
                        let top = (pos.y - grab - rect.top()).clamp(0.0, rect.height());
                        self.scroll = clamp_scroll((top / rect.height()) * content);
                        self.scroll_shown = self.scroll;
                        self.follow_playhead = false;
                    }
                }
                if response.drag_stopped() {
                    self.minimap_grab = None;
                }
                self.wheel_controls(ui, response.hovered(), self.canvas_rect);
                if response.clicked() {
                    if let Some(pos) = response.interact_pointer_pos() {
                        if !thumb.contains(pos) {
                            self.scroll = clamp_scroll(if pos.y < thumb_top {
                                self.scroll - page
                            } else {
                                self.scroll + page
                            });
                            self.scroll_shown = self.scroll;
                            self.follow_playhead = false;
                        }
                    }
                }
            });
    }
    fn gutter(&self) -> f32 {
        if self.numbers { GUTTER_WIDTH } else { 0.0 }
    }
    fn waveform(&mut self, ui: &mut egui::Ui) {
        let (rect, response) = ui.allocate_exact_size(ui.available_size(), Sense::click_and_drag());
        self.canvas_height = rect.height();
        self.canvas_rect = rect;
        self.canvas_width = (rect.width() - self.gutter()).max(1.0);
        self.rendered_frames = self.rendered_frames.saturating_add(1);
        // The panel or the window changing the width re-fits the piece: a narrower canvas that
        // still showed the old span would hide a line's worth of music.
        if self.opened
            && self.last_canvas_width > 0.0
            && (self.canvas_width - self.last_canvas_width).abs() > 1.0
        {
            self.fit_to_screen();
        }
        self.last_canvas_width = self.canvas_width;
        if !self.opened && self.rendered_frames >= 2 {
            self.opened = true;
            self.fit_to_screen();
        }
        // A screenshot must use the window size of the frame it captures, not the one the shot
        // was set up with: the window is still being resized on the first frames.
        if let Some(span) = self.capture_span {
            if span > 0.0 {
                self.zoom = self.canvas_width / span as f32;
            } else {
                self.fit_to_screen();
            }
            self.follow_playhead = true;
        }
        self.clamp_zoom();
        let view = self.view(rect);
        if self.follow_playhead || self.playing {
            self.follow_in(&view, rect);
        }
        self.wheel_controls(ui, response.hovered(), rect);
        self.hover_on_canvas(ui, &view, rect);
        self.wave_input(&response, &view);
        self.paint_waveform(ui, rect, &view);
    }
    fn max_scroll(&self) -> f32 {
        let content = self.lines_at(self.zoom).len() as f32 * self.line_height;
        (content - self.canvas_height).max(0.0)
    }

    fn animate_scroll(&mut self, ctx: &egui::Context) {
        let max = self.max_scroll();
        self.scroll = self.scroll.clamp(0.0, max);
        self.scroll_shown = self.scroll_shown.clamp(0.0, max);
        match self.scroll_model {
            ScrollModel::Instant => self.scroll_shown = self.scroll,
            ScrollModel::Smooth => {
                let delta = self.scroll - self.scroll_shown;
                if delta.abs() > 0.5 {
                    self.scroll_shown += delta * 0.35;
                    ctx.request_repaint();
                } else {
                    self.scroll_shown = self.scroll;
                }
            }
            ScrollModel::Inertia => {
                if self.scroll_velocity.abs() > 0.05 {
                    self.scroll_shown = (self.scroll_shown + self.scroll_velocity).clamp(0.0, max);
                    self.scroll_velocity *= 0.86;
                    self.scroll = self.scroll_shown;
                    ctx.request_repaint();
                } else {
                    self.scroll_velocity = 0.0;
                    self.scroll_shown = self.scroll_shown.clamp(0.0, max);
                }
            }
        }
    }

    /// Wheel, pinch and alt-wheel behave the same over the canvas and over the rail.
    fn wheel_controls(&mut self, ui: &egui::Ui, hovered: bool, rect: Rect) {
        if !hovered {
            return;
        }
        // Read the wheel events themselves, not egui's smoothed delta: each scroll model
        // smooths on its own, and `Instant` has to be instant.
        let (scroll, ctrl_scroll, ctrl, alt) = ui.input(|i| {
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
            (
                scroll,
                ctrl_scroll,
                i.modifiers.ctrl || i.modifiers.command,
                i.modifiers.alt,
            )
        });
        let pinch = ui.input(|i| i.zoom_delta());
        if ctrl || ctrl_scroll != 0.0 || (pinch - 1.0).abs() > 0.001 {
            // Keep what is under the cursor where it is. The time axis has no horizontal pan
            // in this stack, so the anchor is vertical: the row under the pointer stays under
            // the pointer.
            let anchor = ui.input(|i| i.pointer.hover_pos()).and_then(|pos| {
                let view = self.view(rect);
                self.locate(&view, rect, pos)
                    .map(|(_, time)| (time, pos.y - rect.top()))
            });
            let factor = if ctrl_scroll != 0.0 {
                (ctrl_scroll * 0.002).exp()
            } else if (pinch - 1.0).abs() > 0.001 {
                pinch
            } else {
                1.0
            };
            self.zoom = (self.zoom * factor).clamp(1e-3, 1.0e6);
            self.clamp_zoom();
            self.scroll_velocity = 0.0;
            match self.zoom_link {
                ZoomLink::Time => {}
                ZoomLink::Both => {
                    self.line_height =
                        (self.line_height * factor).clamp(MIN_LINE_HEIGHT, MAX_LINE_HEIGHT);
                }
                ZoomLink::Gentle => {
                    self.line_height =
                        (self.line_height * factor.sqrt()).clamp(MIN_LINE_HEIGHT, MAX_LINE_HEIGHT);
                }
            }
            if let Some((time, offset_y)) = anchor {
                let line_height = self.line_height;
                let lines = self.lines_at(self.zoom);
                if let Some(index) = layout::line_index_at(&lines, time) {
                    let max = (lines.len() as f32 * line_height - self.canvas_height).max(0.0);
                    self.scroll =
                        (index as f32 * line_height - offset_y + line_height * 0.5).clamp(0.0, max);
                    self.scroll_shown = self.scroll;
                    self.scroll_velocity = 0.0;
                }
            }
            ui.ctx().request_repaint();
        } else if alt && scroll != 0.0 {
            self.line_height =
                (self.line_height + scroll * 0.06).clamp(MIN_LINE_HEIGHT, MAX_LINE_HEIGHT);
            ui.ctx().request_repaint();
        } else if scroll != 0.0 {
            let max = self.max_scroll();
            if max <= 0.5 {
                return;
            }
            let target = (self.scroll - scroll).clamp(0.0, max);
            self.scroll = target;
            match self.scroll_model {
                ScrollModel::Instant => {
                    self.scroll_shown = target;
                }
                ScrollModel::Smooth => {}
                ScrollModel::Inertia => {
                    // The notch moves the view at once, then the velocity glides; a notch the
                    // other way moves at once and cancels the glide.
                    self.scroll_shown = target;
                    self.scroll_velocity =
                        (self.scroll_velocity - scroll * 0.5).clamp(-140.0, 140.0);
                }
            }
            self.follow_playhead = false;
            ui.ctx().request_repaint();
        }
    }

    fn clamp_zoom(&mut self) {
        let (min, max) = self.zoom_bounds();
        self.zoom = self.zoom.clamp(min, max);
    }

    fn view(&self, rect: Rect) -> View {
        let wave = Rect::from_min_max(pos2(rect.left() + self.gutter(), rect.top()), rect.max);
        let zoom = self.zoom.max(1e-3);
        let span = (wave.width().max(1.0) / zoom) as f64;
        let lines = layout::build_lines(self.region(), self.breaker, span, &self.structure);
        let content = lines.len() as f32 * self.line_height;
        let max_scroll = (content - rect.height()).max(0.0);
        View {
            wave,
            lines,
            line_height: self.line_height,
            scroll: self.scroll_shown.clamp(0.0, max_scroll),
            zoom,
        }
    }
    fn follow_in(&mut self, view: &View, rect: Rect) {
        let Some(index) = layout::line_index_at(&view.lines, self.session.playhead) else {
            return;
        };
        let y = index as f32 * view.line_height - self.scroll;
        if y < 0.0 {
            self.scroll = index as f32 * view.line_height - rect.height() * 0.15;
        } else if y + view.line_height > rect.height() {
            self.scroll = index as f32 * view.line_height - rect.height() * 0.6;
        }
        let content = view.lines.len() as f32 * view.line_height;
        self.scroll = self.scroll.clamp(0.0, (content - rect.height()).max(0.0));
        self.scroll_velocity = 0.0;
    }

    fn locate(&self, view: &View, rect: Rect, pos: Pos2) -> Option<(usize, f64)> {
        if view.lines.is_empty() {
            return None;
        }
        let local_y = pos.y - rect.top() + view.scroll;
        let index =
            ((local_y / view.line_height).floor().max(0.0) as usize).min(view.lines.len() - 1);
        let line = view.lines[index];
        let offset = (pos.x - view.wave.left()).max(0.0);
        let time = layout::x_to_time(offset, &line, view.zoom);
        Some((index, time))
    }

    fn edge_at(&self, view: &View, pos: Pos2, rect: Rect) -> Option<Edge> {
        if view.lines.is_empty() {
            return None;
        }
        let index = ((pos.y - rect.top() + view.scroll) / view.line_height)
            .floor()
            .max(0.0) as usize;
        let Some(line) = view.lines.get(index.min(view.lines.len() - 1)) else {
            return None;
        };
        let offset = pos.x - view.wave.left();
        if offset < 0.0 || offset > layout::line_width(line, view.zoom) {
            return None;
        }
        let time = layout::x_to_time(offset, line, view.zoom);
        let mut best: Option<(f32, Edge)> = None;
        for (range, start_edge, end_edge) in [
            (self.session.loop_range, Edge::LoopStart, Edge::LoopEnd),
            (
                self.session.selection,
                Edge::SelectionStart,
                Edge::SelectionEnd,
            ),
        ] {
            let Some((start, end)) = range else { continue };
            for (boundary, edge) in [(start, start_edge), (end, end_edge)] {
                let distance = ((boundary - time) as f32 * view.zoom).abs();
                if distance <= EDGE_GRAB_PX && best.is_none_or(|(d, _)| distance < d) {
                    best = Some((distance, edge));
                }
            }
        }
        best.map(|(_, edge)| edge)
    }

    fn wave_input(&mut self, response: &egui::Response, view: &View) {
        let rect = response.rect;
        if response.hovered() {
            if let Some(pos) = response.hover_pos() {
                if self.mark_at(view, pos, rect).is_some() {
                    response.ctx.set_cursor_icon(CursorIcon::Grab);
                } else if self.edge_at(view, pos, rect).is_some() {
                    response.ctx.set_cursor_icon(CursorIcon::ResizeHorizontal);
                }
            }
        }
        let alt = response.ctx.input(|i| i.modifiers.alt);
        if response.drag_started_by(PointerButton::Primary) {
            // The drag threshold is crossed a few pixels away from where the button went down;
            // test the marks and edges at the press origin, or a grab becomes a new selection.
            let origin = response
                .ctx
                .input(|i| i.pointer.press_origin())
                .or_else(|| response.interact_pointer_pos());
            if let Some(pos) = origin {
                if let Some((layer, mark)) = self.mark_at(view, pos, rect) {
                    // A mark wins over the waveform: pressing it selects it and starts a move,
                    // one undo step per drag.
                    self.active_layer = layer;
                    self.selected_mark = Some((layer, mark));
                    self.dragging_mark = Some((layer, mark));
                    self.mark_dragged = false;
                    self.follow_playhead = false;
                } else if alt {
                    if let Some((_, time)) = self.locate(view, rect, pos) {
                        self.add_mark_at(self.active_layer, time);
                    }
                } else if let Some(edge) = self.edge_at(view, pos, rect) {
                    self.dragging_edge = Some(edge);
                    self.follow_playhead = false;
                } else if let Some((_, t)) = self.locate(view, rect, pos) {
                    self.drag_anchor = Some(t);
                    self.session.selection = Some((t, t));
                    self.follow_playhead = false;
                }
            }
        }
        if response.dragged_by(PointerButton::Primary) {
            if let (Some((layer, mark)), Some(pos)) =
                (self.dragging_mark, response.interact_pointer_pos())
            {
                if let Some((_, time)) = self.locate(view, rect, pos) {
                    // The undo step opens on the first real move, not on the press: clicking a
                    // mark to select it must not fill the history with no-ops.
                    if (time - mark).abs() > 1e-9 && !self.mark_dragged {
                        self.push_undo();
                        self.mark_dragged = true;
                    }
                    self.move_mark(layer, mark, time);
                    self.dragging_mark = Some((layer, time));
                    self.selected_mark = Some((layer, time));
                    self.status = format!(
                        "mark {} on {}",
                        layout::timecode(time),
                        self.layers[layer].name
                    );
                }
            } else if let (Some(edge), Some(pos)) =
                (self.dragging_edge, response.interact_pointer_pos())
            {
                if let Some((_, t)) = self.locate(view, rect, pos) {
                    self.drag_edge(edge, t);
                }
            } else if let (Some(anchor), Some(pos)) =
                (self.drag_anchor, response.interact_pointer_pos())
            {
                if let Some((_, t)) = self.locate(view, rect, pos) {
                    self.session.selection = Some((anchor.min(t), anchor.max(t)));
                }
            }
        }
        if response.drag_stopped() {
            self.dragging_edge = None;
            self.dragging_mark = None;
            self.mark_dragged = false;
            self.drag_anchor = None;
            if self
                .session
                .selection
                .is_some_and(|(a, b)| (b - a).abs() < 0.005)
            {
                self.session.selection = None;
            }
        }
        if response.double_clicked() {
            if let Some(pos) = response.interact_pointer_pos() {
                if let Some((_, t)) = self.locate(view, rect, pos) {
                    if let Some(index) = self.structure.occurrence_at(t) {
                        self.session.selection = Some((
                            self.structure.occurrences[index].start,
                            self.structure.end_of(index),
                        ));
                        self.status = format!(
                            "selected {} {} → {} (l to loop it)",
                            self.structure.parts[self.structure.occurrences[index].part].name,
                            layout::timecode(self.session.selection.unwrap().0),
                            layout::timecode(self.session.selection.unwrap().1),
                        );
                    }
                }
            }
        } else if response.clicked_by(PointerButton::Primary) {
            if let Some(pos) = response.interact_pointer_pos() {
                if let Some((layer, mark)) = self.mark_at(view, pos, rect) {
                    self.active_layer = layer;
                    self.selected_mark = Some((layer, mark));
                    self.status = format!(
                        "mark {} on {} (drag to move, delete to remove)",
                        layout::timecode(mark),
                        self.layers[layer].name
                    );
                } else if let Some((index, t)) = self.locate(view, rect, pos) {
                    // Past the end of a short block, there is no time to point at: the click
                    // goes to the start of the line, as in a text editor.
                    let line = view.lines[index];
                    let beyond_block =
                        pos.x - view.wave.left() > layout::line_width(&line, view.zoom);
                    self.seek(if beyond_block { line.start } else { t });
                    self.session.selection = None;
                    self.selected_mark = None;
                }
            }
        }
    }

    fn drag_edge(&mut self, edge: Edge, t: f64) {
        let (region_start, region_end) = self.region();
        let t = t.clamp(region_start, region_end);
        match edge {
            Edge::LoopStart => {
                if let Some((start, end)) = self.session.loop_range {
                    self.session.loop_range = Some((t.min(end - 0.005).max(region_start), end));
                    self.session.loop_on = true;
                    let _ = start;
                }
            }
            Edge::LoopEnd => {
                if let Some((start, end)) = self.session.loop_range {
                    self.session.loop_range = Some((start, t.max(start + 0.005).min(region_end)));
                    self.session.loop_on = true;
                    let _ = end;
                }
            }
            Edge::SelectionStart => {
                if let Some((start, end)) = self.session.selection {
                    self.session.selection = Some((t.min(end - 0.005).max(region_start), end));
                    let _ = start;
                }
            }
            Edge::SelectionEnd => {
                if let Some((start, end)) = self.session.selection {
                    self.session.selection = Some((start, t.max(start + 0.005).min(region_end)));
                    let _ = end;
                }
            }
        }
    }

    fn paint_waveform(&self, ui: &egui::Ui, rect: Rect, view: &View) {
        let p = self.palette();
        let painter = ui.painter_at(rect);
        painter.rect_filled(
            rect,
            0.0,
            if self.look == Look::Blocks {
                p.surface
            } else {
                p.bg
            },
        );
        if self.numbers {
            painter.rect_filled(
                Rect::from_min_max(rect.min, pos2(view.wave.left(), rect.bottom())),
                0.0,
                p.gutter_bg,
            );
            painter.line_segment(
                [
                    pos2(view.wave.left(), rect.top()),
                    pos2(view.wave.left(), rect.bottom()),
                ],
                Stroke::new(1.0, p.line_edge),
            );
        }
        if view.lines.is_empty() {
            return;
        }
        let lh = view.line_height;
        let first = (view.scroll / lh).floor().max(0.0) as usize;
        let last = (((view.scroll + rect.height()) / lh).ceil() as usize + 1).min(view.lines.len());

        for (index, line) in view.lines.iter().enumerate().take(last).skip(first) {
            let line_rect = Rect::from_min_size(
                pos2(rect.left(), rect.top() + index as f32 * lh - view.scroll),
                vec2(rect.width(), lh),
            );
            self.paint_line(&painter, view, line_rect, index, line);
        }

        // The playhead line is highlighted as a whole rather than flagged with a triangle.
        if let Some(index) = layout::line_index_at(&view.lines, self.session.playhead) {
            if index >= first && index < last {
                let y = rect.top() + index as f32 * lh - view.scroll;
                painter.rect_filled(
                    Rect::from_min_size(pos2(rect.left(), y), vec2(rect.width(), lh)),
                    0.0,
                    alpha(p.playhead, 18),
                );
            }
        }

        // Loop and selection: one shape across every line they cross, with steps at the line
        // boundaries and no rule through the band itself.
        match self.selection_model {
            SelectionModel::Unified => {
                if let Some(range) = self.session.selection {
                    self.paint_band(&painter, rect, view, first, last, range, p.loop_colour, 2.0);
                }
            }
            SelectionModel::Separate => {
                for (range, colour, thickness) in [
                    (self.session.selection, p.selection, 1.0),
                    (self.session.loop_range, p.loop_colour, 2.0),
                ] {
                    if let Some(range) = range {
                        self.paint_band(
                            &painter, rect, view, first, last, range, colour, thickness,
                        );
                    }
                }
            }
        }
        self.paint_playhead(&painter, rect, view, first, last);
    }
    fn paint_line(
        &self,
        painter: &egui::Painter,
        view: &View,
        line_rect: Rect,
        index: usize,
        line: &Line,
    ) {
        let p = self.palette();
        let card_width = layout::line_width(line, view.zoom).min(view.wave.width());
        // The tracks of ticket 09: in the one-canvas arrangement the extra rows live inside the
        // line, so the canvas keeps the window and the structure stays where it already was
        // (inside the block). Every other arrangement paints its tracks outside the canvas.
        let top_rows = self.tracks.per_line_top();
        let wave = Rect::from_min_size(
            pos2(view.wave.left(), line_rect.top() + 1.0 + top_rows),
            vec2(card_width, (line_rect.height() - 3.0 - top_rows).max(6.0)),
        );
        painter.rect_filled(
            line_rect,
            0.0,
            if self.look == Look::Blocks {
                p.surface
            } else {
                p.bg
            },
        );
        // The band covers the chord row as well: the chords are the top of the part's card, not
        // a strip floating above it.
        let card = Rect::from_min_max(pos2(wave.left(), line_rect.top() + 1.0), wave.max);

        // The parts clipped to this line, in order.
        let mut segments: Vec<(usize, f64, f64)> = Vec::new();
        let first = self
            .structure
            .occurrences
            .partition_point(|occurrence| occurrence.start <= line.start)
            .saturating_sub(1);
        for occurrence_index in first..self.structure.occurrences.len() {
            let occurrence = &self.structure.occurrences[occurrence_index];
            if occurrence.start >= line.end {
                break;
            }
            let lo = occurrence.start.max(line.start);
            let hi = self.structure.end_of(occurrence_index).min(line.end);
            if hi > lo {
                segments.push((occurrence_index, lo, hi));
            }
        }
        if segments.is_empty() {
            return;
        }

        let ribbon_height = (wave.height() * 0.32).clamp(9.0, 16.0);
        let tall_enough = line_rect.height() >= 18.0;

        // 1. The part bands. No vertical rule anywhere: the colour change is the boundary.
        for &(occurrence_index, lo, hi) in &segments {
            let colour = self.part_colour(occurrence_index);
            let ignored = self.structure.is_ignored(occurrence_index);
            let x1 = view.wave.left() + layout::time_to_x(lo, line, view.zoom);
            let x2 = view.wave.left() + layout::time_to_x(hi, line, view.zoom);
            match self.look {
                Look::Wash => {
                    painter.rect_filled(
                        Rect::from_min_max(pos2(x1, card.top()), pos2(x2, card.bottom())),
                        0.0,
                        alpha(colour, if ignored { 18 } else { 40 }),
                    );
                }
                Look::Blocks => {
                    let block = Rect::from_min_max(
                        pos2(x1 + 2.0, card.top() + 1.0),
                        pos2((x2 - 2.0).max(x1 + 3.0), card.bottom() - 1.0),
                    );
                    painter.rect_filled(
                        block,
                        CornerRadius::same(3),
                        if ignored { alpha(colour, 120) } else { colour },
                    );
                }
                Look::Ribbon => {
                    let ribbon = Rect::from_min_max(
                        pos2(x1, card.top()),
                        pos2(x2, card.top() + ribbon_height),
                    );
                    painter.rect_filled(ribbon, 0.0, colour);
                }
            }
        }

        // 2. The waveform, over the bands.
        let wave_area = match self.look {
            Look::Ribbon => {
                Rect::from_min_max(pos2(wave.left(), wave.top() + ribbon_height), wave.max)
            }
            _ => wave,
        };
        let wave_colour = match self.look {
            Look::Blocks => alpha(BLACK, 150),
            _ => alpha(p.wave, 195),
        };
        if self.look == Look::Blocks {
            // The blocks are inset from the card; clipping the waveform to each block keeps it
            // from running past the colour on the surface.
            for &(_, lo, hi) in &segments {
                let x1 = view.wave.left() + layout::time_to_x(lo, line, view.zoom);
                let x2 = view.wave.left() + layout::time_to_x(hi, line, view.zoom);
                let clip = Rect::from_min_max(
                    pos2(x1 + 2.0, wave.top()),
                    pos2((x2 - 2.0).max(x1 + 2.0), wave.bottom()),
                );
                self.paint_wave(
                    &painter.with_clip_rect(clip),
                    wave_area,
                    line,
                    view,
                    wave_colour,
                );
            }
        } else {
            self.paint_wave(painter, wave_area, line, view, wave_colour);
        }

        // A part that does not count recedes: a veil of the surface colour over its waveform.
        for &(occurrence_index, lo, hi) in &segments {
            if !self.structure.is_ignored(occurrence_index) {
                continue;
            }
            let x1 = view.wave.left() + layout::time_to_x(lo, line, view.zoom);
            let x2 = view.wave.left() + layout::time_to_x(hi, line, view.zoom);
            painter.rect_filled(
                Rect::from_min_max(pos2(x1, wave.top()), pos2(x2, wave.bottom())),
                0.0,
                alpha(p.surface, 120),
            );
        }

        // 1b. A hovered part, from the canvas or from its header in the panel, is outlined.
        let hovered = self.hover;
        for &(occurrence_index, _, _) in &segments {
            let lit = match hovered {
                Some(Hover::Occurrence(index)) => index == occurrence_index,
                Some(other) => {
                    other.part(&self.structure)
                        == Some(self.structure.occurrences[occurrence_index].part)
                }
                None => false,
            };
            if lit {
                painter.rect_stroke(
                    card.expand(-1.0),
                    CornerRadius::same(2),
                    Stroke::new(1.5, p.text),
                    StrokeKind::Inside,
                );
            }
        }

        // 2b. The chord labels, over the card the bands painted: they are the top of the part.
        if top_rows > 0.0 {
            let row = Rect::from_min_max(
                pos2(wave.left(), line_rect.top() + 1.0),
                pos2(wave.right(), wave.top()),
            );
            self.paint_chord_row(painter, row, line, view.zoom);
        }

        // 3. Marks and spans of every visible layer.
        for (layer_index, layer) in self.layers.iter().enumerate() {
            if !self.layer_visible(layer_index) {
                continue;
            }
            let active = layer_index == self.active_layer;
            for (mark_index, mark) in layer.marks.iter().enumerate() {
                if *mark < line.start || *mark >= line.end {
                    continue;
                }
                let x = view.wave.left() + layout::time_to_x(*mark, line, view.zoom);
                let end = layer.marks.get(mark_index + 1).copied().unwrap_or(*mark);
                let span_end = end.min(line.end);
                if span_end > *mark {
                    let x2 = view.wave.left() + layout::time_to_x(span_end, line, view.zoom);
                    painter.rect_filled(
                        Rect::from_min_max(pos2(x, wave.top()), pos2(x2, wave.bottom())),
                        0.0,
                        alpha(layer.color, 18),
                    );
                }
                let colour = alpha(layer.color, if active { 245 } else { 190 });
                match self.mark_style {
                    MarkStyle::Halo => {
                        painter.line_segment(
                            [pos2(x, wave.top()), pos2(x, wave.bottom())],
                            Stroke::new(3.5, alpha(p.surface, 220)),
                        );
                        painter.line_segment(
                            [pos2(x, wave.top()), pos2(x, wave.bottom())],
                            Stroke::new(1.5, colour),
                        );
                    }
                    MarkStyle::Notch => {
                        painter.line_segment(
                            [pos2(x, wave.top()), pos2(x, wave.bottom())],
                            Stroke::new(1.5, colour),
                        );
                        if line_rect.height() > 16.0 {
                            painter.add(egui::Shape::convex_polygon(
                                vec![
                                    pos2(x - 6.0, wave.top()),
                                    pos2(x + 6.0, wave.top()),
                                    pos2(x, wave.top() + 8.0),
                                ],
                                alpha(p.surface, 230),
                                Stroke::NONE,
                            ));
                            painter.line_segment(
                                [pos2(x, wave.top() + 8.0), pos2(x, wave.top() + 14.0)],
                                Stroke::new(1.5, colour),
                            );
                        }
                    }
                    MarkStyle::Dot => {
                        // The hairline starts under the disc: a mark is a bead on the line, not
                        // a line with a bead skewered on top. The white and dark edges give the
                        // groove of a Win95 control without a grey slab.
                        let dot = pos2(x, wave.top() + 4.0);
                        let start = pos2(x, wave.top() + 8.0);
                        let end = pos2(x, wave.bottom() + 1.5);
                        painter.line_segment(
                            [start, end],
                            Stroke::new(1.0, alpha(Color32::WHITE, 70)),
                        );
                        painter.line_segment(
                            [start + vec2(1.5, 0.0), end + vec2(1.5, 0.0)],
                            Stroke::new(1.0, alpha(BLACK, 70)),
                        );
                        painter.line_segment([start, end], Stroke::new(1.5, colour));
                        if line_rect.height() > 14.0 {
                            painter.circle_filled(dot, 3.5, alpha(p.surface, 240));
                            painter.circle_stroke(dot, 3.5, Stroke::new(1.5, colour));
                        }
                    }
                }
                if self.hover == Some(Hover::Mark(layer_index, mark_index)) {
                    painter.circle_stroke(pos2(x, wave.top() + 4.0), 6.0, Stroke::new(1.5, p.text));
                }
                // A mark can carry a label: it is drawn beside the bead, in a colour that reads
                // on the block under it.
                if line_rect.height() > 20.0 {
                    if let Some(label) = workspace::demo_mark_label(layer_index, mark_index) {
                        let back = self
                            .structure
                            .occurrence_at(*mark)
                            .map(|occurrence| self.part_colour(occurrence))
                            .unwrap_or(p.surface);
                        painter.text(
                            pos2(x + 8.0, wave.top() + 1.0),
                            Align2::LEFT_TOP,
                            label,
                            FontId::proportional(8.5),
                            alpha(contrasting_text(back), 230),
                        );
                    }
                }
                if self.selected_mark == Some((layer_index, *mark)) {
                    painter.circle_stroke(pos2(x, wave.top() + 7.0), 7.0, Stroke::new(1.5, p.text));
                }
            }
        }

        // 4. Part names, at the top of their band.
        if tall_enough {
            for &(occurrence_index, lo, hi) in &segments {
                let colour = self.part_colour(occurrence_index);
                let x1 = view.wave.left() + layout::time_to_x(lo, line, view.zoom);
                let x2 = view.wave.left() + layout::time_to_x(hi, line, view.zoom);
                if x2 - x1 < 26.0 {
                    continue;
                }
                let name =
                    &self.structure.parts[self.structure.occurrences[occurrence_index].part].name;
                match self.look {
                    Look::Wash => {
                        let chip =
                            Rect::from_min_size(pos2(x1 + 6.0, wave.top() + 5.0), vec2(6.0, 6.0));
                        painter.rect_filled(chip, CornerRadius::same(1), colour);
                        painter.text(
                            pos2(x1 + 17.0, wave.top() + 4.0),
                            Align2::LEFT_TOP,
                            name,
                            FontId::proportional(10.5),
                            alpha(p.text, 225),
                        );
                    }
                    Look::Blocks => {
                        painter.text(
                            pos2(x1 + 9.0, wave.top() + 4.0),
                            Align2::LEFT_TOP,
                            name,
                            FontId::proportional(10.5),
                            contrasting_text(colour),
                        );
                    }
                    Look::Ribbon => {
                        if ribbon_height >= 10.0 {
                            painter.text(
                                pos2(x1 + 6.0, wave.top() + ribbon_height * 0.5),
                                Align2::LEFT_CENTER,
                                name,
                                FontId::proportional(9.5),
                                contrasting_text(colour),
                            );
                        }
                    }
                }
            }
        }

        // 5. The line number, when the gutter is on.
        if self.numbers {
            painter.text(
                pos2(10.0, line_rect.center().y),
                Align2::LEFT_CENTER,
                format!("{}", index + 1),
                FontId::monospace(9.0),
                p.text_dim,
            );
        }
    }

    /// One filled column per pixel of the card: a clean envelope, no gaps.
    /// The waveform envelope: two columns per pixel, one colour, so it reads as a solid shape
    /// rather than a set of drawn lines.
    fn paint_wave(
        &self,
        painter: &egui::Painter,
        area: Rect,
        line: &Line,
        view: &View,
        colour: Color32,
    ) {
        if area.width() < 2.0 || area.height() < 2.0 {
            return;
        }
        let columns = ((area.width() * 2.0).ceil() as usize).clamp(2, 3000);
        let step = area.width() / columns as f32;
        let mid = area.center().y;
        let amplitude = area.height() * 0.46;
        let mut shapes = Vec::with_capacity(columns);
        for column in 0..columns {
            let x = area.left() + column as f32 * step;
            let t = layout::x_to_time(x - view.wave.left(), line, view.zoom);
            let (lo, hi) = self.peaks.at(t);
            let top = mid - hi.clamp(-1.0, 1.0) * amplitude;
            let bottom = mid - lo.clamp(-1.0, 1.0) * amplitude;
            shapes.push(egui::Shape::rect_filled(
                Rect::from_min_max(pos2(x, top), pos2(x + step.max(0.5), bottom.max(top + 0.5))),
                0.0,
                colour,
            ));
        }
        painter.extend(shapes);
    }

    /// Fill and outline one loop or selection band. The fill is per line (the lines are the only
    /// thing the rows know about); the outline is a single polyline around the union, so no rule
    /// crosses the band at a line break.
    #[allow(clippy::too_many_arguments)]
    fn paint_band(
        &self,
        painter: &egui::Painter,
        rect: Rect,
        view: &View,
        first: usize,
        last: usize,
        range: (f64, f64),
        colour: Color32,
        thickness: f32,
    ) {
        let p = self.palette();
        let (start, end) = range;
        // top, bottom, left x, right x, does the band start here, does it end here
        let mut rows: Vec<(f32, f32, f32, f32, bool, bool)> = Vec::new();
        for (index, line) in view.lines.iter().enumerate().take(last).skip(first) {
            let lo = start.max(line.start);
            let hi = end.min(line.end);
            if hi <= lo {
                continue;
            }
            let y = rect.top() + index as f32 * view.line_height - view.scroll;
            let a = view.wave.left() + layout::time_to_x(lo, line, view.zoom);
            let b = view.wave.left() + layout::time_to_x(hi, line, view.zoom);
            rows.push((
                y + 1.0,
                y + view.line_height - 2.0,
                a,
                b,
                start >= line.start && start < line.end,
                end > line.start && end <= line.end,
            ));
        }
        if rows.is_empty() {
            return;
        }
        for &(top, bottom, a, b, _, _) in &rows {
            let rect = Rect::from_min_max(pos2(a, top), pos2(b, bottom));
            match self.selection_style {
                SelectionStyle::Fill => {
                    painter.rect_filled(rect, 0.0, alpha(colour, 30));
                }
                SelectionStyle::Rounded => {
                    painter.rect_filled(rect, CornerRadius::same(4), alpha(colour, 30));
                }
                SelectionStyle::TopBar => {
                    painter.rect_filled(
                        Rect::from_min_max(pos2(a, top), pos2(b, top + 5.0)),
                        0.0,
                        alpha(colour, 210),
                    );
                }
                SelectionStyle::Brackets => {}
            }
        }
        // The outline depends on the look: a full rectangle for Fill and Rounded, two brackets
        // per row otherwise, and nothing but the top band for TopBar.
        let mut segments: Vec<(Pos2, Pos2)> = Vec::new();
        match self.selection_style {
            SelectionStyle::Fill | SelectionStyle::Rounded => {
                segments.push((pos2(rows[0].2, rows[0].0), pos2(rows[0].3, rows[0].0)));
                let tail = rows.last().expect("rows is not empty");
                segments.push((pos2(tail.2, tail.1), pos2(tail.3, tail.1)));
                for &(top, bottom, a, b, starts, ends) in &rows {
                    if starts {
                        segments.push((pos2(a, top), pos2(a, bottom)));
                    }
                    if ends {
                        segments.push((pos2(b, top), pos2(b, bottom)));
                    }
                }
                for index in 1..rows.len() {
                    let (_, previous_bottom, a1, b1, _, _) = rows[index - 1];
                    let (top, _, a2, b2, _, _) = rows[index];
                    if (previous_bottom - top).abs() > 0.5 {
                        continue;
                    }
                    let mut intervals: Vec<(f32, f32)> = Vec::new();
                    if b1 <= a2 || b2 <= a1 {
                        intervals.push((a1, b1));
                        intervals.push((a2, b2));
                    } else {
                        if (a1 - a2).abs() > 0.01 {
                            intervals.push((a1.min(a2), a1.max(a2)));
                        }
                        if (b1 - b2).abs() > 0.01 {
                            intervals.push((b1.min(b2), b1.max(b2)));
                        }
                    }
                    for (lo, hi) in intervals {
                        if hi - lo > 0.5 {
                            segments.push((pos2(lo, top), pos2(hi, top)));
                        }
                    }
                }
            }
            SelectionStyle::Brackets => {
                for &(top, bottom, a, b, _, _) in &rows {
                    segments.push((pos2(a, top + 2.0), pos2(a, bottom - 2.0)));
                    segments.push((pos2(b, top + 2.0), pos2(b, bottom - 2.0)));
                }
                // Short inward caps on the first and last row close the brackets.
                segments.push((pos2(rows[0].2, rows[0].0), pos2(rows[0].2 + 8.0, rows[0].0)));
                segments.push((pos2(rows[0].3, rows[0].0), pos2(rows[0].3 - 8.0, rows[0].0)));
                let tail = rows.last().expect("rows is not empty");
                segments.push((pos2(tail.2, tail.1), pos2(tail.2 + 8.0, tail.1)));
                segments.push((pos2(tail.3, tail.1), pos2(tail.3 - 8.0, tail.1)));
            }
            SelectionStyle::TopBar => {
                for &(top, bottom, a, b, _, _) in &rows {
                    segments.push((pos2(a, top), pos2(a, bottom)));
                    segments.push((pos2(b, top), pos2(b, bottom)));
                }
            }
        }
        for (from, to) in segments {
            if self.look == Look::Blocks {
                painter.line_segment(
                    [from, to],
                    Stroke::new(thickness + 3.0, alpha(p.surface, 200)),
                );
            }
            painter.line_segment([from, to], Stroke::new(thickness + 1.0, colour));
        }
        // Handles only where the real boundaries are.
        for &(top, _, a, b, starts, ends) in &rows {
            if view.line_height < 14.0 {
                break;
            }
            if starts {
                painter.rect_filled(
                    Rect::from_center_size(pos2(a, top + 3.0), vec2(6.0, 4.0)),
                    1.0,
                    colour,
                );
            }
            if ends {
                painter.rect_filled(
                    Rect::from_center_size(pos2(b, top + 3.0), vec2(6.0, 4.0)),
                    1.0,
                    colour,
                );
            }
        }
    }
    fn paint_playhead(
        &self,
        painter: &egui::Painter,
        rect: Rect,
        view: &View,
        first: usize,
        last: usize,
    ) {
        let p = self.palette();
        let Some(index) = layout::line_index_at(&view.lines, self.session.playhead) else {
            return;
        };
        if index < first || index >= last {
            return;
        }
        let line = view.lines[index];
        let x = (view.wave.left() + layout::time_to_x(self.session.playhead, &line, view.zoom))
            .min(view.wave.right());
        let y = rect.top() + index as f32 * view.line_height - view.scroll;
        let top = y + 1.0;
        let bottom = y + view.line_height - 2.0;
        painter.line_segment(
            [pos2(x, top), pos2(x, bottom)],
            Stroke::new(2.0, p.playhead),
        );
        match self.playhead_style {
            PlayheadStyle::Line => {}
            PlayheadStyle::Triangle => {
                painter.add(egui::Shape::convex_polygon(
                    vec![pos2(x - 6.0, top), pos2(x + 6.0, top), pos2(x, top + 9.0)],
                    p.playhead,
                    Stroke::NONE,
                ));
            }
            PlayheadStyle::Caret => {
                painter.line_segment(
                    [pos2(x - 6.0, top + 2.0), pos2(x, top + 9.0)],
                    Stroke::new(2.0, p.playhead),
                );
                painter.line_segment(
                    [pos2(x + 6.0, top + 2.0), pos2(x, top + 9.0)],
                    Stroke::new(2.0, p.playhead),
                );
            }
        }
    }
    fn hint_bar(&mut self, ctx: &egui::Context) {
        let p = self.palette();
        #[allow(deprecated)]
        let area = egui::Area::new(egui::Id::new("hint-bar"));
        area.anchor(Align2::CENTER_BOTTOM, vec2(0.0, -12.0))
            .show(ctx, |ui| {
                egui::Frame::new()
                    .fill(alpha(p.panel, 242))
                    .stroke(Stroke::new(1.0, p.line_edge))
                    .corner_radius(CornerRadius::same(12))
                    .inner_margin(egui::Margin::symmetric(10, 6))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.label(
                                egui::RichText::new(
                                    "drag select · l loop it · z zoom it · i isolate it · f fit · space play · h help",
                                )
                                .size(10.0)
                                .color(p.text_dim),
                            );
                            ui.separator();
                            let (rect, _) =
                                ui.allocate_exact_size(vec2(9.0, 9.0), Sense::hover());
                            ui.painter().rect_filled(rect, 2.0, p.selection);
                            ui.label(
                                egui::RichText::new("selection").size(10.0).color(p.text_dim),
                            );
                            let (rect, _) =
                                ui.allocate_exact_size(vec2(9.0, 9.0), Sense::hover());
                            ui.painter().rect_filled(rect, 2.0, p.loop_colour);
                            ui.label(
                                egui::RichText::new("loop").size(10.0).color(p.text_dim),
                            );
                            let (rect, _) =
                                ui.allocate_exact_size(vec2(9.0, 9.0), Sense::hover());
                            ui.painter().rect_filled(rect, 2.0, p.isolate);
                            ui.label(
                                egui::RichText::new("isolate").size(10.0).color(p.text_dim),
                            );
                        });
                    });
            });
    }

    fn help_window(&mut self, ctx: &egui::Context) {
        let p = self.palette();
        if !self.show_help {
            return;
        }
        egui::Window::new("Waveform prototype — no sound")
            .open(&mut self.show_help)
            .collapsible(false)
            .resizable(true)
            .default_width(600.0)
            .default_pos(pos2(360.0, 100.0))
            .show(ctx, |ui| {
                ui.set_max_width(600.0);
                ui.add(
                    egui::Label::new(
                        egui::RichText::new(
                            "Throwaway prototype for the multi-line waveform. The playhead runs \
                             on a fake clock: there is no audio output. Annotations (parts, marks, \
                             loop) are generated, not read from a project file.",
                        )
                        .size(12.0),
                    )
                    .wrap(),
                );
                ui.separator();
                for (key, action) in [
                    ("drag", "select a range (left button only)"),
                    ("drag an edge", "move a selection or loop boundary"),
                    ("double click", "select the part under the pointer"),
                    ("l", "loop the selection; with none, arm the loop"),
                    ("z", "zoom so the selection or loop fills one line"),
                    ("i", "isolate the selection or loop, or come back"),
                    ("f", "fit the whole piece on screen"),
                    ("space / s", "play / stop (fake clock)"),
                    ("← →", "seek 1 s (shift: 5 s)"),
                    ("↑ ↓", "same column, previous / next line"),
                    ("home / end", "start / end of the line (ctrl: of the piece)"),
                    ("n / p", "next / previous part change"),
                    ("[ / ]", "previous / next mark on the active layer"),
                    ("c / esc", "clear the loop / the selection"),
                    ("m", "add a mark at the playhead, on the active layer"),
                    ("alt + click", "add a mark under the pointer"),
                    ("drag a mark", "move it (one undo step per drag)"),
                    ("delete", "remove the selected mark"),
                    ("ctrl+z / ctrl+shift+z", "undo / redo the marks"),
                    ("click a layer name", "make it the active layer"),
                    ("1 / 2", "continuous · break at part changes"),
                    (
                        "ctrl + wheel",
                        "zoom; wheel scrolls; alt + wheel changes line height",
                    ),
                ] {
                    ui.horizontal(|ui| {
                        ui.label(
                            egui::RichText::new(format!("{key:<15}"))
                                .monospace()
                                .size(11.0)
                                .color(p.playhead),
                        );
                        ui.add(
                            egui::Label::new(egui::RichText::new(action).size(11.0).color(p.text))
                                .wrap(),
                        );
                    });
                }
            });
    }

    // ------------------------------------------------------------ capture

    fn capture_step(&mut self, ctx: &egui::Context) {
        let Some(mut capture) = self.capture.take() else {
            return;
        };
        let shots = shots();
        if capture.stage >= shots.len() {
            self.capture_span = None;
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            return;
        }
        if let Some(pending) = capture.pending.take() {
            let image = pending.lock().unwrap().take();
            match image {
                Some(image) => {
                    let path = capture
                        .dir
                        .join(format!("{}.ppm", shots[capture.stage].name));
                    if let Err(error) = write_ppm(&path, &image) {
                        eprintln!("screenshot failed: {error:#}");
                    } else {
                        println!("wrote {}", path.display());
                    }
                    capture.stage += 1;
                    capture.settle = 0;
                    capture.applied = false;
                    let stage = capture.stage;
                    self.capture = Some(capture);
                    if stage < shots.len() {
                        ctx.request_repaint();
                    } else {
                        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                    }
                }
                None => {
                    capture.pending = Some(pending);
                    self.capture = Some(capture);
                    ctx.request_repaint();
                }
            }
            return;
        }
        if !capture.applied {
            if self.rendered_frames < 2 {
                self.capture = Some(capture);
                ctx.request_repaint();
                return;
            }
            let stage = capture.stage;
            self.capture = Some(capture);
            self.apply_shot(stage);
            if let Some(capture) = &mut self.capture {
                capture.applied = true;
            }
            ctx.request_repaint();
            return;
        }
        if capture.settle < 3 {
            capture.settle += 1;
            self.capture = Some(capture);
            ctx.request_repaint();
            return;
        }
        println!(
            "shot {} zoom {:.1} span {:.2}s lines {} scroll {:.0} playhead {:.1}",
            shots[capture.stage].name,
            self.zoom,
            f64::from(self.canvas_width) / f64::from(self.zoom),
            self.lines_at(self.zoom).len(),
            self.scroll,
            self.session.playhead,
        );
        let slot = Arc::new(Mutex::new(None));
        let writer = Arc::clone(&slot);
        ctx.request_screenshot(move |image| {
            *writer.lock().unwrap() = Some(image);
        });
        capture.pending = Some(slot);
        self.capture = Some(capture);
        ctx.request_repaint();
    }
}

/// `--scene-bench`: the egui side of the toolkit comparison, so the "scene build" row of the
/// report has two sides instead of one. Times one headless egui pass at the five zoom/line-height
/// pairs the GPUI spike measures, and reports the shape count next to it.
///
/// The unit differs from the GPUI number on purpose and the report says so: GPUI's
/// `canvas::build` is geometry only, while this is layout + shape building + tessellation, which
/// is everything egui does on the CPU before the GPU sees a frame. Both are read against 16 ms.
pub fn scene_bench(peaks: crate::peaks::Peaks) {
    use std::time::Instant;

    let mut app = Prototype::new(peaks);
    app.opened = true;
    app.show_help = false;
    app.breaker = Breaker::Parts;
    app.look = Look::Blocks;
    let ctx = egui::Context::default();
    let screen = Rect::from_min_size(Pos2::ZERO, vec2(1440.0, 900.0));

    println!("scene build, 1440 x 900 screen, one headless egui pass");
    println!(
        "{:>10} {:>8} {:>8} {:>10} {:>10}",
        "px/s", "line px", "lines", "shapes", "frame ms"
    );

    for (zoom, line_height) in [
        (240.0_f32, 64.0_f32),
        (900.0, 64.0),
        (900.0, 28.0),
        (4000.0, 64.0),
        (20_000.0, 64.0),
    ] {
        app.zoom = zoom;
        app.line_height = line_height;
        app.scroll = 0.0;
        app.scroll_shown = 0.0;
        app.session.playhead = app.structure.duration() * 0.4;

        let input = || egui::RawInput {
            screen_rect: Some(screen),
            ..Default::default()
        };

        // Two warm-up passes: the first frame fits the piece, the second settles the layout.
        for _ in 0..2 {
            let mut out = ctx.run_ui(input(), |ui| app.frame(ui));
            out.textures_delta.clear();
        }

        let iterations = 100;
        let mut total = 0.0;
        let mut shapes = 0;
        for _ in 0..iterations {
            let start = Instant::now();
            let mut out = ctx.run_ui(input(), |ui| app.frame(ui));
            total += start.elapsed().as_secs_f64() * 1000.0;
            shapes = out.shapes.len();
            out.textures_delta.clear();
        }

        println!(
            "{zoom:>10.0} {line_height:>8.0} {:>8} {shapes:>10} {:>10.3}",
            app.lines_at(app.zoom).len(),
            total / iterations as f64
        );
    }
}

/// Black text on a light part colour, white on a dark one.
fn contrasting_text(colour: Color32) -> Color32 {
    let luminance = 0.299 * f32::from(colour.r())
        + 0.587 * f32::from(colour.g())
        + 0.114 * f32::from(colour.b());
    if luminance > 140.0 {
        Color32::from_rgb(18, 20, 24)
    } else {
        Color32::from_rgb(250, 250, 252)
    }
}

fn write_ppm(path: &std::path::Path, image: &egui::ColorImage) -> anyhow::Result<()> {
    use std::io::Write;
    let mut out = Vec::with_capacity(image.pixels.len() * 3 + 32);
    write!(out, "P6\n{} {}\n255\n", image.size[0], image.size[1])?;
    for pixel in &image.pixels {
        out.extend_from_slice(&[pixel.r(), pixel.g(), pixel.b()]);
    }
    std::fs::write(path, out)?;
    Ok(())
}

/// The only document state this prototype can change: the marks of every layer.
#[derive(Clone)]
struct Snapshot {
    marks: Vec<Vec<f64>>,
}

struct View {
    wave: Rect,
    lines: Vec<Line>,
    line_height: f32,
    scroll: f32,
    zoom: f32,
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::{Event, Modifiers, MouseWheelSource, MouseWheelUnit, TouchPhase};

    fn build() -> Prototype {
        let mut app = Prototype::new(crate::peaks::synthetic(120.0, 1));
        app.opened = true;
        app.show_help = false;
        app.zoom = 400.0;
        app.line_height = 56.0;
        app.scroll_model = ScrollModel::Inertia;
        app
    }

    fn canvas_pos() -> Pos2 {
        pos2(600.0, 420.0)
    }

    fn frame(ctx: &egui::Context, app: &mut Prototype, events: Vec<Event>) {
        let mut input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1200.0, 700.0))),
            ..Default::default()
        };
        input.events = events;
        let mut output = ctx.run_ui(input, |ui| app.frame(ui));
        // Headless: nothing uploads the font texture, so drop the delta explicitly.
        output.textures_delta.clear();
    }

    fn settle(ctx: &egui::Context, app: &mut Prototype) {
        for _ in 0..4 {
            frame(ctx, app, vec![Event::PointerMoved(canvas_pos())]);
        }
    }

    fn wheel(delta_y: f32) -> Event {
        Event::MouseWheel {
            unit: MouseWheelUnit::Point,
            delta: vec2(0.0, delta_y),
            phase: TouchPhase::Move,
            source: MouseWheelSource::Wheel,
            modifiers: Modifiers::NONE,
        }
    }

    #[test]
    fn inertia_moves_on_the_notch_and_keeps_gliding() {
        let ctx = egui::Context::default();
        let mut app = build();
        settle(&ctx, &mut app);
        assert!(
            app.max_scroll() > 50.0,
            "the test needs overflow: lines {} max {}",
            app.lines_at(app.zoom).len(),
            app.max_scroll()
        );

        app.scroll = 0.0;
        app.scroll_shown = 0.0;
        app.scroll_velocity = 0.0;

        frame(
            &ctx,
            &mut app,
            vec![Event::PointerMoved(canvas_pos()), wheel(-60.0)],
        );
        let after_notch = app.scroll_shown;
        assert!(
            after_notch > 1.0,
            "the notch did not move the scroll: {after_notch}"
        );

        for _ in 0..8 {
            frame(&ctx, &mut app, vec![Event::PointerMoved(canvas_pos())]);
        }
        assert!(
            app.scroll_shown > after_notch + 5.0,
            "no glide after the notch: notch {after_notch}, later {}",
            app.scroll_shown
        );
    }

    #[test]
    fn instant_moves_on_the_notch_and_stops() {
        let ctx = egui::Context::default();
        let mut app = build();
        app.scroll_model = ScrollModel::Instant;
        settle(&ctx, &mut app);
        app.scroll = 0.0;
        app.scroll_shown = 0.0;
        frame(
            &ctx,
            &mut app,
            vec![Event::PointerMoved(canvas_pos()), wheel(-60.0)],
        );
        let after_notch = app.scroll_shown;
        assert!(after_notch > 1.0);
        for _ in 0..8 {
            frame(&ctx, &mut app, vec![Event::PointerMoved(canvas_pos())]);
        }
        assert!(
            (app.scroll_shown - after_notch).abs() < 0.5,
            "instant kept moving: {after_notch} -> {}",
            app.scroll_shown
        );
    }

    #[test]
    fn an_opposite_notch_reverses_inertia_at_once() {
        let ctx = egui::Context::default();
        let mut app = build();
        settle(&ctx, &mut app);
        app.scroll = 200.0;
        app.scroll_shown = 200.0;
        app.scroll_velocity = 0.0;
        frame(
            &ctx,
            &mut app,
            vec![Event::PointerMoved(canvas_pos()), wheel(-60.0)],
        );
        let down = app.scroll_shown;
        frame(
            &ctx,
            &mut app,
            vec![Event::PointerMoved(canvas_pos()), wheel(60.0)],
        );
        assert!(
            app.scroll_shown < down,
            "opposite notch did not reverse: {down} -> {}",
            app.scroll_shown
        );
    }
}
