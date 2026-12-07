//! Ticket #11's document: marks that carry a label, and the six switches the gesture question
//! asks. An egui pass built this and was thrown away with its crate; what survives is the shape of
//! the question, carried here onto gpui-kit.
//!
//! Nothing in this file touches `Window` or `App`. The canvas asks it where the pointer lands, the
//! view asks it when a drag opens its undo step, the panel reads its layers. The snap threshold,
//! the hit test, the layer arming rule and the undo moments are therefore testable with no display
//! server at all — which is the half of this ticket a screenshot cannot settle.

use crate::model;
use crate::palette::Color32;

/// A pointer this close to a mark still hits it, in pixels at any zoom.
pub const HIT_PX: f32 = 6.0;
/// A placed or moved mark snaps to a candidate this close, in pixels at any zoom.
pub const SNAP_PX: f32 = 8.0;

/// A mark: a point in the piece and the name it carries.
///
/// The id is what the selection and the panel rows key on. It is not the timecode, which changes
/// when the mark moves, and it is not the index, which changes when a neighbour is deleted — the
/// egui pass's finding, kept because it is a property of the domain rather than of the toolkit.
#[derive(Clone, Debug, PartialEq)]
pub struct Mark {
    pub id: u64,
    pub time: f64,
    pub label: String,
}

#[derive(Clone, Debug)]
pub struct Layer {
    pub name: String,
    pub color: Color32,
    pub marks: Vec<Mark>,
    pub visible: bool,
}

impl Layer {
    pub fn times(&self) -> impl DoubleEndedIterator<Item = f64> + '_ {
        self.marks.iter().map(|mark| mark.time)
    }

    fn index_of(&self, id: u64) -> Option<usize> {
        self.marks.iter().position(|mark| mark.id == id)
    }
}

/// A mark named by its layer and its id — what a selection holds, what the panel rows and their
/// `ElementId`s key on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Target {
    pub layer: usize,
    pub mark: u64,
}

/// The undoable half of the document: the layers and their marks, and nothing else. The session —
/// playhead, selection, loop — is saved but never undone (ADR-0003).
#[derive(Clone, Debug, Default)]
pub struct Document {
    pub layers: Vec<Layer>,
    next_id: u64,
}

impl Document {
    /// The demo content, with a label seeded into each mark. The labels come from the layer and
    /// the index *once*, at seed time: from then on a name belongs to its point, so moving or
    /// deleting a neighbour cannot shift it to another mark.
    pub fn demo(model_layers: &[model::Layer]) -> Self {
        let mut next_id = 1;
        let layers = model_layers
            .iter()
            .enumerate()
            .map(|(layer, source)| Layer {
                name: source.name.clone(),
                color: source.color,
                visible: source.visible,
                marks: source
                    .marks
                    .iter()
                    .enumerate()
                    .map(|(index, &time)| {
                        let id = next_id;
                        next_id += 1;
                        Mark {
                            id,
                            time,
                            label: demo_label(layer, index).to_owned(),
                        }
                    })
                    .collect(),
            })
            .collect();
        Self { layers, next_id }
    }

    pub fn count(&self) -> usize {
        self.layers.iter().map(|layer| layer.marks.len()).sum()
    }

    pub fn time_of(&self, target: Target) -> Option<f64> {
        self.mark(target).map(|mark| mark.time)
    }

    pub fn label_of(&self, target: Target) -> Option<&str> {
        self.mark(target).map(|mark| mark.label.as_str())
    }

    fn mark(&self, target: Target) -> Option<&Mark> {
        let layer = self.layers.get(target.layer)?;
        layer.marks.get(layer.index_of(target.mark)?)
    }

    /// Place a mark in a layer, keeping the layer ordered by time. Returns the new mark.
    pub fn place(&mut self, layer: usize, time: f64, label: impl Into<String>) -> Option<Target> {
        let marks = &mut self.layers.get_mut(layer)?.marks;
        let id = self.next_id;
        self.next_id += 1;
        let at = marks.partition_point(|mark| mark.time <= time);
        marks.insert(
            at,
            Mark {
                id,
                time,
                label: label.into(),
            },
        );
        Some(Target { layer, mark: id })
    }

