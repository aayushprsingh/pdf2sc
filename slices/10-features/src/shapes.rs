//! The shapes of one view that are evidence for a feature: a whole circle, two half circles with two lines (a slot), an arc
//! that ends on the edge of the view (a round groove), and each piece that the outline lacks of its box (a step). On the page,
//! in points; no size has a say.
//! Provenance: original code. That two half circles with two lines are a slot is also what `slots.rs` of the branch
//! issue-301-builder goes by; the missing pieces of the outline are found by our own flood over the boxes between the lines.

use crate::drawn::Drawn;
use crate::frame::NEAR;
use crate::sort::Sorted;
use pdf2sc_sheet::{Area, Point};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Circle {
    pub arc: usize,
    pub c: Point,
    pub r: f64,
    pub hidden: bool,
}

/// A slot: `c` are the middles of its two round ends, the left or the upper one first.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Obround {
    pub arcs: [usize; 2],
    pub lines: [usize; 2],
    pub c: [Point; 2],
    pub r: f64,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Shapes {
    pub circles: Vec<Circle>,
    pub obrounds: Vec<Obround>,
    /// Arcs whose two ends lie on one side of the box of the view: what is round of a groove.
    pub bites: Vec<Circle>,
    /// The pieces that the outline lacks of its box.
    pub notches: Vec<Area>,
    /// The lines that are the outline: on a side of the box or of a notch.
    pub outline: Vec<usize>,
    /// The outline is not closed, or it leaves less than it cuts away.
    pub open: bool,
    /// The circle that is the outline of the view.
    pub round_outline: Option<usize>,
}

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() <= NEAR
}

/// A level or upright piece: at `at`, from `from` to `to`.
#[derive(Clone, Copy)]
struct Piece {
    at: f64,
    from: f64,
    to: f64,
}

fn values(mut all: Vec<f64>) -> Vec<f64> {
    all.sort_by(f64::total_cmp);
    all.dedup_by(|b, a| close(*a, *b));
    all
}

fn covered(pieces: &[Piece], at: f64, from: f64, to: f64) -> bool {
    pieces
        .iter()
        .any(|p| close(p.at, at) && p.from <= from + NEAR && p.to >= to - NEAR)
}

pub fn shapes(drawn: &Drawn, area: &Area, sorted: &Sorted) -> Shapes {
    let mut out = Shapes::default();
    let whole = |i: &usize| drawn.arcs[*i].is_whole();
    let circle = |i: usize, hidden: bool| Circle {
        arc: i,
        c: drawn.arcs[i].centre,
        r: drawn.arcs[i].radius,
        hidden,
    };
    out.circles = sorted
        .rounds
        .iter()
        .copied()
        .filter(whole)
        .map(|i| circle(i, false))
        .collect();
    out.circles.extend(
        sorted
            .hidden_rounds
            .iter()
            .copied()
            .filter(whole)
            .map(|i| circle(i, true)),
    );
    let halves: Vec<usize> = sorted
        .rounds
        .iter()
        .copied()
        .filter(|i| !whole(i))
        .collect();
    let mut in_slot = Vec::new();
    for (n, &i) in halves.iter().enumerate() {
        for &j in &halves[n + 1..] {
            if let Some(found) = obround(drawn, sorted, i, j) {
                in_slot.extend([i, j]);
                out.obrounds.push(found);
            }
        }
    }
    // The level and the upright edges, and the chord of each arc that ends on a side of the box: it closes the outline there.
    let (mut level, mut upright) = (Vec::new(), Vec::new());
    for &i in &sorted.edges {
        let l = &drawn.lines[i];
        if l.is_level(NEAR) {
            level.push(Piece {
                at: l.a[1],
                from: l.a[0].min(l.b[0]),
                to: l.a[0].max(l.b[0]),
            });
        } else if l.is_upright(NEAR) {
            upright.push(Piece {
                at: l.a[0],
                from: l.a[1].min(l.b[1]),
                to: l.a[1].max(l.b[1]),
            });
        }
    }
    for &i in halves.iter().filter(|i| !in_slot.contains(i)) {
        let [p, q] = drawn.arcs[i].ends();
        let on_level = close(p[1], q[1]) && (close(p[1], area.top) || close(p[1], area.bottom));
        let on_upright = close(p[0], q[0]) && (close(p[0], area.left) || close(p[0], area.right));
        if on_level {
            level.push(Piece {
                at: p[1],
                from: p[0].min(q[0]),
                to: p[0].max(q[0]),
            });
        } else if on_upright {
            upright.push(Piece {
                at: p[0],
                from: p[1].min(q[1]),
                to: p[1].max(q[1]),
            });
        }
        if on_level || on_upright {
            out.bites.push(circle(i, false));
        }
    }
    // A circle that touches all four sides of the box is the outline itself: a turned part seen along its axis.
    let fills = |c: &Circle| {
        let sides = [
            c.c[0] - area.left,
            area.right - c.c[0],
            c.c[1] - area.top,
            area.bottom - c.c[1],
        ];
        !c.hidden && sides.iter().all(|far| close(*far, c.r))
    };
    if let Some(whole) = out.circles.iter().find(|c| fills(c)) {
        out.round_outline = Some(whole.arc);
        return out;
    }
    let ends = |pieces: &[Piece]| {
        pieces
            .iter()
            .flat_map(|p| [p.from, p.to])
            .collect::<Vec<_>>()
    };
    let xs = values(
        [
            vec![area.left, area.right],
            upright.iter().map(|p| p.at).collect(),
            ends(&level),
        ]
        .concat(),
    );
    let ys = values(
        [
            vec![area.top, area.bottom],
            level.iter().map(|p| p.at).collect(),
            ends(&upright),
        ]
        .concat(),
    );
    out.notches = notches(&xs, &ys, &level, &upright);
    let box_area = (area.right - area.left) * (area.bottom - area.top);
    let gone: f64 = out
        .notches
        .iter()
        .map(|n| (n.right - n.left) * (n.bottom - n.top))
        .sum();
    // An outline that is not closed lets the flood into all of the box: then nothing of it is a step.
    if gone > 0.98 * box_area {
        out.open = true;
        out.notches.clear();
    }
    let sides: Vec<&Area> = std::iter::once(area).chain(out.notches.iter()).collect();
    for &i in &sorted.edges {
        let l = &drawn.lines[i];
        let on = |a: &&Area| {
            (l.is_level(NEAR) && (close(l.a[1], a.top) || close(l.a[1], a.bottom)))
                || (l.is_upright(NEAR) && (close(l.a[0], a.left) || close(l.a[0], a.right)))
        };
        if sides.iter().any(on) {
            out.outline.push(i);
        }
    }
    out
}

