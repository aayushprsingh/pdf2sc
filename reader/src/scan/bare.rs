//! Dimension lines that end without any arrow: a number stands over the middle of the line or in it, and at both ends the line meets
//! another one that goes a little past it. The edge of a part looks nearly the same, so each such size asks.
//! Provenance: original code; the form is common practice on drawings.

use super::fit::{cross, dot, minus};
use super::marks::{is_along, is_long, on, way_of};
use super::pens::Drawn;
use super::text::Said;
use super::tidy::{crossing, off};
use crate::shapes::{Point, distance};

/// Heights of a capital: how far the line may end from the other one, and how far that one goes past it.
const SLIP: f64 = 0.3;
const PAST: [f64; 2] = [0.15, 2.5];
/// How much more it can go past it at one end than at the other.
const UNLIKE: f64 = 0.5;

/// Where the line meets the one that it goes to, and how far that one goes past it: below zero to the left.
fn met(lines: &[Drawn], line: [Point; 2], end: Point, cap: f64) -> Option<(Point, f64)> {
    let way = way_of(line);
    let side = [-way[1], way[0]];
    let mut all = lines.iter().filter(|l| is_long(l, cap)).filter_map(|l| {
        let at = crossing(line, l.ends)?;
        let is = cross(way, way_of(l.ends)).abs() > 0.99
            && distance(at, end) < SLIP * cap
            && off(l.ends, at) < SLIP * cap;
        let far = l.ends.map(|p| dot(minus(p, at), side));
        let least = if far[0].abs() < far[1].abs() {
            far[0]
        } else {
            far[1]
        };
        (is && far[0] * far[1] < 0.0).then_some((at, least))
    });
    let is_past = |p: &(Point, f64)| (PAST[0] * cap..PAST[1] * cap).contains(&p.1.abs());
    all.find(is_past)
}

/// The lines from end to end: one, or two with the number between them.
fn wholes<'a>(
    lines: &'a [Drawn],
    said: &'a [Said],
    cap: f64,
) -> impl Iterator<Item = [Point; 2]> + 'a {
    let long = move |l: &&Drawn| l.dash == "none" && distance(l.ends[0], l.ends[1]) > 0.8 * cap;
    let one = lines.iter().filter(long).map(|l| l.ends);
    let two = said.iter().filter_map(move |s| {
        let way = s.way.map(|n| n as f64);
        let up = [way[1], -way[0]];
        let middle = on(on(s.at, way, s.long / 2.0), up, s.cap / 2.0);
        let find = |sign: f64| {
            let mut all = lines.iter().filter(long).filter_map(|l| {
                let mut ends = l.ends.map(|p| (sign * dot(minus(p, middle), way), p));
                ends.sort_by(|a, b| a.0.total_cmp(&b.0));
                let is_on = |p: Point| dot(minus(p, middle), up).abs() < 0.4 * cap;
                let gap = ends[0].0 - s.long / 2.0;
                (is_on(ends[0].1) && is_on(ends[1].1) && gap > 0.0 && gap < 1.5 * cap)
                    .then_some(ends[1].1)
            });
            all.next()
        };
        Some([find(-1.0)?, find(1.0)?])
    });
    one.chain(two)
}

/// The two ends of each. `tips`: where arrows, slashes and dots are.
pub fn bare(lines: &[Drawn], tips: &[Point], said: &[Said], cap: f64) -> Vec<[Point; 2]> {
    let mut out = Vec::new();
    for line in wholes(lines, said, cap) {
        let half = distance(line[0], line[1]) / 2.0;
        let is_over = |s: &&Said| {
            let way = s.way.map(|n| n as f64);
            let middle = on(s.at, way, s.long / 2.0);
            let off = dot(minus(middle, on(line[0], way_of(line), half)), way_of(line));
            is_along(s, line, cap) && off.abs() < 0.3 * half + 0.2 * cap
        };
        if !said.iter().any(|s| is_over(&s)) {
            continue;
        }
        let ends = line.map(|end| met(lines, line, end, cap));
        let [Some((p, one)), Some((q, two))] = ends else {
            continue;
        };
        let has_arrow = |p: Point| tips.iter().any(|t| distance(*t, p) < 0.6 * cap);
        if (one - two).abs() < UNLIKE * cap && !has_arrow(p) && !has_arrow(q) {
            out.push([p, q]);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scan::signs::LEVEL;

    fn line(a: Point, b: Point) -> Drawn {
        Drawn {
            ends: [a, b],
            width: 2.0,
            dash: "none",
        }
    }

    /// 62 over the middle of a line from 100 to 300, with the lines at its ends from `top` down to 200.
    fn seen(top: f64, tip: Point) -> usize {
        let lines = [
            line([100.0, 100.0], [300.0, 100.0]),
            line([100.0, top], [100.0, 200.0]),
            line([300.0, top], [300.0, 200.0]),
        ];
        let said = Said {
            text: "62".into(),
            unsure: Vec::new(),
            way: LEVEL,
            at: [185.0, 92.0],
            long: 30.0,
            cap: 24.0,
            ids: Vec::new(),
        };
        let all = bare(&lines, &[tip], std::slice::from_ref(&said), 24.0);
        assert!(bare(&lines, &[], &[], 24.0).is_empty(), "without a number");
        all.len()
    }

    #[test]
    fn the_lines_at_its_ends_go_past_a_dimension_line_and_not_past_an_edge() {
        let far = [500.0, 500.0];
        assert_eq!(seen(84.0, far), 1);
        assert_eq!(seen(100.0, far), 0, "the corner of a part");
        assert_eq!(seen(84.0, [100.0, 100.0]), 0, "an arrow is there");
    }
}
