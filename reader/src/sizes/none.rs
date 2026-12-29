//! What only looks like a place for a number, or like a table.
//! Provenance: port of `web/page/read-none.js`, of this repository: it goes by the lines and the arrows alone.

use super::areas::{Sheet, Why};
use super::geometry::holds;
use super::join::{Candidate, Place};
use super::pairs::{Found, Pair};
use super::run::Run;
use crate::shapes::Point;
use std::collections::HashMap;

/// Arrows at the middles of two opposite sides of the sheet's frame, from outside.
fn centring(d: &Pair, sheet: &Sheet) -> bool {
    let Some(rim) = sheet.rim else { return false };
    let (a, b): (Point, Point) = (sheet.up(d.p), sheet.up(d.q));
    [0, 1].into_iter().any(|i| {
        let (low, high) = if a[i] < b[i] { (a, b) } else { (b, a) };
        let k = 1 - i;
        let middle = (rim[k] + rim[k + 2]) / 2.0;
        let slip = 0.03 * (rim[k + 2] - rim[k]);
        (low[i] - rim[i]).abs() < 1.5
            && (high[i] - rim[i + 2]).abs() < 1.5
            && [a, b].iter().all(|c| (c[k] - middle).abs() < slip)
    })
}

/// Marks the pairs of arrows that are no place. Between two sizes: each arrow has its partner on its own side, and both of
/// these places are shorter. They had room for their arrows inside, so a longer one would have it too.
pub fn no_places(found: &mut Found, sheet: &Sheet) {
    let mut inner: HashMap<usize, f64> = HashMap::new();
    for d in found.pairs.iter().filter(|d| d.inside) {
        inner.extend(d.of.map(|a| (a, d.long)));
    }
    for o in &found.open {
        inner.extend(o.of.map(|a| (a, o.long)));
    }
    for d in found.pairs.iter_mut().filter(|d| !d.inside) {
        let between = match d.of.map(|a| inner.get(&a)) {
            [Some(a), Some(b)] => Some(a.max(*b)),
            _ => None,
        };
        d.none = between.map_or_else(|| centring(d, sheet), |long| long < d.long);
        // A place between two sizes that is not longer may be one, but it is not told as a line without a number.
        d.alone &= between.is_none() && !d.none;
    }
}

/// A number in the gap of a line with an arrow at both ends stands in no cell of a table and at no zone: a rule has no arrows.
pub fn no_cells(pairs: &[Pair], sheet: &mut Sheet) {
    for d in pairs.iter().filter(|d| d.inside && d.gap.is_some()) {
        for r in &d.texts {
            if matches!(sheet.others[*r], Some(Why::Table | Why::Zone)) {
                sheet.others[*r] = None;
            }
        }
    }
}

/// A balloon inside a crowded view (many arrows, no real table) stays a balloon (`Why::Letter`).
pub fn keep_balloons(sheet: &mut Sheet, tips: &[Point], runs: &[Run]) {
    let views: Vec<_> = sheet
        .tables
        .iter()
        .filter(|b| {
            tips.iter()
                .filter(|p| holds(**b, sheet.up(**p), 1.0))
                .count()
                >= 6
        })
        .collect();
    if views.is_empty() {
        return;
    }
    for i in &sheet.balloons {
        if sheet.others[*i] == Some(Why::Table) {
            let at = sheet.up(runs[*i].middle());
            if views.iter().any(|b| holds(**b, at, 1.0)) {
                sheet.others[*i] = Some(Why::Letter);
            }
        }
    }
}

/// 3-11-49 of the changes is no 3 with two limits.
fn is_date(text: &str) -> bool {
    let parts: Vec<&str> = text.split(['-', '/', '.']).map(str::trim).collect();
    let digits = |p: &&str| !p.is_empty() && p.chars().all(|c| c.is_ascii_digit());
    parts.len() == 3 && parts.iter().all(digits)
}

/// The texts of a "table" that is a crowded view with its dimension lines: many arrows stand in it, and a table has none.
pub fn in_views(sheet: &Sheet, tips: &[Point], runs: &[Run]) -> Vec<usize> {
    let views: Vec<_> = sheet
        .tables
        .iter()
        .filter(|b| {
            let inside = tips.iter().filter(|p| holds(**b, sheet.up(**p), 1.0));
            inside.count() >= 6
        })
        .collect();
    let stands = |r: &Run| {
        let at = sheet.up(r.corner((r.x0 + r.x1) / 2.0, r.y));
        views.iter().any(|b| holds(**b, at, 1.0))
    };
    (0..runs.len())
        .filter(|i| sheet.others[*i] == Some(Why::Table))
        .filter(|i| stands(&runs[*i]) && !is_date(&runs[*i].text))
        .collect()
}

/// Is there no other line that this number stands nearly as near to?
pub fn only_line(
    item: usize,
    place: &Place,
    score: f64,
    list: &[Candidate],
    pairs: &[Pair],
) -> bool {
    !list.iter().any(|c| {
        c.item == item
            && c.place.pair != place.pair
            && !c.place.pair.is_some_and(|p| pairs[p].none)
            && c.score < score + 0.25
    })
}
