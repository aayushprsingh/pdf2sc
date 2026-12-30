//! A round that a file holds in pieces (#90): short strokes and arcs that go on from end to end and lie on one circle are
//! one arc, and a whole circle when they come back to where they began. A polygon is none: its sides are seen to be
//! straight. In points of the page.
//! Provenance: original code; the circle through many points is Kasa's least squares, a sum that is solved directly.

use super::page::{Arc, Group, Line, P, dist};
use std::collections::BTreeMap;
use std::f64::consts::{PI, TAU};

/// One piece ends where the next one begins.
const MEET: f64 = 0.05;
/// How far a place may be from the circle: places that are rounded to a grid of up to 0.12, and the curve between them.
const OFF: f64 = 0.11;
/// The same as a share of the radius, for very small rounds.
const SHARE: f64 = 0.05;
/// But a grid of 0.1 puts a place up to 0.07 beside its round, however small that is (#201).
const GRID: f64 = 0.08;
/// How far the middle of a stroke may be from the round that it stands for. More can be seen on paper: that is a side.
const FLAT: f64 = 0.06;
/// A longer stroke is a side in any case.
const LONG: f64 = 8.0;
/// Fewer pieces say nothing, and so does a smaller turn (in radians). An arc among strokes stands for strokes itself.
const LEAST: usize = 5;
const ARC: usize = 2;
const TURN: f64 = 0.3;

struct Piece {
    ends: [P; 2],
    arc: Option<Arc>,
}

impl Piece {
    fn long(&self) -> f64 {
        dist(self.ends[0], self.ends[1])
    }

    /// Places on it from one end to the other, without the first.
    fn way(&self, back: bool) -> Vec<P> {
        let Some(arc) = self.arc else {
            return vec![self.ends[usize::from(!back)]];
        };
        let n = (arc.sweep / 0.2).ceil().max(1.0) as u32;
        let share = |i: u32| f64::from(if back { n - i } else { i }) / f64::from(n);
        (1..=n).map(|i| arc.at(arc.sweep * share(i))).collect()
    }
}

/// Places that are one get one number.
#[derive(Default)]
struct Nodes {
    cells: BTreeMap<(i64, i64), Vec<usize>>,
    at: Vec<P>,
}

impl Nodes {
    fn number(&mut self, p: P) -> usize {
        let cell = p.map(|v| (v / MEET).floor() as i64);
        for x in cell[0] - 1..=cell[0] + 1 {
            for y in cell[1] - 1..=cell[1] + 1 {
                let here = self.cells.get(&(x, y)).into_iter().flatten();
                if let Some(i) = here.copied().find(|i| dist(self.at[*i], p) < MEET) {
                    return i;
                }
            }
        }
        self.at.push(p);
        let i = self.at.len() - 1;
        self.cells.entry((cell[0], cell[1])).or_default().push(i);
        i
    }
}

/// The circle that fits these places best: its middle and radius.
pub(super) fn fit(points: &[P]) -> Option<(P, f64)> {
    let n = points.len() as f64;
    let mean = |k: usize| points.iter().map(|p| p[k]).sum::<f64>() / n;
    let m = [mean(0), mean(1)];
    let (mut uu, mut vv, mut uv, mut uz, mut vz) = (0.0, 0.0, 0.0, 0.0, 0.0);
    for p in points {
        let (u, v) = (p[0] - m[0], p[1] - m[1]);
        let z = u * u + v * v;
        (uu, vv, uv) = (uu + u * u, vv + v * v, uv + u * v);
        (uz, vz) = (uz + u * z, vz + v * z);
    }
    let d = 2.0 * (uu * vv - uv * uv);
    if d <= 1e-9 {
        return None;
    }
    let (a, b) = ((uz * vv - vz * uv) / d, (vz * uu - uz * uv) / d);
    let radius = (a * a + b * b + (uu + vv) / n).sqrt();
    Some(([m[0] + a, m[1] + b], radius))
}

