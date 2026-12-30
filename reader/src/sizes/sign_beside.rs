//! The signs that are drawn beside a number: a Ø, a □ or a counterbore before it, a ° behind it.
//! Provenance: port of `append` in `web/page/read-texts.js`, of this repository.

use super::ground::Ground;
use super::level::wide;
use super::pattern::patterns;
use super::run::{Run, posts};
use super::sign::{AWAY, Sign, sign_in};
use super::words::is_number;
use crate::shapes::Point;

patterns! {
    MINUTES = new(r"\d (?=\d{{1,2}} ?')");
}

/// Is a Ø drawn before this number?
pub fn has_round(ground: &Ground, r: &Run) -> bool {
    let (from, to) = (r.x0 - 1.7 * r.size, r.x0 + 0.1 * r.size);
    sign_in(ground, r, from, to) == Sign::Known('Ø')
}

/// Where a run stands, for the others on its line.
pub struct Span {
    along: Point,
    y: f64,
    x0: f64,
    x1: f64,
}

impl Span {
    pub fn of(r: &Run) -> Self {
        Self {
            along: r.along,
            y: r.y,
            x0: r.x0,
            x1: r.x1,
        }
    }

    /// Does it end behind this place, and begin before this run, on its line?
    pub fn is_between(&self, r: &Run, from: f64) -> bool {
        self.along[0] * r.along[0] + self.along[1] * r.along[1] > 0.999
            && (self.y - r.y).abs() < r.size
            && self.x1 > from - 0.1 * r.size
            && self.x0 < r.x0
            && self.x1 < r.x1
    }
}

/// A sign that is drawn before the first letter. One that is not known is no reason to be sure (`odd`).
pub fn first(ground: &Ground, r: &mut Run, spans: &[Span]) {
    let sign = |r: &Run, away: f64, x0: f64| {
        // What stands in the cell before this one is no sign of this number (#111).
        let from = x0 - (1.7 + away) * r.size;
        let start = posts(ground, r, from, x0).into_iter().fold(from, f64::max);
        sign_in(ground, r, start, x0 + 0.1 * r.size)
    };
    let number = r.text.starts_with('(') || is_number(&r.text);
    let before = if number {
        sign(r, 0.0, r.x0)
    } else {
        Sign::None
    };
    // A Ø can also stand a little away (#126), but not with another text between: then it is the sign of that one.
    let alone = |away: f64| {
        !spans.iter().any(|o| {
            o.along[0] * r.along[0] + o.along[1] * r.along[1] > 0.999
                && (o.y - r.y).abs() < r.size
                && o.x1 > r.x0 - (1.7 + away) * r.size
                && o.x0 < r.x0
        })
    };
    let is_far = |away: &f64| alone(*away) && sign(r, *away, r.x0) == Sign::Known('Ø');
    let far = match before {
        Sign::Known('Ø') => Some(0.0),
        Sign::None | Sign::Odd if number => AWAY.into_iter().find(is_far),
        _ => None,
    };
    // Where that Ø begins, to a tenth of a letter: what stands before it is looked for from there on.
    let edge = far.map(|away| {
        let at = |k: u32| r.x0 - (1.7 + away - 0.1 * f64::from(k)) * r.size;
        let whole = |k: &u32| sign_in(ground, r, at(*k), r.x0 + 0.1 * r.size) == Sign::Known('Ø');
        at((1..=17).take_while(whole).last().unwrap_or(0)) - 0.1 * r.size
    });
    r.odd = far.is_none() && before == Sign::Odd;
    match (far, before) {
        (Some(away), _) => r.put('Ø', away),
        (_, Sign::Known(c)) if matches!(c, '□' | '↧' | '⌵' | '⌴' | '±') => r.put(c, 0.0),
        // It is known, but it is no sign that a size has.
        (_, Sign::Known(_)) => r.odd = true,
        _ => {}
    }
    // Before a Ø there can be one more: a counterbore, a countersink.
    if r.text.starts_with('Ø')
        && let Sign::Known(c @ ('⌵' | '⌴')) = sign(r, 0.0, edge.unwrap_or(r.x0))
    {
        r.put(c, 0.0);
    }
}

/// A ° that is drawn behind a number.
pub fn degree(ground: &Ground, r: &mut Run) {
    let is_degree = |u0, u1| sign_in(ground, r, u0, u1) == Sign::Known('°');
    if r.text.ends_with(|c: char| c.is_ascii_digit()) {
        if is_degree(r.x1 - 0.15 * r.size, r.x1 + 0.5 * r.size) {
            r.text.push('°');
            r.x1 += 0.35 * r.size;
        }
    } else if r.text.starts_with('(')
        && r.text.ends_with(" )")
        && is_degree(r.x1 - 0.95 * r.size, r.x1 - 0.2 * r.size)
    {
        r.text.truncate(r.text.len() - 2);
        r.text.push_str("°)");
    }
}

/// A ° that is drawn between the degrees and the minutes of one text: the file has only a blank there (#301).
pub fn minutes(ground: &Ground, r: &mut Run) {
    let Some(m) = MINUTES.find(&r.text) else {
        return;
    };
    let mut letters: Vec<char> = r.text.chars().collect();
    let at = m.end();
    letters[at - 1] = '°';
    let each = (r.x1 - r.x0) / wide(&letters);
    let (from, to) = (wide(&letters[..at - 1]) * each, wide(&letters[..at]) * each);
    let e = 0.2 * r.size;
    if sign_in(ground, r, r.x0 + from - e, r.x0 + to + e) == Sign::Known('°') {
        r.text = letters.into_iter().collect();
    }
}
