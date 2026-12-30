//! Is something drawn beside a number, in the place of a sign, that nobody read (#301)? A Ø that is a filled shape, an S before a
//! drawn Ø or a circled letter behind a number changes what the number means, so it must not get lost without a word.
//! Provenance: original code; plane geometry. It knows no list of signs: it takes away what has another meaning, and the rest is a
//! doubt. What has another meaning: a long line and all that touches it (dimension lines, leaders, edges, frames), arrows, strokes
//! that all run one way (dashes, underlines, bars), what lies on a text or around one (balloons), and what the reader knows.

use super::arrows::{Arrows, line_of, round_of};
use super::bits::{Bit, bits_in, touch};
use super::filled;
use super::geometry::{Area, box_of, cross, minus, unit};
use super::ground::{Ground, Shape};
use super::near::Work;
use super::own_line::{Tip, goes_on, is_arrow, is_broken, is_leader};
use super::run::{Run, posts};
use super::sign::{Sign, sign_in};
use super::square;
use crate::Text;
use crate::shapes::{Point, distance};
use std::collections::HashSet;

/// All in heights of the letters. How far from its number a sign can end, and how large it can be.
const AWAY: f64 = 0.75;
const WIDE: f64 = 1.9;
const HIGH: f64 = 1.5;
/// A smaller thing is a speck.
const SPECK: f64 = 0.07;
/// So much of a slip has the width of a text, whose font is not always known.
const SLIP: f64 = 0.12;

/// A few bits that touch, or that stand above each other as the two pieces of a ±.
struct Heap {
    bits: Vec<usize>,
    area: Area,
}

impl Heap {
    fn wide(&self) -> f64 {
        self.area[2] - self.area[0]
    }

    fn high(&self) -> f64 {
        self.area[3] - self.area[1]
    }

    fn middle(&self) -> f64 {
        (self.area[1] + self.area[3]) / 2.0
    }

    fn with(mut self, other: Self) -> Self {
        self.bits.extend(other.bits);
        self.area = joined(self.area, other.area);
        self
    }
}

fn joined(a: Area, b: Area) -> Area {
    [
        a[0].min(b[0]),
        a[1].min(b[1]),
        a[2].max(b[2]),
        a[3].max(b[3]),
    ]
}

/// Those that stand above each other become one.
fn stacked(mut left: Vec<Heap>) -> Vec<Heap> {
    let mut out: Vec<Heap> = Vec::new();
    while let Some(mut heap) = left.pop() {
        while let Some(i) = left.iter().position(|o| gap(heap.area, o.area) < 0.0) {
            heap = heap.with(left.swap_remove(i));
        }
        out.push(heap);
    }
    out
}

/// The heaps of bits that touch.
fn touching(bits: &[Bit], em: f64, work: &Work) -> Vec<Heap> {
    let slip = 0.05 * em;
    let mut group: Vec<usize> = (0..bits.len()).collect();
    for i in 0..bits.len() {
        for k in 0..i {
            if group[i] != group[k] && touch(&bits[i], &bits[k], slip, work) {
                let (from, to) = (group[i], group[k]);
                group
                    .iter_mut()
                    .filter(|g| **g == from)
                    .for_each(|g| *g = to);
            }
        }
    }
    let mut out: Vec<Heap> = Vec::new();
    let mut at: Vec<Option<usize>> = vec![None; bits.len()];
    for (i, g) in group.into_iter().enumerate() {
        if let Some(h) = at[g] {
            out[h].bits.push(i);
            out[h].area = joined(out[h].area, bits[i].area);
        } else {
            at[g] = Some(out.len());
            out.push(Heap {
                bits: vec![i],
                area: bits[i].area,
            });
        }
    }
    out
}