    pub fn delete(&mut self, target: Target) -> bool {
        let Some(layer) = self.layers.get_mut(target.layer) else {
            return false;
        };
        let Some(index) = layer.index_of(target.mark) else {
            return false;
        };
        layer.marks.remove(index);
        true
    }

    /// Move a mark, re-sorting its layer. The layer is kept sorted by time so the panel and the
    /// `[`/`]` navigation can read it in order.
    pub fn move_to(&mut self, target: Target, time: f64) -> bool {
        let Some(layer) = self.layers.get_mut(target.layer) else {
            return false;
        };
        let Some(index) = layer.index_of(target.mark) else {
            return false;
        };
        let mut mark = layer.marks.remove(index);
        mark.time = time;
        let at = layer.marks.partition_point(|other| other.time <= time);
        layer.marks.insert(at, mark);
        true
    }

    pub fn rename(&mut self, target: Target, label: impl Into<String>) -> bool {
        let Some(layer) = self.layers.get_mut(target.layer) else {
            return false;
        };
        let Some(index) = layer.index_of(target.mark) else {
            return false;
        };
        layer.marks[index].label = label.into();
        true
    }
}

/// The mark under the pointer: the nearest one inside `tolerance` seconds, searched only in the
/// layers the pointer may reach.
///
/// `only_arms` is the third value of the layer switch: with a layer armed it restricts the hit
/// test as well as placement, so a click can only ever land on the layer being edited.
pub fn target_at(
    document: &Document,
    time: f64,
    tolerance: f64,
    armed: Option<usize>,
    only_arms: bool,
) -> Option<Target> {
    let mut best: Option<(f64, Target)> = None;
    for (index, layer) in document.layers.iter().enumerate() {
        if !layer.visible {
            continue;
        }
        if only_arms && armed.is_some_and(|armed| armed != index) {
            continue;
        }
        for mark in &layer.marks {
            let distance = (mark.time - time).abs();
            if distance > tolerance {
                continue;
            }
            if best.is_none_or(|(closest, _)| distance < closest) {
                best = Some((
                    distance,
                    Target {
                        layer: index,
                        mark: mark.id,
                    },
                ));
            }
        }
    }
    best.map(|(_, target)| target)
}

/// Where a placed or moved mark lands: the nearest candidate inside [`SNAP_PX`] at the current
/// zoom, or the time itself. The threshold is in pixels, so the snap covers the same distance on
/// screen at every zoom rather than a fixed number of seconds.
pub fn snap(time: f64, candidates: &[f64], zoom: f32) -> f64 {
    if zoom <= 0.0 {
        return time;
    }
    let threshold = SNAP_PX as f64 / zoom as f64;
    let mut best: Option<(f64, f64)> = None;
    for &candidate in candidates {
        let distance = (candidate - time).abs();
        if distance <= threshold && best.is_none_or(|(closest, _)| distance < closest) {
            best = Some((distance, candidate));
        }
    }
    best.map_or(time, |(_, candidate)| candidate)
}

/// The times a snap may land on, per the switch: the playhead, the part boundaries, both, or
/// nothing.
pub fn snap_candidates(switch: Snap, playhead: f64, edges: &[f64]) -> Vec<f64> {
    let mut candidates = Vec::new();
    if switch.wants_playhead() {
        candidates.push(playhead);
    }
    if switch.wants_edges() {
        candidates.extend_from_slice(edges);
    }
    candidates
}

