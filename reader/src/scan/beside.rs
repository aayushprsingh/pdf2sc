//! Ink as large as a letter right beside a number or in it, which no sign explains: a digit can be lost there, so the number is not sure.
//! Provenance: original code.

use super::grey::{Ink, Piece};
use super::text::Said;
use std::collections::HashSet;

/// Heights of a capital: so far a digit stands from the next one, and so far out of its row.
const GAP: f64 = 0.6;
/// So far a tolerance stands from its number.
const APART: f64 = 2.0;
const OUT: f64 = 0.15;
/// So wide a digit is at most, and so far around the row it is looked: what goes on farther is a line.
const WIDE: f64 = 0.8;
const OVER: f64 = 1.2;

/// Where the piece lies as the row is read: along it from its first letter, and up from its foot, in heights of a capital.
fn on_row(s: &Said, p: &Piece) -> ([f64; 2], [f64; 2]) {
    let [a, b] = s.way.map(|n| n as f64);
    let on = |x: usize, y: usize| {
        let (x, y) = (x as f64 - 0.5 - s.at[0], y as f64 - 0.5 - s.at[1]);
        [a * x + b * y, b * x - a * y].map(|n| n / s.cap)
    };
    let (p, q) = (on(p.x0, p.y0), on(p.x1 + 1, p.y1 + 1));
    let side = |k: usize| [p[k].min(q[k]), p[k].max(q[k])];
    (side(0), side(1))
}

/// Marks the first or the last sign of each number with such ink beside it.
pub fn doubted(said: &mut [Said], list: &[Piece]) {
    let used: HashSet<u16> = said.iter().flat_map(|s| s.ids.iter().copied()).collect();
    let free: Vec<&Piece> = list.iter().filter(|p| !used.contains(&p.id)).collect();
    for s in said.iter_mut() {
        let long = s.long / s.cap;
        let at = |p: &&Piece| {
            let (u, v) = on_row(s, p);
            let in_row = v[0] > -OUT && v[1] < 1.0 + OUT && v[1] - v[0] > 0.7;
            let first = u[1] <= 0.1 && u[1] > -GAP;
            let last = u[0] >= long - 0.1 && u[0] < long + GAP;
            (in_row && u[1] - u[0] < 1.3 && (first || last)).then_some(first)
        };
        let ends: Vec<bool> = free.iter().filter_map(at).collect();
        for first in ends {
            s.doubt(first);
        }
    }
}

/// A part of the ink that hangs together near a row, as the row is read: along it, up from its foot, and how many pixels it has.
struct Loose {
    u: [f64; 2],
    v: [f64; 2],
}

/// The ink around a row that is no letter of any text, in parts. What goes on out of the window is a line, and is left out.
fn loose(s: &Said, ink: &Ink, left: &[u16]) -> Vec<Loose> {
    let [a, b] = s.way.map(|n| n as f64);
    let from = [-(APART + WIDE) * s.cap, -OVER * s.cap];
    let wide = (s.long - 2.0 * from[0]).ceil().max(1.0) as usize;
    let high = (s.cap - 2.0 * from[1]).ceil().max(1.0) as usize;
    // The pixel at a place in the window, when it has such ink.
    let is = |i: usize| {
        let (u, v) = (from[0] + (i % wide) as f64, from[1] + (i / wide) as f64);
        let x = (s.at[0] + a * u + b * v).round();
        let y = (s.at[1] + b * u - a * v).round();
        let is_on = x >= 0.0 && y >= 0.0 && x < ink.w as f64 && y < ink.h as f64;
        is_on && {
            let k = y as usize * ink.w + x as usize;
            ink.b[k] == 1 && left[k] != 0
        }
    };
    let mut free: Vec<bool> = (0..wide * high).map(is).collect();
    let mut out = Vec::new();
    let mut todo = Vec::new();
    for start in 0..free.len() {
        if !std::mem::take(&mut free[start]) {
            continue;
        }
        todo.push(start);
        let ([mut u0, mut u1], [mut v0, mut v1]) = ([wide, 0], [high, 0]);
        while let Some(i) = todo.pop() {
            let (u, v) = (i % wide, i / wide);
            (u0, u1) = (u0.min(u), u1.max(u));
            (v0, v1) = (v0.min(v), v1.max(v));
            for v in v.saturating_sub(1)..(v + 2).min(high) {
                for u in u.saturating_sub(1)..(u + 2).min(wide) {
                    if std::mem::take(&mut free[v * wide + u]) {
                        todo.push(v * wide + u);
                    }
                }
            }
        }
        if u0 > 0 && v0 > 0 && u1 + 1 < wide && v1 + 1 < high {
            let on = |k: usize, n: usize| (from[k] + n as f64) / s.cap;
            out.push(Loose {
                u: [on(0, u0), on(0, u1 + 1)],
                v: [on(1, v0), on(1, v1 + 1)],
            });
        }
    }
    out
}

