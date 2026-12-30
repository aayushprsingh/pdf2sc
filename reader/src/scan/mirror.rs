//! The two hidden walls of a round hole are alike. Where other lines cross one of them and its dashes are lost, the other one shows that
//! it goes on. Not across a floor: there two blind holes end.
//! Provenance: original code.

use super::fit::{cross, dot, minus};
use super::floors::is_floor;
use super::pens::Drawn;
use super::walls::{GAP, OFF, is_at_edge};
use crate::shapes::{Point, distance};

/// Of the whole length: so much of each wall has to be seen.
const SEEN: f64 = 0.5;

/// All dashed pieces on one straight line: where each begins and ends, along the way of the first one from its first end.
struct Row {
    from: Point,
    way: Point,
    width: f64,
    /// One of its pieces has even dashes. With others across it a wall can look like a center line, but not all of it.
    dashed: bool,
    pieces: Vec<[f64; 2]>,
}

impl Row {
    fn place(&self, u: f64) -> Point {
        [0, 1].map(|k| self.from[k] + self.way[k] * u)
    }

    /// Where a line lies along this row, when it lies `off` beside it.
    fn span(&self, l: &Drawn, off: f64, cap: f64) -> Option<[f64; 2]> {
        let ends = l.ends.map(|p| minus(p, self.from));
        let on = ends
            .iter()
            .all(|p| (cross(self.way, *p) - off).abs() < OFF * cap);
        let at = ends.map(|p| dot(self.way, p));
        on.then(|| [at[0].min(at[1]), at[0].max(at[1])])
    }
}

fn rows_of(lines: &[Drawn], cap: f64) -> Vec<Row> {
    let mut rows: Vec<Row> = Vec::new();
    for l in lines.iter().filter(|l| l.dash != "none") {
        let long = distance(l.ends[0], l.ends[1]);
        let own = rows
            .iter_mut()
            .find_map(|r| r.span(l, 0.0, cap).map(|s| (r, s)));
        match own {
            Some((r, s)) => {
                r.pieces.push(s);
                r.dashed |= l.dash == "dash";
            }
            None => rows.push(Row {
                from: l.ends[0],
                way: minus(l.ends[1], l.ends[0]).map(|v| v / long.max(1e-9)),
                width: l.width,
                dashed: l.dash == "dash",
                pieces: vec![[0.0, long]],
            }),
        }
    }
    rows
}

/// How much of the way from the first piece to the last one is covered, and the holes in it.
fn covered(mut all: Vec<[f64; 2]>) -> ([f64; 2], f64, Vec<[f64; 2]>) {
    all.sort_by(|a, b| a[0].total_cmp(&b[0]));
    let first = all.first().map_or(0.0, |p| p[0]);
    let (mut end, mut sum, mut holes) = (first, 0.0, Vec::new());
    for [a, b] in all {
        if a > end {
            holes.push([end, a]);
        }
        sum += (b - a.max(end)).max(0.0);
        end = end.max(b);
    }
    ([first, end], sum, holes)
}