/// Emit the cyclic switch: the variants in order, each with the word the panel draws.
macro_rules! cycle_switch {
    ($ty:ident { $($variant:ident => $label:literal),+ $(,)? }) => {
        impl $ty {
            pub const ALL: &'static [Self] = &[$(Self::$variant),+];

            pub fn label(self) -> &'static str {
                match self {
                    $(Self::$variant => $label),+
                }
            }

            pub fn next(self) -> Self {
                let at = Self::ALL.iter().position(|value| *value == self).unwrap_or(0);
                Self::ALL[(at + 1) % Self::ALL.len()]
            }
        }
    };
}

/// The first switch: how a mark is placed, given the left button's existing jobs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    AltClick,
    ArmedClick,
    Both,
}
cycle_switch!(Place {
    AltClick => "alt+click",
    ArmedClick => "armed click",
    Both => "both",
});

impl Place {
    pub fn accepts_alt_click(self) -> bool {
        matches!(self, Place::AltClick | Place::Both)
    }

    pub fn accepts_armed_click(self) -> bool {
        matches!(self, Place::ArmedClick | Place::Both)
    }
}

/// The second: what a placed or moved mark snaps to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Snap {
    Off,
    Playhead,
    PartEdges,
    Both,
}
cycle_switch!(Snap {
    Off => "off",
    Playhead => "playhead",
    PartEdges => "part edges",
    Both => "both",
});

impl Snap {
    pub fn wants_playhead(self) -> bool {
        matches!(self, Snap::Playhead | Snap::Both)
    }

    pub fn wants_edges(self) -> bool {
        matches!(self, Snap::PartEdges | Snap::Both)
    }
}

/// The third: what deletes a mark. The `delete` key works whatever this says — a switch that can
/// leave the user with no way to remove a mark would answer nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Delete {
    Key,
    AltClick,
    ContextMenu,
}
cycle_switch!(Delete {
    Key => "key",
    AltClick => "alt+click",
    ContextMenu => "context menu",
});

impl Delete {
    /// Whether `alt`+click on a mark deletes it instead of placing one over it.
    pub fn accepts_alt_click(self) -> bool {
        matches!(self, Delete::AltClick)
    }
}

/// The fourth: how the layer being edited is chosen, and whether it also gates the hit test.
///
/// The value is called `key cycles` rather than `tab cycles` because on gpui-kit 0.11 plain
/// `tab` is the Root's focus traversal — a canvas listener never sees it, and a key binding
/// cannot be released once added. The cycle is bound to `secondary-tab` instead; the finding is
/// in the README.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LayerSwitch {
    ClickName,
    KeyCycles,
    OnlyArms,
}
cycle_switch!(LayerSwitch {
    ClickName => "click name",
    KeyCycles => "key cycles",
    OnlyArms => "only arms",
});

impl LayerSwitch {
    pub fn accepts_cycle_key(self) -> bool {
        matches!(self, LayerSwitch::KeyCycles)
    }

    /// `only arms` restricts the hit test and placement to the armed layer, so the marks of the
    /// other layers cannot be grabbed by mistake. The other two values leave every visible layer
    /// reachable.
    pub fn only_arms(self) -> bool {
        matches!(self, LayerSwitch::OnlyArms)
    }
}

/// The fifth: where a mark's label is entered.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LabelSwitch {
    PanelOptional,
    PromptOnPlace,
    CanvasDoubleClick,
}
cycle_switch!(LabelSwitch {
    PanelOptional => "panel optional",
    PromptOnPlace => "prompt on place",
    CanvasDoubleClick => "canvas double click",
});

impl LabelSwitch {
    pub fn prompts_on_place(self) -> bool {
        matches!(self, LabelSwitch::PromptOnPlace)
    }

    pub fn edits_on_double_click(self) -> bool {
        matches!(self, LabelSwitch::CanvasDoubleClick)
    }
}

/// The sixth: when a drag of a mark opens its undo step.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DragUndo {
    /// The egui pass's choice: the step opens on the first real move, so selecting a mark does
    /// not fill the history with no-ops.
    FirstMove,
    /// The step opens with the press, before anything moved, without looking at the outcome.
    OnPress,
    /// Nothing is recorded while the pointer is down; the step opens when it comes up, and only
    /// if the mark moved.
    OnRelease,
}
cycle_switch!(DragUndo {
    FirstMove => "first move",
    OnPress => "on press",
    OnRelease => "on release",
});