/// Can it be a sign by its strokes? Those that all run one way are dashes, a line under a text or the bar of a fraction.
fn is_drawn(heap: &Heap, bits: &[Bit], em: f64) -> bool {
    let of = || heap.bits.iter().map(|i| &bits[*i]);
    if of().any(|b| b.filled) {
        return heap.wide().max(heap.high()) > SPECK * em;
    }
    let mut ways = of()
        .flat_map(|b| b.points.windows(2))
        .filter(|w| distance(w[0], w[1]) > 0.01 * em)
        .map(|w| unit(minus(w[1], w[0])));
    let Some(first) = ways.next() else {
        return false;
    };
    ways.any(|way| cross(first, way).abs() > 0.2) && heap.wide().max(heap.high()) > 0.15 * em
}

/// ' or " behind a number: one or two short strokes, about upright, at the head of the digits. A dash goes on in a line.
fn is_prime(heap: &Heap, bits: &[Bit], r: &Run) -> bool {
    let em = r.size;
    let [u0, v0, u1, v1] = heap.area;
    let is_steep = |i: &usize| {
        let a = bits[*i].area;
        !bits[*i].filled && a[2] - a[0] < 1.2 * (a[3] - a[1]).max(0.1 * em)
    };
    (0.12..=0.5).contains(&((v1 - v0) / em))
        && u1 - u0 < 0.5 * em
        && u0 > r.x1 - SLIP * em
        && v0 > r.y + 0.25 * em
        && v1 > r.y + 0.55 * em
        && heap.bits.iter().all(is_steep)
        && !(heap.bits.iter()).any(|i| goes_on(*i, &heap.bits, bits, em))
}

/// The boxes of the texts around a run, in its axes, each with whether it is one of its own.
fn texts_at(ground: &Ground, r: &Run, near: &[&(usize, Area)]) -> Vec<(Area, bool)> {
    let mut out = Vec::new();
    for (i, _) in near {
        let t: &Text = &ground.texts[*i];
        let [u, v] = r.local(t.at);
        let turned = t.along[0] * r.along[0] + t.along[1] * r.along[1] < 0.999;
        let mut put = |from: f64, to: f64, high: f64| {
            let area = if turned {
                let end = |s: f64, up: f64| {
                    let [x, y] = t.along;
                    r.local([t.at[0] + s * x + up * y, t.at[1] + s * y - up * x])
                };
                box_of(&[end(from, 0.0), end(to, 0.0), end(from, high), end(to, high)])
            } else {
                [u + from, v, u + to, v + high]
            };
            out.push((area, r.from.contains(i)));
        };
        if t.parts.is_empty() {
            put(0.0, t.width, 0.72 * t.height);
        }
        for p in &t.parts {
            put(p.from, p.to, 0.72 * p.height);
        }
    }
    out
}

/// How far apart two boxes are along the letters; below 0 they lie over each other.
fn gap(a: Area, b: Area) -> f64 {
    (a[0] - b[2]).max(b[0] - a[2])
}

/// Does it lie on a text, or around one?
fn is_on(heap: &Heap, text: Area, em: f64) -> bool {
    let a = heap.area;
    let high = a[3].min(text[3]) - a[1].max(text[1]);
    let middle = [(text[0] + text[2]) / 2.0, (text[1] + text[3]) / 2.0];
    let is_around = a[0] < middle[0] && a[2] > middle[0] && a[1] < middle[1] && a[3] > middle[1];
    is_around || (high > 0.0 && -gap(a, text) > (0.35 * heap.wide()).max(SLIP * em))
}

struct Beside<'a> {
    ground: &'a Ground,
    r: &'a Run,
    /// Where it begins and ends, with its square brackets.
    edges: [f64; 2],
    bits: Vec<Bit>,
    texts: Vec<(Area, bool)>,
}

