//! Line breaking and time-to-x mapping. Pure functions, unit tested: the choice of line break
//! and the zoom model are the decisions this prototype exists to settle, so they must be
//! readable and checkable without opening a window.

use crate::model::Structure;

/// How a line break is chosen. Selectable in the app, not a variant of the prototype.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Breaker {
    /// A fixed span of time per line, anchored at the start of the visible region.
    TimeGrid,
    /// A new line whenever the part changes, an occurrence longer than the span wrapping.
    Parts,
}

impl Breaker {
    pub fn all() -> [Breaker; 2] {
        [Breaker::TimeGrid, Breaker::Parts]
    }

    pub fn label(self) -> &'static str {
        match self {
            Breaker::TimeGrid => "Continuous",
            Breaker::Parts => "Break at part changes",
        }
    }

    pub fn hint(self) -> &'static str {
        match self {
            Breaker::TimeGrid => {
                "The reading runs on: a fixed span per line, anchored at the region start, \
                 whatever the music does. The Audipo model."
            }
            Breaker::Parts => {
                "A part change opens a new line; a part longer than the zoom allows wraps."
            }
        }
    }
}

/// One rendered line: the slice of media time it covers.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Line {
    pub start: f64,
    pub end: f64,
    /// Index into [`Structure::occurrences`] the line starts in, if any.
    pub occurrence: Option<usize>,
}

impl Line {
    pub fn span(&self) -> f64 {
        self.end - self.start
    }
}

/// Shortest line the breaker will produce, in seconds: an occurrence shorter than that opens the
/// next line instead of getting a sliver of its own.
const MIN_LINE_SECS: f64 = 1.5;

/// Fine end of the zoom: one line holds a tenth of a second, which is roughly a video frame and
/// enough to see a transient. The coarse end is the whole region in one line.
pub const MIN_SPAN_SECS: f64 = 0.1;

/// A line stack beyond this is not worth building; the cap only bites at the finest zoom on a
/// long file.
const MAX_LINES: usize = 24_000;

/// Break `region` into lines. `max_span` is the most time a line can hold, `width / zoom`; lines
/// shorter than that keep their own width, so a short part does not stretch to fill the screen.
pub fn build_lines(
    region: (f64, f64),
    breaker: Breaker,
    max_span: f64,
    structure: &Structure,
) -> Vec<Line> {
    let (start, end) = region;
    if end <= start || max_span <= 0.0 {
        return Vec::new();
    }
    let max_span = max_span.max(MIN_SPAN_SECS);
    match breaker {
        Breaker::TimeGrid => fixed_grid(region, max_span, structure),
        Breaker::Parts => part_lines(region, max_span, structure),
    }
}

/// Lines anchored at the region start, `span` seconds each, the last one clipped at the end.
fn fixed_grid(region: (f64, f64), span: f64, structure: &Structure) -> Vec<Line> {
    let (start, end) = region;
    let count = (((end - start) / span).ceil() as usize).min(MAX_LINES);
    (0..count)
        .map(|i| {
            let line_start = start + i as f64 * span;
            Line {
                start: line_start,
                end: (line_start + span).min(end),
                occurrence: structure.occurrence_at(line_start),
            }
        })
        .collect()
}

/// A line per part change, clipped to the region. An occurrence longer than `max_span` wraps; a
/// sliver does not get a line of its own, it opens the next one.
fn part_lines(region: (f64, f64), max_span: f64, structure: &Structure) -> Vec<Line> {
    let (region_start, region_end) = region;
    let mut lines: Vec<Line> = Vec::new();
    if structure.occurrences.is_empty() {
        return fixed_grid(region, max_span, structure);
    }
    let first = structure
        .occurrences
        .partition_point(|occurrence| occurrence.start <= region_start)
        .saturating_sub(1);
    let mut carried_start: Option<f64> = None;
    for index in first..structure.occurrences.len() {
        let occurrence = &structure.occurrences[index];
        if occurrence.start >= region_end {
            break;
        }
        let start = occurrence.start.max(region_start);
        let end = structure.end_of(index).min(region_end);
        if end <= start {
            continue;
        }
        let start = carried_start.take().unwrap_or(start);
        if end - start < MIN_LINE_SECS && structure.end_of(index) < region_end {
            carried_start = Some(start);
            continue;
        }
        let mut cursor = start;
        while cursor < end - 1e-9 && lines.len() < MAX_LINES {
            let mut line_end = (cursor + max_span).min(end);
            // Do not leave a sliver tail inside the same occurrence: take the rest instead.
            if end - line_end < MIN_LINE_SECS {
                line_end = end;
            }
            lines.push(Line {
                start: cursor,
                end: line_end,
                occurrence: Some(index),
            });
            cursor = line_end;
        }
    }
    lines
}

