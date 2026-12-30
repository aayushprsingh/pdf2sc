//! The round lines of angles, also those that a file draws in short pieces, and which of them stands at which number.
//! Provenance: port of `web/page/read-arcs.js`, of `fansOf` in `web/page/read-lines.js` and of `angles`, `bent` and `off` in
//! `web/page/read-join.js`, of this repository. The circle through many points: Kasa's least squares, solved directly.

use super::arrows::{Arrow, Arrows};
use super::geometry::{around, cross, dot, minus, unit};
use super::ground::Ground;
use super::leaders::{Circle, circles_of};
use super::near::Near;
use super::run::Run;
use crate::shapes::{Point, distance};
use std::collections::{HashMap, HashSet};
use std::f64::consts::TAU;

/// Points: one piece ends where the next one begins.
const TOUCH: f64 = 0.05;
/// Points: places that are rounded to a grid of up to 0.12, and the curve between them.
const OFF: f64 = 0.15;
/// Points: an exact file is nearer to its circle, also with one curve for a quarter of it.
const ROUGH: f64 = 0.02;
/// Points, as for the ends of a length.
const SLIP: f64 = 0.6;

/// The round line of an angle with the arrows on it.
pub struct Fan {
    pub centre: Point,
    pub radius: f64,
    /// How far its farthest point is from the circle.
    off: f64,
    /// Where each part begins, and how far it goes, in radians.
    arcs: Vec<[f64; 2]>,
    tips: Vec<Point>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FanId {
    Drawn(usize),
    /// Of this item two arrows, whose round line is not drawn whole.
    Bent(usize, usize, usize),
}

/// A fan as the place of a number.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Turn {
    pub id: FanId,
    pub centre: Point,
    pub tips: [Point; 2],
}

struct Fit {
    centre: Point,
    radius: f64,
    off: f64,
}

fn fit(points: &[Point]) -> Option<Fit> {
    let n = points.len() as f64;
    let [mx, my] = [0, 1].map(|i| points.iter().map(|p| p[i]).sum::<f64>() / n);
    let [mut uu, mut vv, mut uv, mut uz, mut vz] = [0.0_f64; 5];
    for [x, y] in points {
        let (u, v) = (x - mx, y - my);
        let z = u * u + v * v;
        uu += u * u;
        vv += v * v;
        uv += u * v;
        uz += u * z;
        vz += v * z;
    }
    let d = 2.0 * (uu * vv - uv * uv);
    if d.is_nan() || d <= 1e-9 {
        return None;
    }
    let (a, b) = ((uz * vv - vz * uv) / d, (vz * uu - uz * uv) / d);
    let centre = [mx + a, my + b];
    let radius = (a * a + b * b + (uu + vv) / n).sqrt();
    let far = |p: &Point| (distance(*p, centre) - radius).abs();
    let off = points.iter().map(far).fold(0.0, f64::max);
    Some(Fit {
        centre,
        radius,
        off,
    })
}

/// One circle, or a chain of arcs that go on from piece to piece.
struct Chain {
    fit: Fit,
    sweep: f64,
    arcs: Vec<[f64; 2]>,
    ends: Vec<Point>,
}