impl Beside<'_> {
    /// Is it a sign that stands in the text of this run already, or a bracket?
    fn is_read(&self, heap: &Heap) -> bool {
        let (r, e) = (self.r, 0.02 * self.r.size);
        let of = |i: &usize| self.bits[*i].own;
        if heap
            .bits
            .iter()
            .all(|i| of(i).is_some_and(|s| self.ground.aside.contains(&s)))
        {
            return true;
        }
        let [u0, _, u1, _] = heap.area;
        let is_bracket = heap.high() > 0.7 * r.size && heap.wide() < 0.45 * heap.high();
        (is_bracket && r.bracket.is_some())
            || self.is_painted(heap)
            || matches!(sign_in(self.ground, r, u0 - e, u1 + e), Sign::Known(c) if r.text.contains(c))
    }

    /// Is it a filled shape that was read as a sign of this run?
    fn is_painted(&self, heap: &Heap) -> bool {
        let bits = || heap.bits.iter().map(|i| &self.bits[*i]);
        let shapes: Option<Vec<&[Point]>> = bits().map(|b| b.shape.as_deref()).collect();
        let sign = shapes.and_then(|all| filled::name(self.ground, &all, self.r.size));
        sign.is_some_and(|c| {
            let mut texts = self.r.from.iter().map(|t| &self.ground.texts[*t]);
            texts.any(|t| t.by_shape.contains(&c))
        })
    }

    /// Does it stand at this number, and at no other text more closely?
    fn is_here(&self, heap: &Heap, edges: [f64; 2]) -> bool {
        let em = self.r.size;
        let away = gap(heap.area, [edges[0], 0.0, edges[1], 0.0]);
        let on_line =
            |low: f64, high: f64| (low - 0.1 * em..high + 0.15 * em).contains(&heap.middle());
        let nearer = |(t, own): &(Area, bool)| {
            !own && on_line(t[1], t[3]) && gap(heap.area, *t).max(0.0) + 0.05 * em < away
        };
        // The upright stroke of its own bracket is no wall between two cells.
        let is_square = self.edges != [self.r.x0, self.r.x1];
        let own = if is_square { 0.1 + 0.05 * em } else { 0.0 };
        let between = if heap.area[2] < edges[0] {
            (heap.area[2], edges[0] - own)
        } else {
            (edges[1] + own, heap.area[0])
        };
        away < AWAY * em
            && !self.texts.iter().any(nearer)
            && (between.0 >= between.1
                || posts(self.ground, self.r, between.0, between.1).is_empty())
    }

    /// Is there a sign that nobody knows?
    fn is_unknown(&self, arrows: &Arrows) -> bool {
        let (r, em) = (self.r, self.r.size);
        let here = r.area(
            r.x0 - 3.0 * em,
            r.x1 + 3.0 * em,
            r.low - 3.0 * em,
            r.high + 3.0 * em,
        );
        let tips: Vec<Tip> = (arrows.tips.within(here).into_iter())
            .map(|i| &arrows.all[i])
            // A triangle without a line is no arrow for sure: it can be the sign of a slope.
            .filter(|a| line_of(self.ground, a).is_some() || round_of(self.ground, a).is_some())
            .map(|a| {
                let [tip, back] = [a.tip, minus(a.tip, a.way)].map(|p| r.local(p));
                (tip, minus(tip, back))
            })
            .collect();
        let mut all = touching(&self.bits, em, &self.ground.work);
        let is_small = |h: &Heap| h.wide() < WIDE * em && h.high() < HIGH * em;
        all.retain(|h| {
            is_small(h)
                && (r.low - 0.1 * em..r.high + 0.15 * em).contains(&h.middle())
                && !h.bits.iter().any(|i| self.bits[*i].long)
                && !is_arrow(&h.bits, &self.bits, &tips, em)
                && !is_leader(&h.bits, &self.bits, &tips, r)
                && !is_broken(&h.bits, &self.bits, &tips, r)
                && !self.texts.iter().any(|(t, _)| is_on(h, *t, em))
        });
        let mut all = stacked(all);
        all.retain(is_small);
        // From the number to both sides: what stands behind a sign that is read stands at the number too.
        let mut edges = self.edges;
        let away = |h: &Heap| gap(h.area, [edges[0], 0.0, edges[1], 0.0]);
        all.sort_by(|a, b| away(a).total_cmp(&away(b)));
        // A stroke alone is no sign, but it can be one side of a sign whose strokes do not quite meet.
        let mut alone: Vec<Heap> = Vec::new();
        for heap in all {
            if !self.is_here(&heap, edges) {
                continue;
            }
            if self.is_read(&heap) {
                edges = [edges[0].min(heap.area[0]), edges[1].max(heap.area[2])];
                continue;
            }
            if is_drawn(&heap, &self.bits, em) || is_prime(&heap, &self.bits, r) {
                return true;
            }
            let beside = |o: &Heap| gap(o.area, heap.area) < 0.15 * em;
            let Some(i) = alone.iter().position(beside) else {
                alone.push(heap);
                continue;
            };
            let both = alone.swap_remove(i).with(heap);
            if is_drawn(&both, &self.bits, em) || is_prime(&both, &self.bits, r) {
                return true;
            }
            alone.push(both);
        }
        false
    }
}

