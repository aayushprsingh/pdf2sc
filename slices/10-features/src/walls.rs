//! What another view shows of a feature: a shape that is pushed through the body along the line of sight of its view is a box
//! in each view from the side, as wide as the shape. The lines on the two long sides of that box are its walls, seen or hidden;
//! where they end, the feature ends, and a line across is its floor.
//! Provenance: original code. `plugin/src/build/walls.rs` and `floors.rs` look for the walls of a round hole in the same way; here
//! it is one rule for each shape.

use crate::drawn::Drawn;
use crate::frame::{Look, NEAR};
use crate::sort::Sorted;

/// A piece of wall along the axis, in points of the page, the lower end first.
type Piece = [f64; 2];

/// What a view shows of the box: each piece from..to along the axis in mm, and whether a line across closes it at each end.
pub(crate) struct Walls {
    pub pieces: Vec<([f64; 2], [bool; 2])>,
    /// A side of the box lies inside of the view, so its wall could be seen.
    pub can_show: bool,
}

fn joined(mut all: Vec<Piece>) -> Vec<Piece> {
    all.sort_by(|a, b| a[0].total_cmp(&b[0]));
    let mut out: Vec<Piece> = Vec::new();
    for p in all {
        match out.last_mut() {
            Some(last) if p[0] <= last[1] + NEAR => last[1] = last[1].max(p[1]),
            _ => out.push(p),
        }
    }
    out
}

fn shared(one: &[Piece], other: &[Piece]) -> Vec<Piece> {
    let mut out = Vec::new();
    for a in one {
        for b in other {
            let (from, to) = (a[0].max(b[0]), a[1].min(b[1]));
            if to - from > NEAR {
                out.push([from, to]);
            }
        }
    }
    out
}

/// `axis`: along which the feature is cut; `across`: the other edge of the body that the view shows; `reach`: from where to
/// where the shape goes along `across`, in mm; `long`: how long the body is along `across` and along `axis`.
pub(crate) fn walls(
    drawn: &Drawn,
    look: &Look,
    sorted: &Sorted,
    axis: usize,
    across: usize,
    reach: [f64; 2],
    long: [f64; 2],
) -> Walls {
    // On the page the walls are level when the axis runs across the page.
    let level = look.across.0 == axis;
    let (along, side) = if level { (0, 1) } else { (1, 0) };
    let lines = || {
        sorted
            .edges
            .iter()
            .chain(&sorted.hidden)
            .map(|i| &drawn.lines[*i])
    };
    let runs = |l: &&crate::drawn::Line| {
        if level {
            l.is_level(NEAR)
        } else {
            l.is_upright(NEAR)
        }
    };
    let crosses = |l: &&crate::drawn::Line| {
        if level {
            l.is_upright(NEAR)
        } else {
            l.is_level(NEAR)
        }
    };
    let faces = [look.page(across, 0.0), look.page(across, long[0])];
    let at = [look.page(across, reach[0]), look.page(across, reach[1])];
    let inside = |p: f64| faces.iter().all(|f| (p - f).abs() > NEAR);
    let wall = |p: f64| {
        let on = lines()
            .filter(runs)
            .filter(|l| (l.a[side] - p).abs() <= NEAR);
        joined(
            on.map(|l| [l.a[along].min(l.b[along]), l.a[along].max(l.b[along])])
                .collect(),
        )
    };
    let found = match (inside(at[0]), inside(at[1])) {
        (true, true) => shared(&wall(at[0]), &wall(at[1])),
        (true, false) => wall(at[0]),
        (false, true) => wall(at[1]),
        (false, false) => Vec::new(),
    };
    let (low, high) = (at[0].min(at[1]), at[0].max(at[1]));
    let mm = |p: f64| {
        let place = if level { [p, 0.0] } else { [0.0, p] };
        look.mm(place)[along]
    };
    let closed = |p: f64| {
        let far = mm(p);
        let at_face = far.abs() <= look.near() || (far - long[1]).abs() <= look.near();
        !at_face
            && lines().filter(crosses).any(|l| {
                let (from, to) = (l.a[side].min(l.b[side]), l.a[side].max(l.b[side]));
                (l.a[along] - p).abs() <= NEAR && to.min(high) - from.max(low) > NEAR
            })
    };
    let pieces = found.iter().map(|p| {
        let (a, b) = (mm(p[0]), mm(p[1]));
        if a <= b {
            ([a, b], [closed(p[0]), closed(p[1])])
        } else {
            ([b, a], [closed(p[1]), closed(p[0])])
        }
    });
    Walls {
        pieces: pieces.collect(),
        can_show: inside(at[0]) || inside(at[1]),
    }
}