/// The one arc that these places in their order and these strokes stand for.
fn round(points: &[P], strokes: &[f64]) -> Option<Arc> {
    let (centre, radius) = fit(points)?;
    let off = OFF.min(GRID.max(SHARE * radius));
    let near = |p: &P| (dist(*p, centre) - radius).abs() <= off;
    let flat = |long: &f64| long * long / (8.0 * radius) <= FLAT;
    if !points.iter().all(near) || !strokes.iter().all(flat) {
        return None;
    }
    let angle = |p: &P| (p[1] - centre[1]).atan2(p[0] - centre[0]);
    // It has to go on in one direction; the grid may turn a step back a little.
    let (mut turn, mut least, mut most) = (0.0_f64, 0.0_f64, 0.0_f64);
    let mut back = [0.0_f64; 2];
    for pair in points.windows(2) {
        turn += (angle(&pair[1]) - angle(&pair[0]) + PI).rem_euclid(TAU) - PI;
        (least, most) = (least.min(turn), most.max(turn));
        back = [back[0].max(most - turn), back[1].max(turn - least)];
    }
    if turn.abs() < TURN || back[usize::from(turn < 0.0)] > 2.0 * OFF / radius {
        return None;
    }
    let (first, last) = (points.first()?, points.last()?);
    let whole = dist(*first, *last) < MEET && turn.abs() > TAU - TURN;
    Some(Arc {
        centre,
        radius,
        from: angle(if turn > 0.0 { first } else { last }),
        sweep: if whole { TAU } else { turn.abs().min(TAU) },
        id: 0,
        other: None,
    })
}

/// The pieces that go on from this one to both sides, each with whether it runs backwards.
fn chain(
    start: usize,
    nodes: &[[usize; 2]],
    at: &[Vec<usize>],
    used: &mut [bool],
) -> Vec<(usize, bool)> {
    let mut out = vec![(start, false)];
    used[start] = true;
    for side in [1, 0] {
        let (mut piece, mut node) = (start, nodes[start][side]);
        while let &[a, b] = at[node].as_slice() {
            let next = if a == piece { b } else { a };
            if used.get(next).is_none_or(|u| *u) {
                break;
            }
            used[next] = true;
            let back = nodes[next][side] == node;
            if side == 1 {
                out.push((next, back));
            } else {
                out.insert(0, (next, back));
            }
            node = nodes[next][usize::from(nodes[next][0] == node)];
            piece = next;
        }
    }
    out
}