/// Two half circles of one size whose middles are level or upright to each other, and the two edges from end to end.
fn obround(drawn: &Drawn, sorted: &Sorted, i: usize, j: usize) -> Option<Obround> {
    let (a, b) = (&drawn.arcs[i], &drawn.arcs[j]);
    let half = |sweep: f64| (sweep.abs() - 180.0).abs() <= 1.0;
    if !half(a.sweep) || !half(b.sweep) || !close(a.radius, b.radius) {
        return None;
    }
    let level = close(a.centre[1], b.centre[1]) && !close(a.centre[0], b.centre[0]);
    let upright = close(a.centre[0], b.centre[0]) && !close(a.centre[1], b.centre[1]);
    if !level && !upright {
        return None;
    }
    let k = if level { 0 } else { 1 };
    let (first, second) = if a.centre[k] <= b.centre[k] {
        (i, j)
    } else {
        (j, i)
    };
    let (c0, c1) = (drawn.arcs[first].centre, drawn.arcs[second].centre);
    let side = |way: f64| {
        sorted.edges.iter().copied().find(|&e| {
            let l = &drawn.lines[e];
            let (from, to) = (l.a[k].min(l.b[k]), l.a[k].max(l.b[k]));
            let flat = close(l.a[1 - k], c0[1 - k] + way * a.radius)
                && close(l.b[1 - k], c0[1 - k] + way * a.radius);
            flat && close(from, c0[k]) && close(to, c1[k])
        })
    };
    Some(Obround {
        arcs: [first, second],
        lines: [side(-1.0)?, side(1.0)?],
        c: [c0, c1],
        r: a.radius,
    })
}

/// The boxes between the lines that can be reached from outside of the outline, joined to the fewest boxes.
fn notches(xs: &[f64], ys: &[f64], level: &[Piece], upright: &[Piece]) -> Vec<Area> {
    let (wide, high) = (xs.len().saturating_sub(1), ys.len().saturating_sub(1));
    if wide == 0 || high == 0 || wide * high > 10_000 {
        return Vec::new();
    }
    // Is the way between two boxes open? `i`, `j`: the box; the side is its left one (0) or its upper one (1).
    let open_left = |i: usize, j: usize| !covered(upright, xs[i], ys[j], ys[j + 1]);
    let open_top = |i: usize, j: usize| !covered(level, ys[j], xs[i], xs[i + 1]);
    let mut out = vec![false; wide * high];
    let mut next = Vec::new();
    for j in 0..high {
        if open_left(0, j) {
            next.push((0, j));
        }
        if open_left(wide, j) {
            next.push((wide - 1, j));
        }
    }
    for i in 0..wide {
        if open_top(i, 0) {
            next.push((i, 0));
        }
        if open_top(i, high) {
            next.push((i, high - 1));
        }
    }
    while let Some((i, j)) = next.pop() {
        if std::mem::replace(&mut out[j * wide + i], true) {
            continue;
        }
        if i > 0 && open_left(i, j) {
            next.push((i - 1, j));
        }
        if i + 1 < wide && open_left(i + 1, j) {
            next.push((i + 1, j));
        }
        if j > 0 && open_top(i, j) {
            next.push((i, j - 1));
        }
        if j + 1 < high && open_top(i, j + 1) {
            next.push((i, j + 1));
        }
    }
    // Runs of boxes in a row, then rows with the same run below each other.
    let mut found: Vec<(usize, usize, usize, usize)> = Vec::new();
    for j in 0..high {
        let mut i = 0;
        while i < wide {
            if !out[j * wide + i] {
                i += 1;
                continue;
            }
            let from = i;
            while i < wide && out[j * wide + i] {
                i += 1;
            }
            match found
                .iter_mut()
                .find(|f| f.0 == from && f.1 == i && f.3 == j)
            {
                Some(above) => above.3 = j + 1,
                None => found.push((from, i, j, j + 1)),
            }
        }
    }
    let area = |f: &(usize, usize, usize, usize)| Area::of([xs[f.0], ys[f.2], xs[f.1], ys[f.3]]);
    found.iter().map(area).collect()
}
