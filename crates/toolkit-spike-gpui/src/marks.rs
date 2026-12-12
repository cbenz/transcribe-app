//! Ticket #11's document: marks that carry a label, and the gestures the author settled on.
//!
//! The egui pass built a switchboard of six questions and was thrown away with its crate; the
//! gpui-kit pass asked the same six, the author tried them, and answered. What is left here is the
//! answers, not the comparison: `m` places and toggles, marks carry a label that the panel edits,
//! a drag opens one undo step at its first real move. The issue holds the reasoning.
//!
//! Nothing in this file touches `Window` or `App`. The canvas asks it what to draw, the view asks
//! it where the pointer lands, the panel reads its layers. The hit tolerance, the snap threshold,
//! the toggle and the undo moment are therefore testable with no display server at all — which is
//! the half of this ticket a screenshot cannot settle.

use crate::model;
use crate::palette::Color32;

/// One tolerance for the whole canvas, in pixels at any zoom: how close the pointer — or the
/// playhead, for `m` — has to be to a mark to hit it, and how close a right-click has to be to
/// name it in the context menu. In pixels and not in seconds because what it decides is whether
/// the thing *looks* under the pointer; at 20 px/s a second-wide window would be a quarter of the
/// screen, at 1000 px/s it would be a sliver.
pub const HIT_PX: f32 = 8.0;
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

    pub fn has(&self, target: Target) -> bool {
        self.mark(target).is_some()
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

    /// Move a mark, re-sorting its layer. The layer is kept sorted by time so the panel reads it
    /// in order.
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

/// What `m` did, so the view can keep its selection and its undo stack right.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Toggle {
    Placed(Target),
    /// A mark already sat within the tolerance: `m` took it away instead of stacking a second one
    /// on top of it, which is what a double press would otherwise do.
    Deleted(Target),
}

/// `m`: place a mark at `time`, or remove the mark the playhead is on.
///
/// The tolerance is in seconds and the caller derives it from [`HIT_PX`] and the zoom, so the
/// toggle follows what is on screen: zoomed out, a press removes the mark the playhead visibly
/// sits on, even if that mark is seconds away in time.
pub fn toggle(document: &mut Document, time: f64, tolerance: f64, layer: usize) -> Option<Toggle> {
    if let Some(target) = target_at(document, time, tolerance) {
        return document.delete(target).then_some(Toggle::Deleted(target));
    }
    document
        .place(layer, time, String::new())
        .map(Toggle::Placed)
}

