//! Follows a line on through a place where others cross or touch it. The thinned lines are cut at each such place: a small round corner that a
//! leader points at would be two pieces, each too short to be round, and a leader that goes over an edge would lose its arrow.
//! Provenance: original code; two pieces are one line when one straight line, or one circle, lies near to the ends of both.

use super::lines::{Sight, alike};
use super::split::off_one;
use super::thin::Chain;
use crate::shapes::{Point, distance};
use std::collections::HashMap;

/// Heights of a capital: next to a crossing the thinned line is bent, up to here.
const BENT: f64 = 0.16;
/// So far from the crossing its way is looked at.
const FAR: f64 = 1.1;
/// Pieces that are shorter lie between two parts of one crossing.
const BRIDGE: f64 = 0.3;

/// One end of a chain at a crossing.
struct End {
    chain: usize,
    /// It is its first place.
    first: bool,
    /// From the crossing on, without what is bent.
    way: Vec<Point>,
    weight: Option<f64>,
}

struct Pair {
    a: usize,
    b: usize,
    off: f64,
    alike: bool,
}

type Place = [u64; 2];

fn place(p: Point) -> Place {
    p.map(f64::to_bits)
}

/// Which crossing each end belongs to: ends at one place, and those that a very short piece ties together.
fn crossings(chains: &[Chain], bridge: impl Fn(&Chain) -> bool) -> HashMap<Place, usize> {
    let mut of: HashMap<Place, usize> = HashMap::new();
    for c in chains {
        for p in [c.points.first(), c.points.last()].into_iter().flatten() {
            let new = of.len();
            of.entry(place(*p)).or_insert(new);
        }
    }
    let mut up: Vec<usize> = (0..of.len()).collect();
    fn top(up: &mut [usize], mut k: usize) -> usize {
        while up[k] != k {
            up[k] = up[up[k]];
            k = up[k];
        }
        k
    }
    for c in chains.iter().filter(|c| bridge(c)) {
        let ends = [c.points.first(), c.points.last()].map(|p| p.and_then(|p| of.get(&place(*p))));
        if let [Some(a), Some(b)] = ends {
            let (a, b) = (top(&mut up, *a), top(&mut up, *b));
            up[a] = b;
        }
    }
    of.into_iter().map(|(p, k)| (p, top(&mut up, k))).collect()
}

/// The pairs of ends at one crossing that go on in each other, the best ones first, each end once.
fn pairs(ends: &[End], slip: f64) -> Vec<Pair> {
    let mut all = Vec::new();
    for (a, p) in ends.iter().enumerate() {
        for (b, q) in ends.iter().enumerate().skip(a + 1) {
            if p.chain == q.chain {
                continue;
            }
            let (Some(near), Some(far)) = (p.way.first(), p.way.last()) else {
                continue;
            };
            let (Some(on), Some(end)) = (q.way.first(), q.way.last()) else {
                continue;
            };
            let [u, v] = [[near, far], [end, on]].map(|[a, b]| [b[0] - a[0], b[1] - a[1]]);
            let along =
                (u[0] * v[0] + u[1] * v[1]) / (u[0].hypot(u[1]) * v[0].hypot(v[1])).max(1e-9);
            // They leave the crossing to opposite sides.
            if along < 0.6 {
                continue;
            }
            let both: Vec<Point> = p.way.iter().rev().chain(&q.way).copied().collect();
            let off = off_one(&both);
            if off < slip {
                let alike = alike(p.weight, q.weight);
                all.push(Pair { a, b, off, alike });
            }
        }
    }
    all.sort_by(|p, q| q.alike.cmp(&p.alike).then(p.off.total_cmp(&q.off)));
    let mut used = vec![false; ends.len()];
    all.retain(|p| {
        let free = !used[p.a] && !used[p.b];
        if free {
            (used[p.a], used[p.b]) = (true, true);
        }
        free
    });
    // An edge that goes on as a thin line to a size is two lines. An arrow that lies over an edge is heavier than its own line.
    let crossed = ends.len() == 4 && all.len() == 2 && all.iter().any(|p| p.alike);
    all.retain(|p| p.alike || crossed);
    all
}

/// `slip`: how far pixels may be from their line.
pub fn through(chains: Vec<Chain>, sight: &Sight, slip: f64) -> Vec<Chain> {
    let cap = sight.cap;
    let (bent, far) = ((BENT * cap).ceil() as usize, (FAR * cap) as usize);
    let is_bridge = |c: &Chain| (c.points.len() as f64) < BRIDGE * cap && !c.open[0] && !c.open[1];
    let of = crossings(&chains, is_bridge);
    let mut at: HashMap<usize, Vec<End>> = HashMap::new();
    for (chain, c) in chains.iter().enumerate() {
        if is_bridge(c) {
            continue;
        }
        let n = c.points.len();
        // Of a short piece less is left out, or nothing would be left to look at.
        let skip = bent.min(n / 4);
        for first in [true, false] {
            let end = if first {
                c.points.first()
            } else {
                c.points.last()
            };
            let Some(crossing) = end.and_then(|p| of.get(&place(*p))) else {
                continue;
            };
            let some = (skip..n.min(far)).map(|k| c.points[if first { k } else { n - 1 - k }]);
            let way: Vec<Point> = some.collect();
            let ([Some(a), Some(b)], false) =
                ([way.first(), way.last()], c.open[usize::from(!first)])
            else {
                continue;
            };
            if way.len() < 4 || distance(*a, *b) < 0.2 * cap {
                continue;
            }
            let weight = sight.weigh_line(*a, *b);
            let end = End {
                chain,
                first,
                way,
                weight,
            };
            at.entry(*crossing).or_default().push(end);
        }
    }
    // For each end the one that it goes on in.
    let mut next: HashMap<(usize, bool), (usize, bool)> = HashMap::new();
    for ends in at.values().filter(|e| (2..=8).contains(&e.len())) {
        for p in pairs(ends, slip) {
            let [a, b] = [p.a, p.b].map(|k| (ends[k].chain, ends[k].first));
            next.insert(a, b);
            next.insert(b, a);
        }
    }
    tied(chains, &next, bent)
}