/// Time inside a line → x offset in pixels, from the line's own start. The scale is the same
/// everywhere: a line only as long as its span, short parts leave the rest of the row empty.
pub fn time_to_x(t: f64, line: &Line, px_per_sec: f32) -> f32 {
    ((t - line.start) as f32 * px_per_sec).max(0.0)
}

/// x offset in pixels → time inside the line.
pub fn x_to_time(x: f32, line: &Line, px_per_sec: f32) -> f64 {
    (line.start + f64::from(x) / f64::from(px_per_sec.max(1e-6))).clamp(line.start, line.end)
}

/// Width in pixels a line occupies at this zoom.
pub fn line_width(line: &Line, px_per_sec: f32) -> f32 {
    (line.span() as f32 * px_per_sec).max(1.0)
}

/// Index of the line holding `t`, by binary search.
pub fn line_index_at(lines: &[Line], t: f64) -> Option<usize> {
    if lines.is_empty() {
        return None;
    }
    match lines.binary_search_by(|line| {
        if line.end <= t {
            std::cmp::Ordering::Less
        } else if line.start > t {
            std::cmp::Ordering::Greater
        } else {
            std::cmp::Ordering::Equal
        }
    }) {
        Ok(index) => Some(index),
        Err(index) => Some(index.min(lines.len() - 1)),
    }
}