/// The six switches, as the panel draws them. Each is one question of the ticket.
#[derive(Clone, Copy, Debug)]
pub struct Switches {
    pub place: Place,
    pub snap: Snap,
    pub delete: Delete,
    pub layer: LayerSwitch,
    pub label: LabelSwitch,
    pub drag_undo: DragUndo,
    /// The layer a plain click places into, and the one `only arms` restricts to. `None` until
    /// the first launch picks one.
    pub armed: Option<usize>,
}

impl Default for Switches {
    fn default() -> Self {
        Self {
            place: Place::Both,
            snap: Snap::Off,
            delete: Delete::Key,
            layer: LayerSwitch::ClickName,
            label: LabelSwitch::PanelOptional,
            drag_undo: DragUndo::FirstMove,
            armed: Some(0),
        }
    }
}

/// Undo as document snapshots (ADR-0003), over the marks only, because the marks are the only
/// undoable state this prototype has.
#[derive(Default)]
pub struct History {
    undo: Vec<Vec<Layer>>,
    redo: Vec<Vec<Layer>>,
}

impl History {
    /// Record the state a change is about to leave, and drop the redo branch.
    pub fn open(&mut self, layers: &[Layer]) {
        self.undo.push(layers.to_vec());
        self.redo.clear();
    }

    pub fn undo(&mut self, current: &[Layer]) -> Option<Vec<Layer>> {
        let previous = self.undo.pop()?;
        self.redo.push(current.to_vec());
        Some(previous)
    }

    pub fn redo(&mut self, current: &[Layer]) -> Option<Vec<Layer>> {
        let next = self.redo.pop()?;
        self.undo.push(current.to_vec());
        Some(next)
    }

    pub fn depth(&self) -> usize {
        self.undo.len()
    }

    pub fn redo_depth(&self) -> usize {
        self.redo.len()
    }
}

/// One drag of a mark, and the moment its undo step opens.
///
/// The pre-drag state is captured on the press whatever the policy says, because a step that opens
/// at release has to restore what the mark looked like before the pointer moved it.
pub struct Drag {
    pub target: Target,
    before: Vec<Layer>,
    moved: bool,
    opened: bool,
}

impl Drag {
    pub fn press(
        target: Target,
        document: &Document,
        switch: DragUndo,
        history: &mut History,
    ) -> Self {
        let before = document.layers.to_vec();
        let opened = switch == DragUndo::OnPress;
        if opened {
            history.open(&before);
        }
        Self {
            target,
            before,
            moved: false,
            opened,
        }
    }

    /// The pointer really moved the mark. Under `FirstMove` the step opens here, once.
    pub fn moved(&mut self, switch: DragUndo, history: &mut History) {
        if switch == DragUndo::FirstMove && !self.opened {
            history.open(&self.before);
            self.opened = true;
        }
        self.moved = true;
    }

    /// The pointer came up. Under `OnRelease` the step opens here, and only if the mark moved.
    /// Returns whether the mark was dragged at all.
    pub fn release(mut self, _switch: DragUndo, history: &mut History) -> bool {
        if self.moved && !self.opened {
            history.open(&self.before);
            self.opened = true;
        }
        self.moved
    }
}

