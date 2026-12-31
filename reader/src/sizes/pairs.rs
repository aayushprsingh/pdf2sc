//! Pairs of arrows on one line: the places where a length can stand.
//! Provenance: port of `drawn` and `pairsOf` in `web/page/read-lines.js`, of this repository.

use super::arrows::{Arrow, Arrows, touched};
use super::geometry::{Area, along, back, box_of, cross, dot, grown, minus};
use super::ground::Ground;
use super::run::Run;
use crate::shapes::{Point, distance};
use std::collections::{HashMap, HashSet};

/// Points: two arrows that are nearer stand at one place, as between two sizes of a chain.
pub const APART: f64 = 0.8;
/// Points: the same for two arrows of which none has another partner. A bar of 0.2 mm is as thin on its sheet (#78).
const NARROW: f64 = 0.2;

#[derive(Clone, Debug)]
pub struct Pair {
    pub p: Point,
    pub q: Point,
    pub way: Point,
    pub long: f64,
    /// The line runs between the arrows. Else they point at each other from both sides of a narrow place.
    pub inside: bool,
    /// The middle of the gap that the line has for its number, and the runs that stand there.
    pub gap: Option<Point>,
    pub texts: Vec<usize>,
    /// How far the line goes on to both sides, and whether the next arrow of a chain stops it there.
    pub from: f64,
    pub to: f64,
    pub shut: [bool; 2],
    pub of: [usize; 2],
    /// A narrow place that is no other way to see other arrows: without a number it is told (bare.rs).
    pub alone: bool,
    /// It only looks like a place for a number (none.rs).
    pub none: bool,
    /// The circle that has this line as its diameter.
    pub circle: Option<usize>,
    /// Other places that share an arrow with this one.
    pub not: Vec<usize>,
    pub beside: Vec<usize>,
}

/// The parts of the straight line through p along `way` that are drawn, as [from, to] measured from p.
pub fn drawn(ground: &Ground, p: Point, way: Point, from: f64, to: f64) -> Vec<[f64; 2]> {
    let area = grown(box_of(&[along(p, way, from), along(p, way, to)]), 0.5);
    let mut parts: Vec<[f64; 2]> = ground
        .lines_in(area)
        .into_iter()
        .filter_map(|(_, line)| {
            let [a, b] = line.map(|e| minus(e, p));
            if cross(way, a).abs() > 0.5 || cross(way, b).abs() > 0.5 {
                return None;
            }
            let (s, t) = (dot(way, a), dot(way, b));
            Some([s.min(t), s.max(t)])
        })
        .filter(|s| s[1] - s[0] > 0.3)
        .collect();
    parts.sort_by(|a, b| a[0].total_cmp(&b[0]));
    let mut merged: Vec<[f64; 2]> = Vec::new();
    for s in parts {
        match merged.last_mut() {
            Some(last) if s[0] < last[1] + 0.8 => last[1] = last[1].max(s[1]),
            _ => merged.push(s),
        }
    }
    merged
}

/// A line with an arrow at both ends and a gap in which no text stands. `gap`: from where to where it goes, measured from p.
pub struct Open {
    pub p: Point,
    pub way: Point,
    pub long: f64,
    pub gap: [f64; 2],
    pub of: [usize; 2],
}

struct Finder<'a> {
    ground: &'a Ground,
    arrows: &'a Arrows,
    runs: &'a [Run],
    pairs: Vec<Pair>,
    open: Vec<Open>,
    used: HashSet<usize>,
}