/// Format a media time as `h:mm:ss.s`, or `m:ss.s` under an hour.
pub fn timecode(t: f64) -> String {
    let t = t.max(0.0);
    let total = t.floor() as u64;
    let tenths = (((t - total as f64) * 10.0).round() as u64) % 10;
    let (h, m, s) = (total / 3600, (total % 3600) / 60, total % 60);
    if h > 0 {
        format!("{h}:{m:02}:{s:02}.{tenths}")
    } else {
        format!("{m}:{s:02}.{tenths}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{demo_parts, demo_structure};

    fn structure() -> Structure {
        demo_structure(600.0, 7)
    }

    #[test]
    fn time_grid_covers_the_whole_region_without_gaps() {
        let lines = build_lines((0.0, 605.0), Breaker::TimeGrid, 20.0, &structure());
        assert_eq!(lines.len(), 31);
        assert_eq!(lines[0].start, 0.0);
        for pair in lines.windows(2) {
            assert!((pair[1].start - pair[0].end).abs() < 1e-9);
        }
        assert!((lines.last().unwrap().end - 605.0).abs() < 1e-9);
    }

    #[test]
    fn a_region_starts_where_it_is_told_to() {
        let lines = build_lines((100.0, 160.0), Breaker::TimeGrid, 20.0, &structure());
        assert!((lines[0].start - 100.0).abs() < 1e-9);
        assert!((lines[0].end - 120.0).abs() < 1e-9);
        assert!((lines.last().unwrap().end - 160.0).abs() < 1e-9);
    }

    #[test]
    fn time_grid_ignores_the_structure() {
        let empty = Structure::new(demo_parts(), Vec::new(), 100.0);
        let lines = build_lines((0.0, 100.0), Breaker::TimeGrid, 25.0, &empty);
        assert_eq!(lines.len(), 4);
        assert!(lines.iter().all(|line| line.occurrence.is_none()));
    }

    #[test]
    fn part_lines_start_on_every_occurrence_and_tile_the_region() {
        let structure = structure();
        let duration = structure.duration();
        let lines = build_lines((0.0, duration), Breaker::Parts, 30.0, &structure);
        for occurrence in &structure.occurrences {
            assert!(
                lines
                    .iter()
                    .any(|line| (line.start - occurrence.start).abs() < 1e-6),
                "no line starts at occurrence {}",
                occurrence.start
            );
        }
        assert_eq!(lines[0].start, 0.0);
        for pair in lines.windows(2) {
            assert!((pair[1].start - pair[0].end).abs() < 1e-6);
        }
        assert!((lines.last().unwrap().end - duration).abs() < 1e-6);
    }

    #[test]
    fn a_sliver_occurrence_opens_the_next_line_instead_of_taking_one() {
        let mut structure = Structure::new(demo_parts(), Vec::new(), 91.0);
        structure.occurrences = vec![
            crate::model::Occurrence {
                part: 0,
                start: 0.0,
            },
            crate::model::Occurrence {
                part: 1,
                start: 1.0,
            },
            crate::model::Occurrence {
                part: 0,
                start: 61.0,
            },
        ];
        let lines = build_lines((0.0, 91.0), Breaker::Parts, 30.0, &structure);
        assert_eq!(lines[0].start, 0.0);
        assert_eq!(lines.len(), 3);
        assert_eq!(lines[0].occurrence, Some(1));
        assert!((lines[0].end - 30.0).abs() < 1e-9);
        assert!((lines[1].end - 61.0).abs() < 1e-9);
    }

    #[test]
    fn a_short_part_does_not_stretch_to_the_screen_width() {
        let mut structure = Structure::new(demo_parts(), Vec::new(), 40.0);
        structure.occurrences = vec![
            crate::model::Occurrence {
                part: 0,
                start: 0.0,
            },
            crate::model::Occurrence {
                part: 1,
                start: 5.0,
            },
        ];
        let lines = build_lines((0.0, 40.0), Breaker::Parts, 30.0, &structure);
        // The 5 s intro is a 5 s line: at 30 px/s it occupies 150 px of a 900 px canvas, and
        // the 35 s part wraps into a full 900 px line and a 150 px tail.
        assert_eq!(lines.len(), 3);
        assert!((line_width(&lines[0], 30.0) - 150.0).abs() < 1e-3);
        assert!(line_width(&lines[0], 30.0) < 900.0);
        assert!((line_width(&lines[1], 30.0) - 900.0).abs() < 1e-3);
    }

    #[test]
    fn lines_map_time_at_one_global_scale() {
        let line = Line {
            start: 10.0,
            end: 20.0,
            occurrence: None,
        };
        // 50 px per second: the line is 500 px wide, the middle at 250 px.
        assert_eq!(time_to_x(10.0, &line, 50.0), 0.0);
        assert_eq!(time_to_x(15.0, &line, 50.0), 250.0);
        assert_eq!(time_to_x(20.0, &line, 50.0), 500.0);
        assert!((x_to_time(250.0, &line, 50.0) - 15.0).abs() < 1e-9);
        // Past the line end, the mapping is snapped back into the line.
        assert!((x_to_time(900.0, &line, 50.0) - 20.0).abs() < 1e-9);
    }

    #[test]
    fn line_lookup_finds_the_line_under_a_time() {
        let lines = build_lines((0.0, 100.0), Breaker::TimeGrid, 20.0, &structure());
        assert_eq!(line_index_at(&lines, 0.0), Some(0));
        assert_eq!(line_index_at(&lines, 19.9), Some(0));
        assert_eq!(line_index_at(&lines, 20.0), Some(1));
        assert_eq!(line_index_at(&lines, 100.0), Some(4));
    }

    #[test]
    fn timecode_switches_to_hours_only_when_needed() {
        assert_eq!(timecode(0.0), "0:00.0");
        assert_eq!(timecode(65.4), "1:05.4");
        assert_eq!(timecode(3661.2), "1:01:01.2");
    }
}
