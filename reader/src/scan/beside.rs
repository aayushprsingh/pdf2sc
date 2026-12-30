//! Ink as large as a letter right beside a number, which no sign explains: a digit can be lost there, so the number is not sure.
//! Provenance: original code.

use super::grey::Piece;
use super::text::Said;
use std::collections::HashSet;

/// Heights of a capital: so far a digit stands from the next one, and so far out of its row.
const GAP: f64 = 0.6;
const OUT: f64 = 0.15;

/// Where the piece lies as the row is read: along it from its first letter, and up from its foot, in heights of a capital.
pub fn on_row(s: &Said, p: &Piece) -> ([f64; 2], [f64; 2]) {
    let [a, b] = s.way.map(|n| n as f64);
    let on = |x: usize, y: usize| {
        let (x, y) = (x as f64 - 0.5 - s.at[0], y as f64 - 0.5 - s.at[1]);
        [a * x + b * y, b * x - a * y].map(|n| n / s.cap)
    };
    let (p, q) = (on(p.x0, p.y0), on(p.x1 + 1, p.y1 + 1));
    let side = |k: usize| [p[k].min(q[k]), p[k].max(q[k])];
    (side(0), side(1))
}

/// Marks the first or the last sign of each number with such ink beside it. `dropped`: what was as large as a letter and was thrown
/// away as the barb of an arrow, the edge of a line or a sign in two tones. A digit can be among them, with a line through it, so
/// it need not stand as neatly in the row.
pub fn doubted(said: &mut [Said], list: &[Piece], dropped: &[Piece]) {
    let used: HashSet<u16> = said.iter().flat_map(|s| s.ids.iter().copied()).collect();
    let free = list.iter().filter(|p| !used.contains(&p.id));
    let free: Vec<(&Piece, bool)> = free.map(|p| (p, false)).collect();
    let all: Vec<(&Piece, bool)> = free
        .into_iter()
        .chain(dropped.iter().map(|p| (p, true)))
        .collect();
    for s in said.iter_mut() {
        let long = s.long / s.cap;
        let at = |(p, dropped): &(&Piece, bool)| {
            let (u, v) = on_row(s, p);
            let neat = v[0] > -OUT && v[1] < 1.0 + OUT && v[1] - v[0] > 0.7 && u[1] - u[0] < 1.3;
            let in_row = neat || *dropped && v[1].min(1.0) - v[0].max(0.0) > 0.5;
            let first = u[1] <= 0.1 && u[1] > -GAP;
            let last = u[0] >= long - 0.1 && u[0] < long + GAP;
            (in_row && (first || last)).then_some(first)
        };
        let ends: Vec<bool> = all.iter().filter_map(at).collect();
        for first in ends {
            s.doubt(first);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scan::signs::{LEVEL, UP, Way};

    fn six(way: Way) -> Said {
        Said {
            text: "6".into(),
            unsure: Vec::new(),
            way,
            at: [100.0, 200.0],
            long: 14.0,
            cap: 20.0,
            ids: vec![1],
            ends: vec![14.0],
        }
    }

    fn piece(id: u16, [x0, x1]: [usize; 2], [y0, y1]: [usize; 2]) -> Piece {
        Piece {
            id,
            x0,
            x1,
            y0,
            y1,
            n: 100,
        }
    }

    /// In 60 the 0 looks like a hole, and was left out: then 6 is not the size.
    #[test]
    fn a_number_beside_ink_that_nothing_explains_is_not_sure() {
        let own = piece(1, [100, 113], [180, 199]);
        for (x, y, way, asks) in [
            ([117, 130], [180, 199], LEVEL, true),
            ([84, 97], [180, 199], LEVEL, true),
            // Another row, and far away.
            ([117, 130], [210, 229], LEVEL, false),
            ([140, 153], [180, 199], LEVEL, false),
            // A point or a dash of a line is no digit.
            ([117, 130], [189, 191], LEVEL, false),
            ([81, 100], [170, 183], UP, true),
        ] {
            let mut said = [six(way)];
            doubted(&mut said, &[own, piece(2, x, y)], &[]);
            assert_eq!(!said[0].unsure.is_empty(), asks, "{x:?} {y:?} {way:?}");
        }
    }

    /// In 60 an edge of the part runs through the 0: it has two tones and was thrown away as no sign. So was a 1 that looks like
    /// the edge of a line. The 6 is not the size then either. A barb far from the number says nothing.
    #[test]
    fn a_number_beside_a_piece_that_was_thrown_away_is_not_sure() {
        let own = piece(1, [100, 113], [180, 199]);
        for (x, y, asks) in [
            ([117, 130], [180, 199], true),
            // The edge sticks out of the row above and below.
            ([117, 132], [172, 206], true),
            ([118, 120], [180, 199], true),
            ([160, 173], [180, 199], false),
            ([117, 130], [215, 234], false),
        ] {
            let mut said = [six(LEVEL)];
            doubted(&mut said, &[own], &[piece(7, x, y)]);
            assert_eq!(!said[0].unsure.is_empty(), asks, "{x:?} {y:?}");
        }
    }
}