/// Demo labels for the seeded marks. The prototype has no project file, so the opening labels are
/// content like the notes are.
pub fn demo_label(layer: usize, index: usize) -> &'static str {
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
    const HARD: [&str; 5] = ["inner voice", "pedal", "rubato", "double time", "vamp"];
    match layer {
        0 => PHRASES[index % PHRASES.len()],
        _ => HARD[index % HARD.len()],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn document() -> Document {
        Document::demo(&[
            model::Layer {
                name: "Phrases".to_owned(),
                color: Color32::from_rgb(90, 200, 170),
                marks: vec![10.0, 20.0, 30.0],
                visible: true,
            },
            model::Layer {
                name: "Hard".to_owned(),
                color: Color32::from_rgb(230, 120, 110),
                marks: vec![15.0],
                visible: true,
            },
        ])
    }

    #[test]
    fn a_label_belongs_to_its_mark_and_survives_a_neighbour() {
        let mut document = document();
        let middle = Target {
            layer: 0,
            mark: document.layers[0].marks[1].id,
        };
        assert_eq!(document.label_of(middle), Some("turnaround"));
        let first = Target {
            layer: 0,
            mark: document.layers[0].marks[0].id,
        };
        assert!(document.delete(first));
        // The moved mark keeps its name: the label is content on the mark, never on the index.
        assert_eq!(document.label_of(middle), Some("turnaround"));
        assert_eq!(document.time_of(middle), Some(20.0));
    }

    #[test]
    fn placing_keeps_the_layer_sorted_by_time() {
        let mut document = document();
        document.place(0, 25.0, "inserted").expect("a layer");
        let times: Vec<f64> = document.layers[0].times().collect();
        assert_eq!(times, vec![10.0, 20.0, 25.0, 30.0]);
    }

    #[test]
    fn the_hit_test_takes_the_nearest_mark_inside_the_tolerance() {
        let document = document();
        // 6 px at 100 px/s is 0.06 s.
        let tolerance = HIT_PX as f64 / 100.0;
        assert_eq!(
            target_at(&document, 20.03, tolerance, Some(0), false),
            Some(Target {
                layer: 0,
                mark: document.layers[0].marks[1].id
            })
        );
        assert_eq!(target_at(&document, 20.5, tolerance, Some(0), false), None);
    }

    #[test]
    fn the_tolerance_is_pixels_so_it_narrows_as_the_zoom_grows() {
        let document = document();
        let coarse = HIT_PX as f64 / 50.0;
        let fine = HIT_PX as f64 / 500.0;
        assert!(target_at(&document, 20.10, coarse, Some(0), false).is_some());
        assert!(target_at(&document, 20.10, fine, Some(0), false).is_none());
    }

    #[test]
    fn only_arms_restricts_the_hit_test_to_the_armed_layer() {
        let document = document();
        let tolerance = HIT_PX as f64 / 100.0;
        // 15 s is the only mark of layer 1; with layer 0 armed and `only arms` on, it is out of
        // reach, and the same click under `click name` finds it.
        assert_eq!(target_at(&document, 15.0, tolerance, Some(0), true), None);
        assert_eq!(
            target_at(&document, 15.0, tolerance, Some(0), false),
            Some(Target {
                layer: 1,
                mark: document.layers[1].marks[0].id
            })
        );
    }

    #[test]
    fn hidden_layers_are_not_hit_tested() {
        let mut document = document();
        document.layers[1].visible = false;
        let tolerance = HIT_PX as f64 / 100.0;
        assert_eq!(target_at(&document, 15.0, tolerance, Some(1), false), None);
    }

    #[test]
    fn the_snap_threshold_is_eight_pixels_at_any_zoom() {
        // 100 px/s: 8 px is 0.08 s.
        assert_eq!(snap(20.05, &[20.0], 100.0), 20.0);
        assert_eq!(snap(20.2, &[20.0], 100.0), 20.2);
        // 1000 px/s: the same 8 px is 0.008 s.
        assert_eq!(snap(20.005, &[20.0], 1000.0), 20.0);
        assert_eq!(snap(20.05, &[20.0], 1000.0), 20.05);
        // The nearest candidate wins, not the first one listed.
        assert_eq!(snap(20.03, &[19.0, 20.0], 100.0), 20.0);
    }

    #[test]
    fn the_snap_switch_chooses_the_candidates() {
        let playhead = 5.0;
        let edges = [12.0, 34.0];
        assert!(snap_candidates(Snap::Off, playhead, &edges).is_empty());
        assert_eq!(snap_candidates(Snap::Playhead, playhead, &edges), vec![5.0]);
        assert_eq!(
            snap_candidates(Snap::PartEdges, playhead, &edges),
            vec![12.0, 34.0]
        );
        assert_eq!(
            snap_candidates(Snap::Both, playhead, &edges),
            vec![5.0, 12.0, 34.0]
        );
    }

    #[test]
    fn the_place_switch_says_which_click_places() {
        assert!(Place::AltClick.accepts_alt_click());
        assert!(!Place::AltClick.accepts_armed_click());
        assert!(Place::ArmedClick.accepts_armed_click());
        assert!(!Place::ArmedClick.accepts_alt_click());
        assert!(Place::Both.accepts_alt_click());
        assert!(Place::Both.accepts_armed_click());
    }

    #[test]
    fn a_drag_opens_its_undo_step_where_the_switch_says() {
        for switch in [DragUndo::FirstMove, DragUndo::OnPress, DragUndo::OnRelease] {
            let mut document = document();
            let mut history = History::default();
            let target = Target {
                layer: 0,
                mark: document.layers[0].marks[0].id,
            };
            let mut drag = Drag::press(target, &document, switch, &mut history);
            if switch == DragUndo::FirstMove {
                assert_eq!(history.depth(), 0, "no step before the mark moves");
            }
            if switch == DragUndo::OnPress {
                assert_eq!(history.depth(), 1, "the press opens the step");
            }
            document.move_to(target, 12.0);
            drag.moved(switch, &mut history);
            let after_move = usize::from(switch != DragUndo::OnRelease);
            assert_eq!(history.depth(), after_move, "{switch:?} during the drag");
            assert!(drag.release(switch, &mut history));
            assert_eq!(history.depth(), 1, "{switch:?} opens exactly one step");
        }
    }

    #[test]
    fn selecting_a_mark_without_moving_it_fills_no_history() {
        for switch in [DragUndo::FirstMove, DragUndo::OnRelease] {
            let document = document();
            let mut history = History::default();
            let target = Target {
                layer: 0,
                mark: document.layers[0].marks[0].id,
            };
            let drag = Drag::press(target, &document, switch, &mut history);
            assert!(!drag.release(switch, &mut history));
            assert_eq!(history.depth(), 0, "{switch:?} records no selection");
        }
        // `on press` is the value that pays for its simplicity with exactly that no-op.
        let document = document();
        let mut history = History::default();
        let target = Target {
            layer: 0,
            mark: document.layers[0].marks[0].id,
        };
        let drag = Drag::press(target, &document, DragUndo::OnPress, &mut history);
        assert!(!drag.release(DragUndo::OnPress, &mut history));
        assert_eq!(history.depth(), 1);
    }

    #[test]
    fn undo_restores_the_marks_and_redo_puts_them_back() {
        let mut document = document();
        let mut history = History::default();
        history.open(&document.layers);
        let first = Target {
            layer: 0,
            mark: document.layers[0].marks[0].id,
        };
        assert!(document.delete(first));
        assert_eq!(document.count(), 3);

        document.layers = history.undo(&document.layers).expect("a step to undo");
        assert_eq!(document.count(), 4);
        document.layers = history.redo(&document.layers).expect("a step to redo");
        assert_eq!(document.count(), 3);
    }

    #[test]
    fn a_new_change_drops_the_redo_branch() {
        let mut document = document();
        let mut history = History::default();
        history.open(&document.layers);
        let first = Target {
            layer: 0,
            mark: document.layers[0].marks[0].id,
        };
        document.delete(first);
        document.layers = history.undo(&document.layers).expect("a step to undo");
        assert_eq!(history.redo_depth(), 1);

        history.open(&document.layers);
        assert_eq!(history.redo_depth(), 0);
    }
}
