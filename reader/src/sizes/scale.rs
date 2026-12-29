//! The scale of a page: what the lengths of its lines say, and what the title block says.
//! Provenance: port of `lengthsSay`, `off` and `weigh` in `web/page/read.js`, of this repository.

use super::Unit;
use super::assign::Done;
use super::join::{Drawn, Item};
use super::said::Said;

/// Of a length: a CAD program draws exactly.
const TIGHT: f64 = 0.006;
/// Points.
const SLIP: f64 = 0.6;

/// Is this number another one than its line is long?
pub fn is_off(value: f64, long: f64, per_point: f64) -> bool {
    (long * per_point - value).abs() > (TIGHT * value).max(SLIP * per_point)
}

/// The largest group of lengths that say the same scale. `per_point`: the true length of a point.
#[derive(Clone, Copy, Debug)]
pub struct Lines {
    pub per_point: f64,
    pub fit: usize,
    pub of: usize,
}

pub fn lengths_say(items: &[Item], done: &Done, drawn: &Drawn) -> Option<Lines> {
    let all: Vec<(f64, f64)> = done
        .iter()
        .filter(|(i, got)| !items[**i].main.reference && got.place.turn.is_none())
        .filter_map(|(i, got)| {
            let main = &items[*i].main;
            let long = drawn.length_of(main.sort, &got.place);
            Some((main.value.filter(|v| *v > 0.0)? / long, long))
        })
        .collect();
    let mut best: Option<(usize, f64, f64)> = None;
    for (ratio, _) in &all {
        let same = |x: &&(f64, f64)| (x.0 / ratio - 1.0).abs() < 0.01 + SLIP / x.1;
        let (mut fit, mut long, mut sum) = (0, 0.0, 0.0);
        for (r, l) in all.iter().filter(same) {
            fit += 1;
            long += l;
            sum += r * l;
        }
        if best.is_none_or(|b| fit > b.0 || (fit == b.0 && long > b.1)) {
            best = Some((fit, long, sum / long));
        }
    }
    let of = all.len();
    best.filter(|b| b.0 >= 2 && 2 * b.0 >= of)
        .map(|(fit, _, per_point)| Lines { per_point, fit, of })
}

/// Do the title block and the lengths say the same?
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    None,
    /// Only the lengths say something, or only the words.
    Lines,
    Words,
    Agree,
    Differ,
    /// Both agree when the unit is the one that is given.
    Unit,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Scale {
    pub state: State,
    /// The unit of the drawing, or the only one with which the title block and the lengths agree. That one is a proposal: the
    /// drawing does not name it.
    pub unit: Option<Unit>,
    /// The drawing names a unit, and the title block and the lengths agree only in this other one.
    pub other: Option<Unit>,
    /// The true length of a point on the paper, by the lengths and by the words, in the unit of the drawing.
    pub per_point: Option<f64>,
    pub per_words: Option<f64>,
    /// How the title block writes it, or scales that do not agree: then none of them is taken.
    pub said: Option<String>,
    pub unsure: Vec<String>,
    /// How many sizes fit the scale of the lengths, and how many have a line.
    pub fit: usize,
    pub of: usize,
}

pub fn weigh(
    said: Option<&Said>,
    unsure: Vec<String>,
    unit: Option<Unit>,
    lines: Option<Lines>,
) -> Scale {
    let by = |u: Unit| {
        let inch = if u == Unit::Inch { 1.0 } else { 25.4 };
        inch / 72.0 * said.map_or(1.0, |s| s.to / s.of)
    };
    let same = |u: &Unit| lines.is_some_and(|l| (l.per_point / by(*u) - 1.0).abs() < 0.02);
    let (mut found, mut other) = (unit, None);
    let state = match (said, lines, unit) {
        (None, None, _) => State::None,
        (None, Some(_), _) => State::Lines,
        (Some(_), None, _) => State::Words,
        (Some(_), Some(_), Some(u)) if same(&u) => State::Agree,
        (Some(_), Some(_), Some(_)) => {
            other = [Unit::Mm, Unit::Inch].into_iter().find(same);
            State::Differ
        }
        (Some(_), Some(_), None) => {
            found = [Unit::Mm, Unit::Inch].into_iter().find(same);
            found.map_or(State::Differ, |_| State::Unit)
        }
    };
    Scale {
        state,
        unit: found,
        other,
        per_point: lines.map(|l| l.per_point),
        per_words: said.and(found).map(by),
        said: said.map(|s| s.text.clone()),
        unsure,
        fit: lines.map_or(0, |l| l.fit),
        of: lines.map_or(0, |l| l.of),
    }
}
