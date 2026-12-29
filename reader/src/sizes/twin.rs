//! A number between two places that are equally long, on one straight line, when only one of them has a number: it fits both, so
//! its length does not say which one it belongs to (#78).
//! Provenance: port of `web/page/read-twin.js`, of this repository: it goes by the lines and the arrows alone.

use super::assign::Done;
use super::geometry::{cross, dot, minus};
use super::join::{Drawn, Item};
use super::pairs::Pair;
use super::scale::is_off;
use std::collections::HashSet;

/// Points: so far beside its line an arrow is still on it.
const SLIP: f64 = 0.7;

/// How far `o` is from `d` on the same straight line; `None` when it is not on it, or lies over it.
fn beside(d: &Pair, o: &Pair) -> Option<f64> {
    let ends = [o.p, o.q].map(|e| minus(e, d.p));
    if ends.iter().any(|e| cross(d.way, *e).abs() > SLIP) {
        return None;
    }
    let [a, b] = ends.map(|e| dot(d.way, e));
    let far = (a.min(b) - d.long).max(-a.max(b));
    (far > -SLIP).then_some(far)
}

/// Marks what was joined to one of two such places. A number in the gap of its line stands where only its own can stand.
pub fn twins(done: &mut Done, items: &[Item], drawn: &Drawn, per_point: f64) {
    let pairs = &drawn.pairs;
    let fits = |item: usize, p: usize| {
        let value = items[item].main.value;
        value.is_some_and(|v| !is_off(v, pairs[p].long, per_point))
    };
    let has: HashSet<usize> = done
        .iter()
        .filter_map(|(item, got)| got.place.pair.filter(|p| fits(*item, *p)))
        .collect();
    for (item, got) in done.iter_mut() {
        let Some(p) = got.place.pair.filter(|p| has.contains(p)) else {
            continue;
        };
        let d = &pairs[p];
        got.twin = d.gap.is_none()
            && (0..pairs.len())
                .filter(|o| !has.contains(o) && fits(*item, *o))
                .any(|o| beside(d, &pairs[o]).is_some_and(|far| far < 2.0 * d.long));
    }
}