/// The texts of the page, by their number, that ask.
pub struct Unknown {
    /// Something is beside them that nobody knows.
    beside: HashSet<usize>,
    /// They stand in square brackets that are drawn, and no size was found whose second unit they are.
    in_square: HashSet<usize>,
}

impl Unknown {
    pub fn has(&self, r: &Run) -> bool {
        let is_in = |t: &usize| self.beside.contains(t) || self.in_square.contains(t);
        r.from.iter().any(is_in)
    }

    /// This run is the second unit of a size: that is what its square brackets say. One with a sign says more than that, and the
    /// sign can be missing at the first unit.
    pub fn is_second(&mut self, r: &Run) {
        if (r.text).starts_with(|c: char| c.is_ascii_digit() || matches!(c, '.' | ',')) {
            r.from.iter().for_each(|t| _ = self.in_square.remove(t));
        }
    }
}

pub fn unknown_beside(ground: &Ground, arrows: &Arrows, runs: &[Run]) -> Unknown {
    let texts: Vec<(usize, Area)> = (ground.texts.iter().enumerate())
        .map(|(i, t)| {
            let end = [0, 1].map(|k| t.at[k] + t.along[k] * t.width);
            (i, box_of(&[t.at, end]))
        })
        .collect();
    let mut places = super::near::Near::new(&ground.work);
    for (i, (_, area)) in texts.iter().enumerate() {
        places.add(i, *area);
    }
    let asked = || runs.iter().filter(|r| r.has_digit() && r.frame.is_none());
    let squares: Vec<_> = asked().map(|r| square::around(ground, r)).collect();
    let brackets: HashSet<Shape> = (squares.iter().flatten())
        .flat_map(|s| s.own.iter().copied())
        .collect();
    let mut out = Unknown {
        beside: HashSet::new(),
        in_square: HashSet::new(),
    };
    for (r, square) in asked().zip(&squares) {
        if square.is_some() {
            out.in_square.extend(r.from.iter().copied());
        }
        let em = r.size;
        let zone = r.area(
            r.x0 - 2.7 * em,
            r.x1 + 2.7 * em,
            r.low - 0.6 * em,
            r.high + 0.6 * em,
        );
        let Some(mut bits) = bits_in(ground, r, zone, WIDE.max(HIGH) * em) else {
            // So much is drawn here that nobody can tell what belongs to the number.
            out.beside.extend(r.from.iter().copied());
            continue;
        };
        // A bracket of any number is no sign: the number in it asks, if need be.
        bits.retain(|b| b.own.is_none_or(|s| !brackets.contains(&s)));
        if bits.iter().all(|b| b.long) {
            continue;
        }
        let near: Vec<&(usize, Area)> = (places.within(super::geometry::grown(zone, em)))
            .into_iter()
            .map(|i| &texts[i])
            .collect();
        let it = Beside {
            ground,
            r,
            edges: square.as_ref().map_or([r.x0, r.x1], |s| s.edges),
            bits,
            texts: texts_at(ground, r, &near),
        };
        if it.is_unknown(arrows) {
            out.beside.extend(r.from.iter().copied());
        }
    }
    out
}