/// The arcs that go on end to end, when all their points lie on one circle. `used`: the arcs in these chains.
fn chains(ground: &Ground, used: &mut HashSet<usize>) -> Vec<Chain> {
    let arcs = &ground.arcs;
    let open: Vec<usize> = (0..arcs.len()).filter(|i| arcs[*i].sweep < 6.2).collect();
    let mut starts = Near::new(&ground.work);
    for i in &open {
        starts.at(*i, arcs[*i].ends[0]);
    }
    // Both run the way of growing angles, so the next one bends to the same side.
    let mut next = HashMap::new();
    let mut before = HashSet::new();
    for i in &open {
        let a = &arcs[*i];
        let mut on = starts.within(around(a.ends[1], TOUCH));
        on.retain(|k| {
            let b = &arcs[*k];
            k != i && b.dash == a.dash && b.radius < 1.6 * a.radius && a.radius < 1.6 * b.radius
        });
        if let [b] = on[..]
            && before.insert(b)
        {
            next.insert(*i, b);
        }
    }
    let mut out = Vec::new();
    for first in open {
        if before.contains(&first) || !next.contains_key(&first) {
            continue;
        }
        let mut list = vec![first];
        while let Some(n) = next.get(&list[list.len() - 1]) {
            list.push(*n);
        }
        let start = arcs[first].ends[0];
        let end = arcs[list[list.len() - 1]].ends[1];
        let mut points = vec![start];
        for a in list.iter().map(|i| &arcs[*i]) {
            points.extend([a.at(a.from + 0.5 * a.sweep), a.ends[1]]);
        }
        let Some(mut fit) = fit(&points).filter(|f| f.off <= OFF) else {
            continue;
        };
        let turn = |e: Point| (e[1] - fit.centre[1]).atan2(e[0] - fit.centre[0]);
        let (p, q) = (turn(start), turn(end));
        let sweep = (q - p).rem_euclid(TAU);
        // A piece can show better how rough the places are.
        fit.off = list.iter().map(|i| arcs[*i].off).fold(fit.off, f64::max);
        used.extend(list);
        out.push(Chain {
            fit,
            sweep,
            arcs: vec![[p, sweep]],
            ends: vec![start, end],
        });
    }
    out
}

fn as_chain(ground: &Ground, c: Circle) -> Chain {
    let arcs: Vec<_> = c.arcs.iter().map(|i| &ground.arcs[*i]).collect();
    let off = arcs.iter().map(|a| a.off).fold(0.0, f64::max);
    Chain {
        fit: Fit {
            centre: c.centre,
            radius: c.radius,
            off,
        },
        sweep: c.sweep,
        arcs: arcs.iter().map(|a| [a.from, a.sweep]).collect(),
        ends: arcs.iter().flat_map(|a| a.ends).collect(),
    }
}

/// Round lines with two arrows or more on them.
pub fn fans_of(ground: &Ground, arrows: &Arrows) -> Vec<Fan> {
    let mut used = HashSet::new();
    let mut all = chains(ground, &mut used);
    let single = circles_of(ground, &used).into_iter();
    all.extend(single.map(|c| as_chain(ground, c)));
    let mut out = Vec::new();
    for c in all {
        let Fit {
            centre,
            radius,
            off,
        } = c.fit;
        if c.sweep > 6.2 || radius < 4.0 {
            continue;
        }
        let on = |a: &&Arrow| {
            (distance(a.tip, centre) - radius).abs() < 0.8
                && dot(a.way, unit(minus(a.tip, centre))).abs() < 0.35
                && c.ends.iter().any(|e| distance(*e, a.tip) < 12.0)
        };
        let tips: Vec<Point> = arrows.all.iter().filter(on).map(|a| a.tip).collect();
        if tips.len() >= 2 {
            out.push(Fan {
                centre,
                radius,
                off,
                arcs: c.arcs,
                tips,
            });
        }
    }
    out
}

/// The angle at `corner` between the sides to p and q, 0 to 180 degrees.
fn angle(corner: Point, [p, q]: [Point; 2]) -> f64 {
    let (a, b) = (minus(p, corner), minus(q, corner));
    cross(a, b).atan2(dot(a, b)).abs().to_degrees()
}

/// How far the angle between two tips, on either side, is from this value.
fn away(centre: Point, tips: [Point; 2], value: f64) -> f64 {
    let m = angle(centre, tips);
    (m - value).abs().min((360.0 - m - value).abs())
}

/// The two tips of a fan that make this angle, or its first two, and whether they fit it.
pub fn sides(fans: &[Fan], turn: &Turn, value: f64) -> ([Point; 2], bool) {
    let (tips, slip) = match turn.id {
        FanId::Drawn(i) => (&fans[i].tips[..], slip_of(&fans[i])),
        FanId::Bent(..) => (&turn.tips[..], 0.6),
    };
    let mut best = (f64::INFINITY, turn.tips);
    for (i, a) in tips.iter().enumerate() {
        for b in &tips[i + 1..] {
            let off = away(turn.centre, [*a, *b], value);
            if off < best.0 {
                best = (off, [*a, *b]);
            }
        }
    }
    (best.1, best.0 < slip)
}