/// Puts the rounds together that come in pieces. All other lines and arcs stay as they are.
pub fn whole_rounds(group: &mut Group) {
    let short = |(a, b): &Line| dist(*a, *b) <= LONG;
    let (mine, sides): (Vec<Line>, Vec<Line>) = group.lines.iter().partition(|l| short(l));
    let (open, mut arcs): (Vec<Arc>, Vec<Arc>) = group.arcs.iter().partition(|c| !c.whole());
    if mine.len() + ARC * open.len() < LEAST {
        return;
    }
    let strokes = mine.iter().map(|&(a, b)| Piece {
        ends: [a, b],
        arc: None,
    });
    let rounds = open.iter().map(|c| Piece {
        ends: c.ends(),
        arc: Some(*c),
    });
    let pieces: Vec<Piece> = strokes.chain(rounds).collect();
    let mut numbers = Nodes::default();
    let nodes: Vec<[usize; 2]> = pieces
        .iter()
        .map(|p| p.ends.map(|e| numbers.number(e)))
        .collect();
    let blocks = sides.iter().flat_map(|l| [l.0, l.1]);
    let blocks: Vec<usize> = blocks.map(|p| numbers.number(p)).collect();
    let mut at: Vec<Vec<usize>> = vec![Vec::new(); numbers.at.len()];
    for (i, ends) in nodes.iter().enumerate() {
        ends.iter().for_each(|n| at[*n].push(i));
    }
    // Where a side ends as well, a round ends.
    blocks.iter().for_each(|n| at[*n].push(usize::MAX));
    let weight = |(k, _): &(usize, bool)| if pieces[*k].arc.is_some() { ARC } else { 1 };
    let mut used = vec![false; pieces.len()];
    let mut gone = vec![false; pieces.len()];
    for i in 0..pieces.len() {
        if used[i] {
            continue;
        }
        let all = chain(i, &nodes, &at, &mut used);
        let mut long: Vec<f64> = all
            .iter()
            .map(|(k, _)| &pieces[*k])
            .filter(|p| p.arc.is_none())
            .map(Piece::long)
            .collect();
        long.sort_by(f64::total_cmp);
        // Much longer than the others: a side between two rounds.
        let most = long.get(long.len() / 2).map_or(0.0, |m| 1.5 * m + 0.2);
        let side = |k: usize| pieces[k].arc.is_none() && pieces[k].long() > most;
        for run in all
            .split(|(k, _)| side(*k))
            .filter(|run| run.iter().map(weight).sum::<usize>() >= LEAST)
        {
            let (first, back) = run[0];
            let mut points = vec![pieces[first].ends[usize::from(back)]];
            points.extend(run.iter().flat_map(|(k, back)| pieces[*k].way(*back)));
            let strokes = run.iter().map(|(k, _)| &pieces[*k]);
            let strokes: Vec<f64> = strokes
                .filter(|p| p.arc.is_none())
                .map(Piece::long)
                .collect();
            if let Some(arc) = round(&points, &strokes) {
                arcs.push(arc);
                run.iter().for_each(|(k, _)| gone[*k] = true);
            }
        }
    }
    if !gone.contains(&true) {
        return;
    }
    group.lines = sides;
    for (piece, _) in pieces.iter().zip(&gone).filter(|(_, gone)| !**gone) {
        match piece.arc {
            Some(arc) => arcs.push(arc),
            None => group.lines.push((piece.ends[0], piece.ends[1])),
        }
    }
    for (id, arc) in arcs.iter_mut().enumerate() {
        arc.id = id;
    }
    group.arcs = arcs;
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Strokes on a circle between two angles in degrees, their places rounded to a grid.
    fn strokes(r: f64, from: f64, to: f64, n: u32, grid: f64) -> Vec<Line> {
        let on = |i: u32| {
            let t = (from + (to - from) * f64::from(i) / f64::from(n)).to_radians();
            let p = [300.0 + r * t.cos(), 200.0 + r * t.sin()];
            p.map(|v| {
                if grid > 0.0 {
                    (v / grid).round() * grid
                } else {
                    v
                }
            })
        };
        let all = (0..n).map(|i| (on(i), on(i + 1)));
        all.filter(|(a, b)| dist(*a, *b) > 0.01).collect()
    }

    fn put(lines: Vec<Line>, arcs: Vec<Arc>) -> Group {
        let mut group = Group {
            lines,
            arcs,
            ..Group::default()
        };
        whole_rounds(&mut group);
        group
    }

    #[test]
    fn strokes_and_arcs_that_come_back_are_a_circle() {
        for grid in [0.0, 0.1, 0.12] {
            let arc = Arc {
                centre: [300.0, 200.0],
                radius: 3.2,
                from: 0.0,
                sweep: PI,
                id: 0,
                other: None,
            };
            let mut lines = strokes(3.2, 180.0, 360.0, 12, 0.0);
            let got = put(lines.clone(), vec![arc]);
            assert!(got.lines.is_empty() && got.arcs.len() == 1 && got.arcs[0].whole());
            lines = strokes(3.2, 0.0, 360.0, 24, grid);
            lines.reverse();
            let got = put(lines, Vec::new());
            assert!(got.lines.is_empty() && got.arcs[0].whole(), "{grid}");
            assert!((got.arcs[0].radius - 3.2).abs() < 0.05);
            assert!(dist(got.arcs[0].centre, [300.0, 200.0]) < 0.05);
        }
    }

    /// A file can have a part of a small round as an arc and the rest as three strokes, whose places are on a grid of 0.1.
    #[test]
    fn few_strokes_and_an_arc_are_a_small_circle() {
        for r in [0.9, 1.3] {
            let arc = Arc {
                centre: [300.0, 200.0],
                radius: r,
                from: 0.0,
                sweep: 1.5 * PI,
                id: 0,
                other: None,
            };
            let got = put(strokes(r, 270.0, 360.0, 3, 0.1), vec![arc]);
            assert!(got.lines.is_empty() && got.arcs.len() == 1, "{r}");
            assert!(got.arcs[0].whole() && (got.arcs[0].radius - r).abs() < 0.08);
        }
    }

    #[test]
    fn a_round_between_two_sides_ends_at_them() {
        // Clockwise and the other way round, with steps as small as the grid.
        for (from, to) in [(180.0, 315.0), (315.0, 180.0)] {
            let mut lines = strokes(4.6, from, to, 90, 0.12);
            let (a, b) = (lines[0].0, lines[lines.len() - 1].1);
            lines.push((a, [a[0], a[1] + 40.0]));
            lines.push((b, [b[0] + 30.0, b[1] + 30.0]));
            let got = put(lines, Vec::new());
            assert_eq!((got.lines.len(), got.arcs.len()), (2, 1));
            let arc = got.arcs[0];
            assert!((arc.sweep.to_degrees() - 135.0).abs() < 3.0, "{arc:?}");
            assert!(dist(arc.at(0.0), if from < to { a } else { b }) < 0.2);
            assert!((arc.radius - 4.6).abs() < 0.1, "{arc:?}");
        }
    }

    #[test]
    fn what_has_corners_stays_as_it_is() {
        let polygon = |r: f64, n: u32| put(strokes(r, 0.0, 360.0, n, 0.0), Vec::new());
        for (r, n) in [(6.0, 6), (9.0, 8), (12.0, 12), (3.0, 10)] {
            let got = polygon(r, n);
            assert_eq!(
                (got.lines.len(), got.arcs.len()),
                (n as usize, 0),
                "{r} {n}"
            );
        }
        // A straight side in many steps, and a slot that is a little longer than wide.
        let side = (0..20).map(|i| ([0.7 * f64::from(i), 0.0], [0.7 * f64::from(i + 1), 0.0]));
        assert_eq!(put(side.collect(), Vec::new()).lines.len(), 20);
        let half = |x: f64, from: f64| Arc {
            centre: [x, 0.0],
            radius: 3.0,
            from,
            sweep: PI,
            id: 0,
            other: None,
        };
        let (a, b) = (half(0.0, PI / 2.0), half(0.6, -PI / 2.0));
        let lines = vec![
            ([0.0, 3.0], [0.3, 3.0]),
            ([0.3, 3.0], [0.6, 3.0]),
            ([0.0, -3.0], [0.3, -3.0]),
            ([0.3, -3.0], [0.6, -3.0]),
        ];
        assert_eq!(put(lines, vec![a, b]).arcs.len(), 2);
    }

    #[test]
    fn a_very_small_round_on_a_grid_is_one_arc() {
        for r in (0..24).map(|i| 0.6 + 0.05 * f64::from(i)) {
            for n in [5, 6, 7] {
                let mut lines = strokes(r, 180.0, 270.0, n, 0.1);
                let (a, b) = (lines[0].0, lines[lines.len() - 1].1);
                lines.push((a, [a[0], a[1] + 40.0]));
                lines.push((b, [b[0] + 40.0, b[1]]));
                let got = put(lines, Vec::new());
                assert_eq!((got.lines.len(), got.arcs.len()), (2, 1), "{r} {n}");
            }
        }
    }

    #[test]
    fn a_circle_with_a_gap_is_not_whole() {
        let got = put(strokes(3.2, 0.0, 330.0, 30, 0.0), Vec::new());
        assert!(got.arcs.len() == 1 && !got.arcs[0].whole());
    }
}
