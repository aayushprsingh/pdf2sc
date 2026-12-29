//! Two checks that need no scale. The numbers of a row add up to the number over all of them; and the same two edges have
//! the same number in two views that stand in line. Both look only at ties that were made, and both raise a doubt, never
//! a change.
//! Provenance: original code. That a size is given once and that a second one may not disagree is rule 158 of
//! docs/standards/RULES.md on the branch `issue-301-rules`; the sum of a row is school arithmetic.

use crate::doubt::Doubt;
use crate::drawn::Number;
use crate::geometry::{cross, dot, minus, unit};
use crate::places::{Place, Way};
use crate::scales::decimals;
use crate::whole::is_drawn;
use pdf2sc_sheet::{Point, Shows, Sort};

/// Two ends are one, in points.
const SAME: f64 = 1.0;
/// No more rows are tried for one size.
const MOST_TRIES: usize = 2000;

/// A tied size between two tips: its number, its direction, and from where to where it goes along it.
struct Laid {
    number: usize,
    view: Option<usize>,
    way: Point,
    low: f64,
    high: f64,
    value: f64,
    /// Half of the last digit that is written.
    rounded: f64,
}

fn laid(numbers: &[&Number], places: &[Place], at: &[Option<usize>]) -> Vec<Laid> {
    let mut out = Vec::new();
    for (n, place) in at.iter().enumerate() {
        let Some(place) = place.map(|p| &places[p]) else {
            continue;
        };
        let reading = &numbers[n].reading;
        let is_length = place.span.shows == Shows::Length && place.way != Way::Leader;
        if !is_length || !is_drawn(numbers[n]) || reading.sort == Sort::Radius {
            continue;
        }
        let Some(mut way) = unit(minus(place.tips[1], place.tips[0])) else {
            continue;
        };
        if way[0] < -1e-6 || (way[0].abs() <= 1e-6 && way[1] < 0.0) {
            way = [-way[0], -way[1]];
        }
        let (a, b) = (dot(place.tips[0], way), dot(place.tips[1], way));
        out.push(Laid {
            number: n,
            view: place.span.view,
            way,
            low: a.min(b),
            high: a.max(b),
            value: reading.value.unwrap_or(0.0),
            rounded: 0.5
                * 10f64.powi(-(decimals(&reading.text, reading.value.unwrap_or(0.0)) as i32)),
        });
    }
    out
}

/// Walks from `at` to the end of `whole` over sizes that follow each other, and gives each row that gets there.
fn walk(
    all: &[Laid],
    whole: &Laid,
    at: f64,
    row: &mut Vec<usize>,
    found: &mut Vec<Vec<usize>>,
    tries: &mut usize,
) {
    if (at - whole.high).abs() <= SAME {
        if row.len() >= 2 {
            found.push(row.clone());
        }
        return;
    }
    for (i, one) in all.iter().enumerate() {
        let follows = one.view == whole.view
            && cross(one.way, whole.way).abs() < 0.02
            && (one.low - at).abs() <= SAME
            && one.high <= whole.high + SAME
            && one.number != whole.number
            && !row.contains(&i);
        if follows && *tries < MOST_TRIES && row.len() < 16 {
            *tries += 1;
            row.push(i);
            walk(all, whole, one.high, row, found, tries);
            row.pop();
        }
    }
}

/// The doubts of the ties, each with the number that it is about. `at`: the place of each number, or none.
/// `in_line`: are these two views in one group?
pub fn checked(
    numbers: &[&Number],
    places: &[Place],
    at: &[Option<usize>],
    in_line: &dyn Fn(usize, usize) -> bool,
) -> Vec<(usize, Doubt)> {
    let all = laid(numbers, places, at);
    let mut out: Vec<(usize, Doubt)> = Vec::new();
    for whole in &all {
        let (mut found, mut tries) = (Vec::new(), 0);
        walk(
            &all,
            whole,
            whole.low,
            &mut Vec::new(),
            &mut found,
            &mut tries,
        );
        for row in found {
            let sum: f64 = row.iter().map(|i| all[*i].value).sum();
            let slack: f64 = row.iter().map(|i| all[*i].rounded).sum::<f64>() + whole.rounded;
            if (sum - whole.value).abs() > slack + 1e-9 {
                let off = Doubt::RowOff { parts_say: sum };
                let about = row.iter().map(|i| all[*i].number).chain([whole.number]);
                for n in about {
                    if !out.contains(&(n, off.clone())) {
                        out.push((n, off.clone()));
                    }
                }
            }
        }
    }
    for (i, a) in all.iter().enumerate() {
        for b in &all[i + 1..] {
            let (Some(v), Some(w)) = (a.view, b.view) else {
                continue;
            };
            let same_edges = v != w
                && in_line(v, w)
                && cross(a.way, b.way).abs() < 0.02
                && (a.low - b.low).abs() <= SAME
                && (a.high - b.high).abs() <= SAME;
            if same_edges && (a.value - b.value).abs() > a.rounded + b.rounded + 1e-9 {
                out.push((a.number, Doubt::OtherView { says: b.value }));
                out.push((b.number, Doubt::OtherView { says: a.value }));
            }
        }
    }
    out
}
