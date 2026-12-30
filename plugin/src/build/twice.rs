//! A line that a file draws twice at one place is one line (#201). Some programs paint each edge once for each of its two faces, and
//! then a round with a size would have an equal one without a size at the same place.
//! Provenance: original code.

use super::page::{Arc, Group, Line, P, TOUCH, dist};
use super::work;
use std::collections::BTreeSet;

/// Points: how finely places are told apart. Two paintings of one line have the same numbers in the file.
const GRID: f64 = 1e-3;
/// Points: a line this near to another one lies on it.
const SAME: f64 = 0.05;

fn cell(v: f64) -> i64 {
    (v / GRID).round() as i64
}

fn spot(p: P) -> [i64; 2] {
    p.map(cell)
}

/// Keeps the first of the lines and arcs that lie at one place, whichever way they were drawn.
pub fn once(group: &mut Group) {
    let mut seen = BTreeSet::new();
    group.lines.retain(|(a, b): &Line| {
        let (a, b) = (spot(*a), spot(*b));
        seen.insert((a.min(b), a.max(b)))
    });
    let mut seen = BTreeSet::new();
    group.arcs.retain(|a: &Arc| {
        // A whole circle has no ends: it is the same one wherever it begins.
        let ends = if a.whole() {
            Default::default()
        } else {
            a.ends().map(spot)
        };
        seen.insert((spot(a.centre), cell(a.radius), ends))
    });
    for (id, arc) in group.arcs.iter_mut().enumerate() {
        arc.id = id;
    }
}

/// Cuts lines that lie on each other for a stretch at each end of the others, and keeps each stretch once. The extension line of a size
/// can run on over an edge, and those of two sizes lie at one place: each touches the other all along, and so the two would close a
/// shape. All other lines stay as they are drawn. Each two lines are compared once at most.
pub fn apart(lines: &[Line]) -> Vec<Line> {
    let mut left: Vec<Line> = lines.to_vec();
    let mut out = Vec::new();
    while let Some(one) = left.pop() {
        // All that lie on one straight line with this one, each over a stretch of another.
        let mut row = vec![one];
        // Which of those that are left lie on a line of the row so far.
        let mut on: Vec<bool> = left.iter().map(|l| overlaps(one, *l)).collect();
        while let Some(i) = on.iter().position(|on| *on) {
            on.swap_remove(i);
            let next = left.swap_remove(i);
            for (on, l) in on.iter_mut().zip(&left) {
                *on = *on || overlaps(next, *l);
            }
            row.push(next);
        }
        out.extend(cut(row));
    }
    out
}

/// The stretches between all ends of the lines of a row.
fn cut(row: Vec<Line>) -> Vec<Line> {
    if row.len() == 1 {
        return row;
    }
    let along = |p: P| way_along(row[0], p);
    let mut ends: Vec<P> = row.iter().flat_map(|l| [l.0, l.1]).collect();
    ends.sort_by(|a, b| along(*a).total_cmp(&along(*b)));
    ends.dedup_by(|b, a| dist(*a, *b) < SAME);
    ends.windows(2).map(|two| (two[0], two[1])).collect()
}

/// How far along a line a place is, in points from its first end.
fn way_along((a, b): Line, p: P) -> f64 {
    ((p[0] - a[0]) * (b[0] - a[0]) + (p[1] - a[1]) * (b[1] - a[1])) / dist(a, b).max(1e-9)
}

/// Whether two lines lie on each other for more than a touch.
fn overlaps(one: Line, other: Line) -> bool {
    work::compared(1);
    let (long, short) = if dist(one.0, one.1) < dist(other.0, other.1) {
        (other, one)
    } else {
        (one, other)
    };
    let whole = dist(long.0, long.1);
    let [s, t] = [short.0, short.1].map(|p| way_along(long, p));
    let on = |p: P, t: f64| {
        let foot = [0, 1].map(|k| long.0[k] + (long.1[k] - long.0[k]) * t / whole.max(1e-9));
        dist(p, foot) < SAME
    };
    on(short.0, s) && on(short.1, t) && s.max(t).min(whole) - s.min(t).max(0.0) > TOUCH
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_extension_line_over_an_edge_is_cut_at_the_edge() {
        let edge = ([10.0, 90.0], [10.0, 40.0]);
        let over = ([10.0, 70.0], [10.0, 0.0]);
        let across = ([10.0, 40.0], [80.0, 40.0]);
        let beside = ([10.5, 90.0], [10.5, 20.0]);
        let mut all = apart(&[edge, over, across, beside]);
        all.sort_by(|a, b| (a.0[0] + a.1[1]).total_cmp(&(b.0[0] + b.1[1])));
        assert_eq!(all.len(), 5);
        for l in [across, beside] {
            assert!(all.contains(&l), "{all:?}");
        }
        for ends in [[0.0, 40.0], [40.0, 70.0], [70.0, 90.0]] {
            let is = |l: &Line| l.0[1].min(l.1[1]) == ends[0] && l.0[1].max(l.1[1]) == ends[1];
            assert_eq!(all.iter().filter(|l| is(l)).count(), 1, "{ends:?}");
        }
    }

    /// The same rows in the same order as the plain way, which compares each line with the whole row again and again.
    #[test]
    fn rows_are_those_of_the_plain_way() {
        let plain = |lines: &[Line]| {
            let (mut left, mut rows) = (lines.to_vec(), Vec::new());
            while let Some(one) = left.pop() {
                let mut row = vec![one];
                let on = |row: &[Line], l: &Line| row.iter().any(|r| overlaps(*r, *l));
                while let Some(i) = left.iter().position(|l| on(&row, l)) {
                    row.push(left.swap_remove(i));
                }
                rows.push(row);
            }
            rows
        };
        let mut seed = 7_u32;
        let mut next = |most: u32| {
            seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12_345);
            f64::from((seed >> 16) % most)
        };
        for _ in 0..50 {
            let mut line = |_| {
                let (at, from, long) = (0.04 * next(40), next(60), 1.0 + next(9));
                ([from, at], [from + long, at + 0.02 * next(3)])
            };
            let lines: Vec<Line> = (0..60).map(&mut line).collect();
            let rows = plain(&lines);
            assert!(rows.iter().any(|r| r.len() > 2) && rows.len() > 1);
            let cut: Vec<Line> = rows.into_iter().flat_map(cut).collect();
            assert_eq!(apart(&lines), cut);
        }
    }

    #[test]
    fn lines_that_follow_each_other_stay() {
        let two = [([0.0, 5.0], [9.0, 5.0]), ([9.0, 5.0], [20.0, 5.0])];
        assert_eq!(apart(&two).len(), 2);
        assert!(two.iter().all(|l| apart(&two).contains(l)));
    }
}