/// Places on the straight way over a crossing, one for each pixel, so that no gap is left there.
fn bridged(points: &mut Vec<Point>, a: Point, b: Point) {
    let n = distance(a, b).round() as usize;
    points.extend((1..n).map(|i| [0, 1].map(|k| a[k] + (b[k] - a[k]) * i as f64 / n as f64)));
}

/// Puts the chains together that go on in each other. Of each of two such ends the bent part is left out.
fn tied(
    chains: Vec<Chain>,
    next: &HashMap<(usize, bool), (usize, bool)>,
    bent: usize,
) -> Vec<Chain> {
    let mut done = vec![false; chains.len()];
    let mut out = Vec::new();
    // First from the ends that go on in nothing, then the rings.
    let starts = (0..chains.len()).flat_map(|k| [(k, true), (k, false)]);
    let (free, bound): (Vec<_>, Vec<_>) = starts.partition(|e| !next.contains_key(e));
    for start in free.into_iter().chain(bound) {
        if done[start.0] {
            continue;
        }
        let mut points = Vec::new();
        let mut from = start;
        let mut open = [false, false];
        open[0] = chains[from.0].open[usize::from(!from.1)];
        loop {
            let (k, first) = from;
            done[k] = true;
            let c = &chains[k];
            let n = c.points.len();
            let skip = bent.min(n / 4);
            let head = if next.contains_key(&from) { skip } else { 0 };
            let tail = if next.contains_key(&(k, !first)) {
                skip
            } else {
                0
            };
            let some = head..n - tail;
            let some = some.map(|i| c.points[if first { i } else { n - 1 - i }]);
            let some: Vec<Point> = some.collect();
            if let (Some(a), Some(b)) = (points.last().copied(), some.first()) {
                bridged(&mut points, a, *b);
            }
            points.extend(some);
            open[1] = c.open[usize::from(first)];
            match next.get(&(k, !first)) {
                Some(on) if !done[on.0] => from = *on,
                _ => break,
            }
        }
        out.push(Chain { points, open });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::super::grey::Grey;
    use super::super::lines::{Found, Sight};
    use super::super::thin::thinned;

    /// Black where one of the shapes is, `thick` pixels wide.
    fn found(on: impl Fn(f64, f64) -> bool) -> Found {
        let (w, h) = (300, 300);
        let all = (0..h).flat_map(|y| (0..w).map(move |x| (x as f64, y as f64)));
        let g = all.map(|(x, y)| if on(x, y) { 0 } else { 255 }).collect();
        let pic = Grey { w, h, g };
        let ink = pic.ink(255, 3);
        let sight = Sight {
            pic: &pic,
            ink: &ink,
            paper: 255.0,
            cap: 24.0,
        };
        sight.lines_of(thinned(&ink, |_| true).chains()).unwrap()
    }

    /// The corner of a plate with a small round, and a leader that ends in the middle of it.
    #[test]
    fn a_leader_does_not_break_the_round_that_it_points_at() {
        let edge = |x: f64, y: f64| {
            let round = x > 200.0 && y > 200.0 && ((x - 200.0).hypot(y - 200.0) - 40.0).abs() < 2.0;
            let level = x > 40.0 && x <= 200.0 && (y - 240.0).abs() < 2.0;
            let upright = y > 40.0 && y <= 200.0 && (x - 240.0).abs() < 2.0;
            round || level || upright
        };
        let leader = |x: f64, y: f64| x > 228.0 && x < 290.0 && (y - x).abs() < 1.5;
        let all = found(|x, y| edge(x, y) || leader(x, y));
        assert_eq!(all.bows.len(), 1, "{:?} {:?}", all.bows, all.strokes);
        assert!(
            (all.bows[0].circle.radius - 40.0).abs() < 1.5,
            "{:?} {:?}",
            all.bows,
            all.strokes
        );
        assert!((all.bows[0].sweep - 1.57).abs() < 0.25);
        assert_eq!(all.strokes.len(), 3, "{:?}", all.strokes);
    }

    /// A thin line that begins where a thick one ends, in the same row, stays a line of its own.
    #[test]
    fn an_edge_does_not_go_on_as_a_thin_line() {
        let all = found(|x, y| {
            let thick = x > 100.0 && x < 260.0 && (y - 100.0).abs() < 3.0;
            let side = y > 100.0 && y < 260.0 && (x - 102.5).abs() < 3.0;
            let thin = x > 20.0 && x <= 100.0 && (y - 100.0).abs() < 1.0;
            thick || side || thin
        });
        assert_eq!(all.strokes.len(), 3, "{:?}", all.strokes);
    }
}