/// Makes both walls whole where the pieces of both together leave no hole, and something thin lies in the middle between them.
pub fn whole(lines: &mut Vec<Drawn>, cap: f64) {
    let rows = rows_of(lines, cap);
    for (k, a) in rows.iter().enumerate() {
        for b in &rows[k + 1..] {
            if !a.dashed && !b.dashed {
                continue;
            }
            let off = cross(a.way, minus(b.from, a.from));
            let is_along = cross(a.way, b.way).abs() < 0.01;
            if !is_along || off.abs() < 3.0 * OFF * cap || a.width != b.width {
                continue;
            }
            let on_a = |p: &[f64; 2]| {
                let ends = p.map(|u| dot(a.way, minus(b.place(u), a.from)));
                [ends[0].min(ends[1]), ends[0].max(ends[1])]
            };
            let other: Vec<[f64; 2]> = b.pieces.iter().map(on_a).collect();
            let (ends, _, holes) = covered([a.pieces.clone(), other.clone()].concat());
            let long = ends[1] - ends[0];
            let short = |p: &[f64; 2]| p[1] - p[0] < long - OFF * cap;
            let lacks = a.pieces.iter().chain(&other).any(short);
            let seen = |p: Vec<[f64; 2]>| covered(p).1 > SEEN * long;
            let wide = holes.iter().any(|h| h[1] - h[0] > GAP * cap);
            if wide || !seen(a.pieces.clone()) || !seen(other) {
                continue;
            }
            if a.pieces.len() + b.pieces.len() == 2 && !lacks {
                continue;
            }
            // Where both walls stop at a floor there is a web, however thin it is.
            let is_web = |[low, high]: &[f64; 2]| {
                let along = [low - OFF * cap, high + OFF * cap];
                [0.0, off].iter().any(|v| {
                    let from = [a.from[0] - a.way[1] * v, a.from[1] + a.way[0] * v];
                    let mut all = lines.iter();
                    all.any(|l| is_floor(l, a.width, from, a.way, along, cap))
                })
            };
            if holes.iter().any(is_web) {
                continue;
            }
            let thin = |l: &&Drawn| l.width <= a.width;
            let middle = |l: &Drawn| {
                let own = a.span(l, off / 2.0, cap);
                own.is_some_and(|s| s[1] > ends[0] && s[0] < ends[1])
            };
            let walls = [0.0, off].map(|v| Drawn {
                ends: ends.map(|u| {
                    let p = a.place(u);
                    [p[0] - a.way[1] * v, p[1] + a.way[0] * v]
                }),
                width: a.width,
                dash: "dash",
            });
            let ends_at = |w: &Drawn| (0..2).all(|k| is_at_edge(w, k, lines, cap));
            if !lines.iter().filter(thin).any(middle) || !walls.iter().all(ends_at) {
                continue;
            }
            let is_part = |l: &Drawn| {
                let own = [0.0, off].iter().find_map(|v| a.span(l, *v, cap));
                let within = |s: [f64; 2]| s[0] > ends[0] - OFF * cap && s[1] < ends[1] + OFF * cap;
                l.width <= a.width && own.is_some_and(within)
            };
            lines.retain(|l| !is_part(l));
            lines.extend(walls);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(a: Point, b: Point, width: f64, dash: &'static str) -> Drawn {
        Drawn {
            ends: [a, b],
            width,
            dash,
        }
    }

    /// A plate from y = 0 to y = 200 with these pieces of two walls at x = 100 and x = 160.
    fn hole(left: &[[f64; 2]], right: &[[f64; 2]], axis: bool) -> Vec<Drawn> {
        let mut all = vec![
            line([0.0, 0.0], [300.0, 0.0], 3.0, "none"),
            line([0.0, 200.0], [300.0, 200.0], 3.0, "none"),
        ];
        for (x, pieces) in [(100.0, left), (160.0, right)] {
            all.extend(
                pieces
                    .iter()
                    .map(|[a, b]| line([x, *a], [x, *b], 1.0, "dash")),
            );
        }
        if axis {
            all.push(line([130.0, 60.0], [130.0, 140.0], 1.0, "none"));
        }
        all
    }

    fn walls(all: &[Drawn]) -> usize {
        let is_whole = |l: &&Drawn| distance(l.ends[0], l.ends[1]) == 200.0;
        all.iter()
            .filter(|l| l.dash == "dash")
            .filter(is_whole)
            .count()
    }

    #[test]
    fn each_wall_shows_where_the_other_one_goes_on() {
        let left = [[0.0, 90.0], [130.0, 200.0]];
        let right = [[0.0, 20.0], [50.0, 200.0]];
        let mut all = hole(&left, &right, true);
        all[4].dash = "chain";
        all.push(line([100.0, 105.0], [100.0, 112.0], 1.0, "none"));
        whole(&mut all, 24.0);
        assert_eq!((walls(&all), all.len()), (2, 5), "{all:?}");
        // Nothing is between them: they can be two other edges.
        let mut all = hole(&left, &right, false);
        whole(&mut all, 24.0);
        assert_eq!(walls(&all), 0);
    }

    #[test]
    fn where_both_stop_the_hole_is_blind() {
        for (left, right) in [
            // From both sides, with a floor between them.
            ([[0.0, 90.0], [130.0, 200.0]], [[0.0, 90.0], [130.0, 200.0]]),
            // Neither reaches the other edge.
            ([[0.0, 50.0], [70.0, 120.0]], [[0.0, 80.0], [85.0, 120.0]]),
        ] {
            let mut all = hole(&left, &right, true);
            let before = all.len();
            whole(&mut all, 24.0);
            assert_eq!((walls(&all), all.len()), (0, before));
        }
    }
}