/// The same for ink that was cut away from a number, as the stroke of a 1 is that was taken for a line, and for a tolerance that nobody
/// read. `left`: 0 where a letter was read.
pub fn cut(said: &mut [Said], ink: &Ink, left: &[u16]) {
    for s in said.iter_mut() {
        if !s.text.contains(|c: char| c.is_ascii_digit()) {
            continue;
        }
        let long = s.long / s.cap;
        for p in loose(s, ink, left) {
            let [wide, high] = [p.u, p.v].map(|s| s[1] - s[0]);
            let is_near = |gap: f64| p.u[1] > -gap && p.u[0] < long + gap;
            let in_row = p.v[0] < 0.5 && p.v[1] > 0.5 && high > 0.6;
            // Above, below or aslant, as a tolerance stands. Its digits are smaller, and a slim piece there is a dash of a line.
            let is_beside = p.v[0] < 1.0 + GAP && p.v[1] > -GAP && high > 0.4 && wide > 0.2;
            let is_near = in_row && is_near(GAP) || is_beside && is_near(APART);
            if high < 1.35 && wide < 1.3 && is_near {
                s.doubt(p.u[0] + p.u[1] < long);
            }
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
            doubted(&mut said, &[own, piece(2, x, y)]);
            assert_eq!(!said[0].unsure.is_empty(), asks, "{x:?} {y:?} {way:?}");
        }
    }

    /// Ink in this box.
    fn ink([x0, y0, x1, y1]: [usize; 4]) -> Ink {
        let (w, h) = (300, 300);
        let mut b = vec![0; w * h];
        (y0..=y1).for_each(|y| b[y * w + x0..=y * w + x1].fill(1));
        Ink { w, h, b }
    }

    /// The 1 of 16 is a stroke, and was taken out as a line.
    #[test]
    fn a_number_beside_a_stroke_that_was_cut_away_is_not_sure() {
        for (stroke, way, asks) in [
            ([93, 180, 95, 199], LEVEL, true),
            ([118, 180, 120, 199], LEVEL, true),
            ([80, 204, 99, 206], UP, true),
            // The line that the size goes to, its own line, and a point.
            ([93, 150, 95, 230], LEVEL, false),
            ([60, 203, 200, 204], LEVEL, false),
            ([93, 196, 95, 199], LEVEL, false),
            // A digit of a tolerance behind it, and a dash there.
            ([138, 174, 146, 185], LEVEL, true),
            ([138, 174, 139, 185], LEVEL, false),
        ] {
            let ink = ink(stroke);
            let left: Vec<u16> = ink.b.iter().map(|b| u16::from(*b)).collect();
            let mut said = [six(way)];
            cut(&mut said, &ink, &left);
            assert_eq!(!said[0].unsure.is_empty(), asks, "{stroke:?} {way:?}");
            // As a letter of another text it says nothing.
            let mut said = [six(way)];
            cut(&mut said, &ink, &vec![0; left.len()]);
            assert!(said[0].unsure.is_empty());
        }
    }
}