impl Finder<'_> {
    fn arrow(&self, i: usize) -> &Arrow {
        &self.arrows.all[i]
    }

    fn between(&self, a: Point, b: Point) -> Vec<usize> {
        let area: Area = grown(box_of(&[a, b]), 1.0);
        self.arrows.tips.within(area)
    }

    /// Does a tip that is `d` away lie on the line along `way`? The way of an arrow on a picture is that of its own short piece of line.
    fn is_on(&self, way: Point, d: Point) -> bool {
        let steep = if self.ground.pictured { 0.03 } else { 0.0 };
        cross(way, d).abs() < (steep * dot(d, way).abs()).clamp(0.7, 1.5)
    }

    /// The arrows that point against this one on its line, the nearest first; `side`: over its tip or behind it.
    fn partners(&self, i: usize, side: f64, [least, most]: [f64; 2]) -> Vec<(usize, f64)> {
        let a = self.arrow(i);
        let end = along(a.tip, a.way, side * most);
        let mut out: Vec<(usize, f64)> = self
            .between(a.tip, end)
            .into_iter()
            .filter(|k| *k != i && dot(a.way, self.arrow(*k).way) < -0.995)
            .map(|k| (k, minus(self.arrow(k).tip, a.tip)))
            .filter(|(_, d)| self.is_on(a.way, *d))
            .map(|(k, d)| (k, dot(d, a.way) * side))
            .filter(|(_, s)| *s > least)
            .collect();
        out.sort_by(|x, y| x.1.total_cmp(&y.1));
        out
    }

    /// How far a line runs on from `at`, and whether the next arrow of a chain stops it. The line can also end at the back of
    /// that arrow.
    fn reach(&self, at: Point, way: Point, far: f64) -> (f64, bool) {
        let end = along(at, way, far + 42.0);
        let stop = self
            .between(at, end)
            .into_iter()
            .map(|k| self.arrow(k))
            .filter(|b| dot(b.way, way).abs() > 0.995)
            .filter(|b| self.is_on(way, minus(b.tip, at)))
            .map(|b| (dot(minus(b.tip, at), way), b.long))
            .filter(|(s, long)| *s > 0.8 && *s < far + long + 1.6)
            .map(|(s, _)| s)
            .min_by(f64::total_cmp);
        (stop.map_or(far, |s| far.min(s)), stop.is_some())
    }

    fn texts_at(&self, p: Point) -> Vec<usize> {
        let runs = self.runs.iter().enumerate();
        runs.filter(|(_, r)| {
            let [x, y] = r.local(p);
            x > r.x0 - r.size
                && x < r.x1 + r.size
                && y > r.low - 0.6 * r.size
                && y < r.high + 0.6 * r.size
        })
        .map(|(i, _)| i)
        .collect()
    }

    /// The place between two arrows with a line from one to the other, whole or with one gap for the number.
    fn inside(&mut self, i: usize) {
        let a = *self.arrow(i);
        let way = back(a.way);
        for (k, s) in self.partners(i, -1.0, [APART, 3000.0]).into_iter().take(12) {
            if self.used.contains(&k) {
                continue;
            }
            let b = *self.arrow(k);
            let mut parts = drawn(self.ground, a.tip, way, 0.0, s);
            parts
                .iter_mut()
                .for_each(|p| *p = [p[0].max(0.0), p[1].min(s)]);
            parts.retain(|p| p[1] > p[0]);
            let mut gaps = Vec::new();
            let mut at: f64 = 0.0;
            for [x, y] in parts.iter().copied().chain([[s, s]]) {
                if x - at > a.long.max(b.long) + 1.0 {
                    gaps.push([at, x]);
                }
                at = at.max(y);
            }
            if parts.is_empty() || gaps.len() > 1 {
                continue;
            }
            let hole = gaps.first().copied();
            let gap = hole.map(|[x, y]| along(a.tip, way, (x + y) / 2.0));
            let texts = gap.map_or(Vec::new(), |g| self.texts_at(g));
            if let Some(gap) = hole.filter(|_| texts.is_empty()) {
                let is_known = |o: &Open| o.of.contains(&i) || o.of.contains(&k);
                if !self.open.iter().any(is_known) {
                    self.open.push(Open {
                        p: a.tip,
                        way,
                        long: s,
                        gap,
                        of: [i, k],
                    });
                }
                continue;
            }
            // The line can go on beyond its arrows, to a number that stands outside. In a place that is shorter than its
            // arrows, as a small hole, their other ends stick out, and the line goes on from there.
            let (low, high) = ((s - b.long + 0.8).min(0.0), s.max(a.long - 0.8));
            let over = drawn(self.ground, a.tip, way, -200.0, s + 200.0)
                .into_iter()
                .filter(|[x, y]| {
                    *x < high + if high > s { 1.6 } else { 0.0 }
                        && *y > low - if low < 0.0 { 1.6 } else { 0.0 }
                })
                .fold([0.0_f64, s], |o, p| [o[0].min(p[0]), o[1].max(p[1])]);
            self.used.extend([i, k]);
            let (from, before) = self.reach(a.tip, a.way, (-over[0]).max(0.0));
            let (to, after) = self.reach(b.tip, way, (over[1] - s).max(0.0));
            self.pairs.push(Pair {
                p: a.tip,
                q: b.tip,
                way,
                long: s,
                inside: true,
                gap,
                texts,
                from: -from,
                to: s + to,
                shut: [before, after],
                of: [i, k],
                alone: false,
                none: false,
                circle: None,
                not: Vec::new(),
                beside: Vec::new(),
            });
            break;
        }
    }

    /// No other arrow stands inside of a narrow place: beyond one, a different size begins.
    fn is_free(&self, i: usize, s: f64) -> bool {
        let a = self.arrow(i);
        let all = self.between(a.tip, along(a.tip, a.way, s)).into_iter();
        !all.map(|k| minus(self.arrow(k).tip, a.tip)).any(|d| {
            let on = dot(d, a.way);
            self.is_on(a.way, d) && on > 0.8 && on < s - 0.8
        })
    }

    /// The end of the piece of line that an arrow has behind it.
    fn tail(&self, a: &Arrow) -> Option<f64> {
        drawn(self.ground, a.tip, back(a.way), -1.0, 400.0)
            .into_iter()
            .find(|[u, v]| *u < a.long + 1.5 && *v > a.long + 1.0)
            .map(|p| p[1])
    }

    /// Two arrows that point at each other, each with its own piece of line and something to touch at its tip.
    fn outside(&self, i: usize, (k, s): (usize, f64)) -> Option<Pair> {
        let (a, b) = (self.arrow(i), self.arrow(k));
        let (ta, tb) = (self.tail(a)?, self.tail(b)?);
        if !touched(self.ground, a, None) || !touched(self.ground, b, None) {
            return None;
        }
        let (from, before) = self.reach(a.tip, back(a.way), ta);
        let (to, after) = self.reach(b.tip, a.way, tb);
        Some(Pair {
            p: a.tip,
            q: b.tip,
            way: a.way,
            long: s,
            inside: false,
            gap: None,
            texts: Vec::new(),
            from: -from,
            to: s + to,
            shut: [before, after],
            of: [i, k],
            alone: self.is_free(i, s) && !(self.used.contains(&i) && self.used.contains(&k)),
            none: false,
            circle: None,
            not: Vec::new(),
            beside: Vec::new(),
        })
    }

    fn has(&self, p: Point, q: Point, all: bool) -> bool {
        let at = |a: Point, b: Point| distance(a, b) < 1.0;
        self.pairs.iter().any(|d| {
            (all || d.inside) && ((at(d.p, p) && at(d.q, q)) || (at(d.p, q) && at(d.q, p)))
        })
    }

    /// Two narrow places side by side: a number between the inner arrows can belong to them, or to one of the narrow places.
    /// Both ways are kept (`not`), and the scale decides. In a chain whose line is not broken, two sizes side by side share an
    /// arrow (`beside`).
    fn shared(&mut self) -> HashSet<usize> {
        let mut either: HashMap<usize, usize> = HashMap::new();
        for i in 0..self.pairs.len() {
            let d = self.pairs[i].clone();
            let on = d.gap.is_some() || d.from < -1.0 || d.to > d.long + 1.0;
            for a in d.of {
                if self.arrow(a).slash {
                    continue;
                }
                let next = self.partners(a, 1.0, [APART, 1500.0]).into_iter();
                let Some(next) = next.into_iter().find(|(b, _)| !self.arrow(*b).slash) else {
                    continue;
                };
                let (tip, other_tip) = (self.arrow(a).tip, self.arrow(next.0).tip);
                if !self.is_free(a, next.1) || self.has(tip, other_tip, d.gap.is_none()) {
                    continue;
                }
                let is_new = !either.contains_key(&a) && !either.contains_key(&next.0);
                // Arrows that both have a line of their own stand between two separate sizes, unless that line goes on. A
                // number that stands right there can still be the one of the place between them.
                if !on && self.used.contains(&next.0) {
                    if let Some(between) = is_new.then(|| self.outside(a, next)).flatten() {
                        let shares = |o: &Pair| o.of.contains(&a) || o.of.contains(&next.0);
                        let beside = (0..self.pairs.len()).filter(|o| shares(&self.pairs[*o]));
                        self.pairs.push(Pair {
                            from: 0.0,
                            to: next.1,
                            shut: [true, true],
                            alone: false,
                            beside: beside.collect(),
                            ..between
                        });
                    }
                    continue;
                }
                let other = match either.get(&a) {
                    Some(o) => *o,
                    None => {
                        let new = is_new.then(|| self.outside(a, next)).flatten();
                        let Some(new) = new else { continue };
                        self.pairs.push(new);
                        self.pairs.len() - 1
                    }
                };
                either.insert(a, other);
                either.insert(next.0, other);
                if d.gap.is_some() {
                    self.pairs[other].not.push(i);
                    self.pairs[i].not.push(other);
                } else {
                    self.pairs[other].beside.push(i);
                    self.pairs[i].beside.push(other);
                }
            }
        }
        either.into_keys().collect()
    }
}

