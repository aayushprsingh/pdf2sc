//! Where a decimal point can be lost between two digits: it is the smallest sign of all, and a pale one is no ink any more.
//! Provenance: original code.

use super::net::NONE;
use super::sheet::Doubtful;
use super::text::{LEAST, Row, SURE, Said, Sign};

/// Two digits that stand so far apart can have lost a point between them; and so far, when something dark is at their feet.
const ROOM: f64 = 0.34;
const SPOT: f64 = 0.2;
/// Capitals: a worn point is not larger, ends so near the foot of the row, and stands so near its digits.
const LARGE: f64 = 0.42;
const FOOT: f64 = 0.14;
const NEAR: f64 = 0.6;
/// Finer ink is dust.
const FINE: f64 = 0.08;

/// A small spot at the foot of the row, between two digits or before the first one, that is no sign the net knows: a worn point.
/// It can be a speck as well, so it is never sure.
pub(super) fn spots(signs: &mut [Sign], foot: f64, cap: f64) {
    let is_digit = |s: Option<&Sign>| s.is_some_and(|s| s.c.is_ascii_digit() && s.sure >= LEAST);
    for k in 0..signs.len() {
        let (s, after) = (&signs[k], signs.get(k + 1));
        let before = k.checked_sub(1).and_then(|k| signs.get(k));
        let unread = s.c == NONE || s.sure < LEAST;
        let small = s.span.wide().max(s.span.high()) as f64 <= LARGE * cap;
        let stands = ((s.span.v1 + 1) as f64 - foot).abs() <= FOOT * cap;
        let near = after.is_some_and(|a| a.span.u0 as f64 - s.span.u1 as f64 <= NEAR * cap);
        let first = before.is_none_or(|b| s.span.u0 as f64 - b.span.u1 as f64 > NEAR * cap);
        // An inch without a 0 before its point has two places or more. Before one digit alone it can be anything.
        let place = is_digit(before) || (first && is_digit(signs.get(k + 2)));
        if unread && small && stands && near && is_digit(after) && place {
            let s = &mut signs[k];
            s.c = '.';
            s.sure = POINT;
        }
    }
}
/// Read, and with a doubt.
const POINT: f32 = (LEAST + SURE) / 2.0;

impl Said {
    /// Asks for a point where ink that is in no text looks like one: `u` along the row and `v` up from its foot, in heights of a
    /// capital. Whatever took it out of the row, 2500 can be .2500.
    pub(super) fn doubt_spot(&mut self, u: [f64; 2], v: [f64; 2]) {
        let [wide, high] = [u, v].map(|s| s[1] - s[0]);
        let is_spot = wide.max(high) <= LARGE && wide.min(high) >= FINE && v[0].abs() <= FOOT;
        let signs: Vec<char> = self.text.chars().collect();
        let is_digit = |k: usize| signs.get(k).is_some_and(char::is_ascii_digit);
        let before = u[1] <= 0.05 && u[1] >= -NEAR && is_digit(0) && is_digit(1);
        let ends = self.ends.windows(2).position(|e| {
            // The digit behind it is wider than what is left of it here.
            u[0] >= e[0] / self.cap - 0.05 && u[1] < e[1] / self.cap - 0.15
        });
        let between = ends.filter(|k| is_digit(*k) && is_digit(k + 1));
        let at = match between {
            Some(k) => self.ends[k],
            None if before => 0.1 * self.cap,
            None => return,
        };
        if is_spot {
            let [a, b] = self.way.map(|n| n as f64);
            let v = -self.cap / 2.0;
            self.unsure.push(Doubtful {
                at: [self.at[0] + a * at - b * v, self.at[1] + b * at + a * v],
                sign: '.',
                other: None,
                lost: true,
            });
        }
    }
}