/// How far an angle may be off, in degrees. Only a file whose own arc shows that its places are rounded gets more.
fn slip_of(fan: &Fan) -> f64 {
    if fan.off > ROUGH {
        (SLIP / fan.radius).to_degrees().max(0.6)
    } else {
        0.6
    }
}

/// Is the round line drawn in the direction in which this point lies?
fn covers(fan: &Fan, [x, y]: Point) -> bool {
    let at = (y - fan.centre[1]).atan2(x - fan.centre[0]);
    fan.arcs.iter().any(|a| (at - a[0]).rem_euclid(TAU) < a[1])
}

/// Two arrows on a round line that is not drawn whole: its middle is where the lines across the arrows meet.
fn bent(a: &Arrow, b: &Arrow) -> Option<(Point, f64)> {
    let [u, v] = [a, b].map(|x| [-x.way[1], x.way[0]]);
    let turn = cross(u, v);
    if turn.abs() < 0.02 {
        return None;
    }
    let s = cross(minus(b.tip, a.tip), v) / turn;
    let centre = [a.tip[0] + u[0] * s, a.tip[1] + u[1] * s];
    let (ra, rb) = (distance(centre, a.tip), distance(centre, b.tip));
    // An arrow is a straight piece on the round line, so its way is off by up to half of its own turn.
    (ra > 4.0 && (ra - rb).abs() < 0.04 * ra + 0.5).then_some((centre, (ra + rb) / 2.0))
}

/// Where the angle of this item can stand, and how well it stands there.
pub fn places(
    item: usize,
    r: &Run,
    value: Option<f64>,
    fans: &[Fan],
    arrows: &Arrows,
) -> Vec<(Turn, f64)> {
    let (c, em) = (r.middle(), r.size);
    let mut out = Vec::new();
    // Of a long text, 30° +1° -2°, the middle can be far from the line at which its first number stands (#301).
    let level = (r.low + r.high) / 2.0;
    let ends = [r.x0 + 1.5 * em, r.x1 - 1.5 * em].map(|u| r.corner(u, level));
    let is_long = r.x1 - r.x0 > 3.0 * em;
    for (i, fan) in fans.iter().enumerate() {
        let off = |p: Point| (distance(p, fan.centre) - fan.radius).abs();
        let mut far = off(c);
        if is_long && far >= 3.0 * em {
            far = ends.into_iter().map(off).fold(far, f64::min);
        }
        let near = fan.tips.iter().map(|t| distance(*t, c));
        let nearest = near.fold(f64::INFINITY, f64::min);
        if far < 3.0 * em && (nearest < (6.0 * em).max(1.2 * fan.radius) || covers(fan, c)) {
            let turn = Turn {
                id: FanId::Drawn(i),
                centre: fan.centre,
                tips: [fan.tips[0], fan.tips[1]],
            };
            out.push((turn, far / em / 2.0));
        }
    }
    // Without a whole round line only two arrows that make this very angle count.
    let Some(value) = value.filter(|v| *v != 0.0) else {
        return out;
    };
    let close = arrows.all.iter().enumerate();
    let close: Vec<_> = close
        .filter(|(_, a)| distance(a.tip, c) < 14.0 * em)
        .take(40)
        .collect();
    for (n, (i, a)) in close.iter().enumerate() {
        for (k, b) in &close[n + 1..] {
            let Some((centre, radius)) = bent(a, b) else {
                continue;
            };
            let far = (distance(c, centre) - radius).abs();
            let tips = [a.tip, b.tip];
            if far < 3.0 * em && away(centre, tips, value) < (0.03 * value).max(1.5) {
                let id = FanId::Bent(item, *i, *k);
                out.push((Turn { id, centre, tips }, 1.0 + far / em / 2.0));
            }
        }
    }
    out
}