/// The mark under the pointer: the nearest one inside `tolerance` seconds, searched only in the
/// visible layers.
pub fn target_at(document: &Document, time: f64, tolerance: f64) -> Option<Target> {
    let mut best: Option<(f64, Target)> = None;
    for (index, layer) in document.layers.iter().enumerate() {
        if !layer.visible {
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

/// Whether a mark at `time` is painted on the line that spans `[start, end]`.
///
/// A mark sitting exactly on a part break belongs to the line that *ends* there: the break is a
/// gap between two rows, so drawing that mark at the next row's left edge put it inside the
/// following part, where the author read it as vanished.
///
/// `continued` says this line picks up where the previous one stopped, which is what makes the
/// shared time a break rather than the start of a part nobody is editing. It has to be false for
/// the line that opens the visible stack, or a mark on a break would vanish when the row it
/// belongs to scrolls out of view.
pub fn on_line(start: f64, end: f64, continued: bool, time: f64) -> bool {
    if time < start || (continued && time == start) {
        return false;
    }
    time <= end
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

/// The times a placed or moved mark may snap to: the playhead and the part boundaries. The
/// author kept both, so there is no switch left to say which.
pub fn snap_candidates(playhead: f64, edges: &[f64]) -> Vec<f64> {
    let mut candidates = vec![playhead];
    candidates.extend_from_slice(edges);
    candidates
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

/// One drag of a mark. The undo step opens on the first real move: grabbing a mark handle and letting go
/// without moving it is a selection, and selecting does not fill the history.
///
/// The pre-drag state is captured on the press, because the step that opens at the first move has
/// to restore what the mark looked like before the pointer moved it.
pub struct Drag {
    pub target: Target,
    before: Vec<Layer>,
    moved: bool,
    opened: bool,
}

impl Drag {
    pub fn press(target: Target, document: &Document, history: &mut History) -> Self {
        let _ = history;
        Self {
            target,
            before: document.layers.to_vec(),
            moved: false,
            opened: false,
        }
    }

    /// The pointer really moved the mark: the step opens here, once.
    pub fn moved(&mut self, history: &mut History) {
        if !self.opened {
            history.open(&self.before);
            self.opened = true;
        }
        self.moved = true;
    }

    /// The pointer came up. Returns whether the mark was dragged at all.
    pub fn release(self) -> bool {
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

    fn target(document: &Document, layer: usize, index: usize) -> Target {
        Target {
            layer,
            mark: document.layers[layer].marks[index].id,
        }
    }

    #[test]
    fn a_label_belongs_to_its_mark_and_survives_a_neighbour() {
        let mut document = document();
        let middle = target(&document, 0, 1);
        assert_eq!(document.label_of(middle), Some("turnaround"));
        assert!(document.delete(target(&document, 0, 0)));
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
        let tolerance = HIT_PX as f64 / 100.0;
        assert_eq!(
            target_at(&document, 20.03, tolerance),
            Some(target(&document, 0, 1))
        );
        assert_eq!(target_at(&document, 20.5, tolerance), None);
    }

    #[test]
    fn the_tolerance_is_pixels_so_it_narrows_as_the_zoom_grows() {
        let document = document();
        let coarse = HIT_PX as f64 / 50.0;
        let fine = HIT_PX as f64 / 500.0;
        assert!(target_at(&document, 20.10, coarse).is_some());
        assert!(target_at(&document, 20.10, fine).is_none());
    }

    #[test]
    fn hidden_layers_are_not_hit_tested() {
        let mut document = document();
        document.layers[1].visible = false;
        let tolerance = HIT_PX as f64 / 100.0;
        assert_eq!(target_at(&document, 15.0, tolerance), None);
    }

    #[test]
    fn m_places_a_mark_when_nothing_is_under_the_playhead() {
        let mut document = document();
        let tolerance = HIT_PX as f64 / 100.0;
        let outcome = toggle(&mut document, 25.0, tolerance, 1).expect("a layer to place into");
        assert!(matches!(outcome, Toggle::Placed(_)));
        assert_eq!(document.count(), 5);
        assert!(document.layers[1].times().any(|time| time == 25.0));
    }

    #[test]
    fn m_takes_away_the_mark_it_lands_on() {
        let mut document = document();
        let tolerance = HIT_PX as f64 / 100.0;
        let expected = target(&document, 0, 1);
        let outcome = toggle(&mut document, 20.02, tolerance, 0).expect("a layer");
        assert_eq!(outcome, Toggle::Deleted(expected));
        assert_eq!(document.count(), 3);
        // And a second press, now on an empty spot, places instead of deleting again.
        let outcome = toggle(&mut document, 20.02, tolerance, 0).expect("a layer");
        assert!(matches!(outcome, Toggle::Placed(_)));
        assert_eq!(document.count(), 4);
    }

    #[test]
    fn the_toggle_let_go_of_a_mark_further_than_the_tolerance() {
        let mut document = document();
        // 8 px at 100 px/s is 0.08 s, so 20.2 s is a different place.
        let tolerance = HIT_PX as f64 / 100.0;
        let outcome = toggle(&mut document, 20.2, tolerance, 0).expect("a layer");
        assert!(matches!(outcome, Toggle::Placed(_)));
        assert_eq!(document.count(), 5);
    }

    #[test]
    fn a_mark_on_a_part_break_belongs_to_the_line_that_ends_there() {
        // Two rows: [10, 20] and [20, 30]. The mark at 20 is drawn on the first one, at its right
        // edge, and not at the left edge of the row that starts on it.
        assert!(on_line(10.0, 20.0, false, 20.0));
        assert!(!on_line(20.0, 30.0, true, 20.0));
        assert!(on_line(10.0, 20.0, false, 19.9));
        assert!(on_line(20.0, 30.0, false, 25.0));
        assert!(on_line(20.0, 30.0, true, 30.0), "the last line keeps its end");
        // The break is only shared when the previous row is painted: the first visible row of the
        // stack takes the mark back, so it cannot vanish with the row above it.
        assert!(on_line(20.0, 30.0, false, 20.0));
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
    fn the_snap_offers_the_playhead_and_the_part_edges() {
        assert_eq!(
            snap_candidates(5.0, &[12.0, 34.0]),
            vec![5.0, 12.0, 34.0]
        );
    }

    #[test]
    fn a_drag_opens_one_undo_step_at_its_first_move() {
        let mut document = document();
        let mut history = History::default();
        let first = target(&document, 0, 0);
        let mut drag = Drag::press(first, &document, &mut history);
        assert_eq!(history.depth(), 0, "no step before the mark moves");
        document.move_to(first, 12.0);
        drag.moved(&mut history);
        assert_eq!(history.depth(), 1);
        // Every later move of the same drag lands in the step already open.
        document.move_to(first, 13.0);
        drag.moved(&mut history);
        assert_eq!(history.depth(), 1);
        assert!(drag.release());
    }

    #[test]
    fn selecting_a_mark_without_moving_it_fills_no_history() {
        let document = document();
        let mut history = History::default();
        let drag = Drag::press(target(&document, 0, 0), &document, &mut history);
        assert!(!drag.release());
        assert_eq!(history.depth(), 0);
    }

    #[test]
    fn undo_restores_the_marks_and_redo_puts_them_back() {
        let mut document = document();
        let mut history = History::default();
        history.open(&document.layers);
        let first = target(&document, 0, 0);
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
        document.delete(target(&document, 0, 0));
        document.layers = history.undo(&document.layers).expect("a step to undo");
        assert_eq!(history.redo_depth(), 1);

        history.open(&document.layers);
        assert_eq!(history.redo_depth(), 0);
    }
}