impl Row<'_> {
    /// How dark the paper is at the darkest place in this part of the row, whatever is said to be ink.
    fn darkest(&self, u: [usize; 2], v: [f64; 2]) -> f64 {
        let (pic, paper) = (self.sheet.pic, f64::from(self.sheet.paper));
        let all = (u[0]..=u[1]).flat_map(|u| {
            let [low, high] = v.map(|v| v.max(0.0).round() as usize);
            (low..=high).map(move |v| self.place(u as f64, v as f64))
        });
        all.map(|[x, y]| paper - pic.at(x as isize, y as isize))
            .fold(0.0, f64::max)
    }

    /// Is there room for a decimal point between these two digits, with something dark at their feet, or more room than digits
    /// have between them?
    pub fn has_room(&self, a: &Sign, b: &Sign) -> bool {
        let gap = b.span.u0 as f64 - a.span.u1 as f64 - 1.0;
        if gap > ROOM * self.cap && ![a, b].iter().any(|s| s.c == '1') {
            return true;
        }
        let side = (0.06 * self.cap).ceil() as usize;
        let between = [a.span.u1 + 1 + side, b.span.u0.saturating_sub(1 + side)];
        if gap < SPOT * self.cap || between[0] > between[1] {
            return false;
        }
        let [head, foot] = self.line;
        let at_foot = self.darkest(between, [foot - 0.2 * self.cap, foot]);
        let above = self.darkest(between, [head + 0.1 * self.cap, foot - 0.4 * self.cap]);
        let digit = self.darkest([a.span.u0, a.span.u1], [head, foot]);
        at_foot > above + 0.08 * digit
    }

    pub fn lost_point(&self, a: &Sign, b: &Sign) -> Doubtful {
        let u = (a.span.u1 + b.span.u0) as f64 / 2.0;
        Doubtful {
            at: self.place(u, (self.line[0] + self.line[1]) / 2.0),
            sign: '.',
            other: None,
            lost: true,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scan::signs::{LEVEL, Span};

    fn sign(c: char, [u0, u1]: [usize; 2], [v0, v1]: [usize; 2]) -> Sign {
        Sign {
            c,
            sure: 1.0,
            other: None,
            span: Span { u0, u1, v0, v1 },
            ids: Vec::new(),
        }
    }

    fn text(mut signs: Vec<Sign>) -> String {
        spots(&mut signs, 20.0, 20.0);
        let sure = signs.iter().filter(|s| s.c == '.').all(|s| s.sure < SURE);
        assert!(sure, "a worn point is never sure");
        signs.iter().map(|s| s.c).collect()
    }

    #[test]
    fn a_small_spot_at_the_foot_beside_digits_is_a_point() {
        let two = || sign('2', [0, 12], [0, 19]);
        let five = |u: usize| sign('5', [u, u + 12], [0, 19]);
        let spot = |v: usize| sign(NONE, [15, 18], [v, v + 3]);
        assert_eq!(text(vec![two(), spot(16), five(22)]), "2.5");
        // At half the height it is a dash.
        assert_eq!(text(vec![two(), spot(8), five(22)]), "2\u{fffd}5");
        // Before a number of two digits, but not before one alone.
        assert_eq!(text(vec![spot(16), five(22), five(37)]), ".55");
        assert_eq!(text(vec![spot(16), five(22)]), "\u{fffd}5");
        // As large as a digit.
        let large = sign(NONE, [15, 26], [6, 19]);
        assert_eq!(text(vec![two(), large, five(30)]), "2\u{fffd}5");
    }

    #[test]
    fn a_spot_that_is_in_no_text_asks_for_a_point() {
        let said = || Said {
            text: "250".into(),
            unsure: Vec::new(),
            way: LEVEL,
            at: [100.0, 200.0],
            long: 46.0,
            cap: 20.0,
            ids: Vec::new(),
            ends: vec![13.0, 31.0, 46.0],
        };
        for (u, v, asks) in [
            ([-0.4, -0.2], [0.0, 0.2], true),
            // In the gap behind the 2.
            ([0.7, 0.85], [0.0, 0.2], true),
            // Too far, too high, dust, and behind the number.
            ([-1.2, -1.0], [0.0, 0.2], false),
            ([-0.4, -0.2], [0.4, 0.6], false),
            ([-0.4, -0.36], [0.0, 0.04], false),
            ([2.5, 2.7], [0.0, 0.2], false),
        ] {
            let mut said = said();
            said.doubt_spot(u, v);
            assert_eq!(said.unsure.iter().any(|d| d.lost), asks, "{u:?} {v:?}");
        }
    }
}