pub struct Found {
    pub pairs: Vec<Pair>,
    pub open: Vec<Open>,
    /// The arrows that stand in no pair.
    pub left: Vec<usize>,
}

pub fn pairs_of(ground: &Ground, arrows: &Arrows, runs: &[Run]) -> Found {
    let mut finder = Finder {
        ground,
        arrows,
        runs,
        pairs: Vec::new(),
        open: Vec::new(),
        used: HashSet::new(),
    };
    for i in 0..arrows.all.len() {
        if !finder.used.contains(&i) {
            finder.inside(i);
        }
    }
    let either = finder.shared();
    for i in 0..arrows.all.len() {
        if finder.used.contains(&i) || either.contains(&i) || arrows.all[i].slash {
            continue;
        }
        // The other arrow can also be the end of the next dimension in a chain.
        let mut all = finder.partners(i, 1.0, [NARROW, 1500.0]);
        all.retain(|(b, _)| !arrows.all[*b].slash);
        let free = all.iter().find(|(b, _)| !finder.used.contains(b));
        let Some(next) = free.or(all.first()).copied() else {
            continue;
        };
        if let Some(pair) = finder.outside(i, next) {
            finder.used.extend([i, next.0]);
            finder.pairs.push(pair);
        }
    }
    let left = (0..arrows.all.len()).filter(|i| !finder.used.contains(i) && !either.contains(i));
    let left = left.collect();
    Found {
        pairs: finder.pairs,
        open: finder.open,
        left,
    }
}
