//! Ink as large as a letter right beside a number, which no sign explains: a digit can be lost there, so the number is not sure.
//! Provenance: original code.

use super::grey::Piece;
use super::text::Said;
use std::collections::{BTreeSet, HashSet};

/// Heights of a capital: so far a digit stands from the next one, and so far out of its row.
const GAP: f64 = 0.6;
const OUT: f64 = 0.15;
/// The slimmest sign, a 1.
const SLIM: f64 = 0.2;
/// The number of a piece that went whole as a line, before the letters were looked for.
pub const ERASED: u16 = 0;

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

/// The sign before a place in the row where none was read, when the piece lies there: a space, or a gap that is too small for one.
fn gap_at(s: &Said, u: [f64; 2]) -> Option<usize> {
    let ends: Vec<f64> = s.ends.iter().map(|e| e / s.cap).collect();
    let signs: Vec<char> = s.text.chars().collect();
    let inner = (1..ends.len().min(signs.len())).filter(|k| signs[k - 1] != ' ');
    inner
        .map(|k| (k - 1, signs[k] == ' '))
        .find_map(|(k, space)| {
            let to = ends[k + 1] - if space { -0.1 } else { SLIM };
            (u[0] > ends[k] - 0.1 && u[1] < to).then_some(k)
        })
}

/// Marks the first or the last sign of each number with such ink beside it. `dropped`: what was as large as a letter and was thrown
/// away as the barb of an arrow, the edge of a line or a sign in two tones. A digit can be among them, with a line through it, so
/// it need not stand as neatly in the row, and it can be one from the middle of the number: then the signs at both sides are marked.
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
        let is_neat = |u: [f64; 2], v: [f64; 2]| {
            v[0] > -OUT && v[1] < 1.0 + OUT && v[1] - v[0] > 0.7 && u[1] - u[0] < 1.3
        };
        let at = |(p, dropped): &(&Piece, bool)| {
            let (u, v) = on_row(s, p);
            let in_row = is_neat(u, v) || *dropped && v[1].min(1.0) - v[0].max(0.0) > 0.5;
            let first = u[1] <= 0.1 && u[1] > -GAP;
            let last = u[0] >= long - 0.1 && u[0] < long + GAP;
            (in_row && (first || last)).then_some(first)
        };
        let ends: Vec<bool> = all.iter().filter_map(at).collect();
        // What went whole as a line can be a 1 when it stands in the row as one.
        let inner = all.iter().filter(|(p, dropped)| *dropped || p.id == ERASED);
        let inner = inner.filter_map(|(p, dropped)| {
            let (u, v) = on_row(s, p);
            let in_row = if *dropped {
                v[1].min(1.0) - v[0].max(0.0) > 0.5
            } else {
                is_neat(u, v)
            };
            gap_at(s, u).filter(|_| in_row)
        });
        let inner: BTreeSet<usize> = inner.collect();
        for first in ends {
            s.doubt(first);
        }
        for k in inner {
            let after = if s.text.chars().nth(k + 1) == Some(' ') {
                k + 2
            } else {
                k + 1
            };
            s.doubt_at(k);
            s.doubt_at(after);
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

    /// In 1.500 the 1 was taken for a line: .500 is not the size.
    #[test]
    fn a_number_that_begins_with_its_point_can_lack_a_digit() {
        let own = piece(1, [100, 140], [180, 199]);
        for (x, asks) in [([90, 93], true), ([60, 63], false)] {
            let mut said = [Said {
                text: ".500".into(),
                long: 40.0,
                ends: vec![4.0, 16.0, 28.0, 40.0],
                ..six(LEVEL)
            }];
            doubted(&mut said, &[own, piece(2, x, [180, 199])], &[]);
            assert_eq!(!said[0].unsure.is_empty(), asks, "{x:?}");
        }
    }

    /// The same behind the point: 2.125 is read as 2. and 25, or as 2.25 with a gap. Then the signs at both sides are not sure. A line
    /// that is longer than the row, or beside it, hides no digit.
    #[test]
    fn a_number_that_lost_a_one_behind_its_point_is_not_sure() {
        let own = piece(1, [100, 160], [180, 199]);
        let row = |text: &str, ends: &[f64]| Said {
            text: text.into(),
            long: ends[ends.len() - 1],
            ends: ends.to_vec(),
            ..six(LEVEL)
        };
        for (text, ends) in [("2.", vec![14.0, 20.0]), ("2,", vec![14.0, 20.0])] {
            let mut said = [row(text, &ends)];
            doubted(&mut said, &[own, piece(0, [124, 127], [180, 199])], &[]);
            assert_eq!(said[0].unsure.len(), 1, "{text}");
        }
        for (x, y, doubts) in [
            ([124, 127], [180, 199], 2),
            ([124, 127], [150, 230], 0),
            ([124, 127], [203, 222], 0),
            ([104, 107], [180, 199], 0),
        ] {
            let mut said = [row("2.25", &[14.0, 20.0, 46.0, 60.0])];
            doubted(&mut said, &[own, piece(0, x, y)], &[]);
            assert_eq!(said[0].unsure.len(), doubts, "{x:?} {y:?}");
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

    /// In 105 a line runs through the 0, which was thrown away: 1 5 or 15 is not the size, whether the gap was read as a space or not.
    /// A piece that lies over a sign that was read hides none.
    #[test]
    fn a_number_that_lacks_a_digit_in_its_middle_is_not_sure() {
        let list = [
            piece(1, [100, 105], [180, 199]),
            piece(2, [126, 139], [180, 199]),
        ];
        let gap = piece(7, [109, 122], [176, 203]);
        let over = piece(7, [128, 137], [176, 203]);
        for (text, ends) in [("1 5", vec![6.0, 26.0, 40.0]), ("15", vec![6.0, 40.0])] {
            for (dropped, asks) in [(gap, 2), (over, 0)] {
                let mut said = [Said {
                    text: text.into(),
                    long: 40.0,
                    ids: vec![1, 2],
                    ends: ends.clone(),
                    ..six(LEVEL)
                }];
                doubted(&mut said, &list, &[dropped]);
                assert_eq!(said[0].unsure.len(), asks, "{text} {dropped:?}");
            }
        }
    }
}
