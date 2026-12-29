//! Finds the arrow heads on the lines of a picture: along each line it is measured how far the ink reaches to both sides; where that
//! grows evenly and then ends at once, there is an arrow, filled or open.
//! Provenance: port of `web/page/scan-arrows.js`, of this repository. Common practice of measuring a profile.

use super::blunt::{Blunt, blunt};
use super::fit::{dot, minus};
use super::grey::Ink;
use super::lines::{Bow, Stroke};
use super::profile::{Profile, Ramp, profile, ramp};
use crate::shapes::{Point, distance};
use std::f64::consts::TAU;

#[derive(Clone, Debug)]
pub struct Arrow {
    pub tip: Point,
    /// Out of the arrow over its tip.
    pub way: Point,
    pub long: f64,
    pub wide: f64,
    /// How thick its line is.
    line: f64,
    /// It ends at a line that crosses there.
    stop: bool,
    fit: f64,
    /// Where it stands along its line.
    s: f64,
}

/// The part of a heap of thicknesses that only grows, or only falls: without the edge of a line that crosses there, and without the
/// rounded back of the arrow. `back`: so many times longer than its back an arrow is at least.
fn growing(list: &[f64], heap: [usize; 2], tall: f64, back: f64) -> [usize; 2] {
    let at = |k: usize| list.get(k).map_or(0.0, |v| v.abs());
    let [mut i, mut j] = heap;
    if i > 0 && at(i - 1) >= tall {
        while i < j && at(i) > at(i + 1) {
            i += 1;
        }
    }
    if at(j + 1) >= tall {
        while j > i && at(j) > at(j - 1) {
            j -= 1;
        }
    }
    let mut top = i;
    for k in i..=j {
        if at(k) > at(top) {
            top = k;
        }
    }
    let (left, right) = ((top - i) as f64, (j - top) as f64);
    if left > back * right {
        [i, top]
    } else if right > back * left {
        [top, j]
    } else {
        [i, j]
    }
}

struct Look<'a> {
    p: &'a Profile,
    cap: f64,
    /// How thick the line is where no arrow is.
    plain: f64,
    /// The middles of the lines that cross it.
    crossings: Vec<f64>,
    found: Vec<Arrow>,
}

impl Look<'_> {
    /// `front`: where the tip is, for a filled one.
    fn keep(&mut self, r: &Ramp, back: usize, front: Option<usize>, most: f64) {
        let (cap, back) = (self.cap, back as f64);
        let mut zero = r.zero;
        if let Some(front) = front {
            let at = front as f64;
            // A blunt tip ends where its ink does, or at the line that it touches.
            let touched = self.crossings.iter().copied().find(|c| {
                front as f64 != back && (c - at).abs() < cap && (c - at) * (r.zero - at) > 0.0
            });
            let blunt = (r.zero - at).abs() > 0.3 * cap
                && self.p.out[front].abs() > self.plain + 0.16 * cap;
            if let Some(c) = touched {
                zero = c;
            } else if blunt {
                zero = at + (r.zero - at).signum() * 0.1 * cap;
            }
        }
        let size = (back - zero).abs();
        if size < 0.35 * cap || size > 3.4 * cap || (most > 1.02 * cap && size < 0.75 * most) {
            return;
        }
        // The tip stands at the middle of the line that it touches.
        let near = self.crossings.iter().copied();
        let near = near.filter(|c| (c - zero).abs() < 0.36 * cap);
        let stop = near.min_by(|a, b| (a - zero).abs().total_cmp(&(b - zero).abs()));
        let s = stop.unwrap_or(zero) - self.p.over;
        let way = self.p.way;
        self.found.push(Arrow {
            tip: [0, 1].map(|k| self.p.a[k] + way[k] * s),
            way: if r.slope > 0.0 { way.map(|v| -v) } else { way },
            long: size,
            wide: most,
            line: self.plain,
            stop: stop.is_some(),
            fit: r.fit,
            s,
        });
    }

    fn grows(&mut self, heap: [usize; 2], tall: f64, back: f64) -> bool {
        let cap = self.cap;
        let [i, j] = growing(&self.p.out, heap, tall, back);
        let n = (j - i + 1) as f64;
        if n < 0.22 * cap || n > 3.2 * cap {
            return false;
        }
        let most = self.p.out[i..=j]
            .iter()
            .fold(0.0_f64, |m, v| m.max(v.abs()));
        if most < (self.plain + 2.0).max(0.16 * cap) || most > 1.5 * cap {
            return false;
        }
        let before = self.found.len();
        // It must rise or fall, and lie near to a straight line.
        if let Some(r) = ramp(&self.p.out, i, j)
            && r.fit > 0.6
            && (0.1..1.6).contains(&r.slope.abs())
        {
            let (back, front) = if r.slope > 0.0 { (j, i) } else { (i, j) };
            self.keep(&r, back, Some(front), most);
        }
        self.found.len() > before
    }

    /// From a place on the line two strokes go apart evenly, and end together.
    fn open(&mut self) {
        let (cap, plain) = (self.cap, self.plain);
        let wide = &self.p.wide;
        let mut i = 0;
        while i < wide.len() {
            if wide[i] <= plain + 1.5 {
                i += 1;
                continue;
            }
            let more = wide[i..].iter().take_while(|v| **v > plain + 1.5).count();
            let j = i + more - 1;
            let n = more as f64;
            if n > 0.3 * cap
                && n < 2.0 * cap
                && let Some(r) = ramp(wide, i, j)
            {
                let most = wide[i..=j].iter().copied().fold(0.0, f64::max);
                if r.fit > 0.93 && most > 0.24 * cap && (0.15..1.3).contains(&r.slope.abs()) {
                    self.keep(&r, if r.slope > 0.0 { j } else { i }, None, most);
                }
            }
            i = j + 1;
        }
    }
}

fn of_blunt(p: &Profile, b: &Blunt, line: f64) -> Arrow {
    let tip = (b.at[0] + b.at[1]) as f64 / 2.0;
    let s = tip - p.over;
    let sign = if (b.back as f64) < tip { 1.0 } else { -1.0 };
    Arrow {
        tip: [0, 1].map(|k| p.a[k] + p.way[k] * s),
        way: p.way.map(|v| v * sign),
        long: (tip - b.back as f64).abs(),
        wide: b.wide,
        line,
        stop: true,
        fit: 0.0,
        s,
    }
}

/// The arrows of one line.
fn on_line(ink: &Ink, ends: [Point; 2], cap: f64) -> Vec<Arrow> {
    let p = profile(ink, ends, (0.3 * cap).round(), 1.65 * cap);
    let mut thin: Vec<f64> = p.out.iter().map(|v| v.abs()).collect();
    thin.retain(|v| *v > 0.0 && *v < 0.5 * cap);
    thin.sort_by(f64::total_cmp);
    let plain = thin.get(thin.len() / 5).copied().unwrap_or(1.0);
    let tall = 1.6 * cap;
    let (mut crossings, mut heaps) = (Vec::new(), Vec::new());
    let (mut run, mut high): (Option<usize>, Option<usize>) = (None, None);
    for i in 0..=p.out.len() {
        let own = p.out.get(i).copied().unwrap_or(0.0);
        let v = own.abs();
        if v >= tall {
            high.get_or_insert(i);
        } else if let Some(from) = high.take() {
            crossings.push((from + i - 1) as f64 / 2.0);
        }
        let one_side = own < 0.0 && v >= plain + 0.25 * cap;
        if v > plain + (0.06 * cap).max(1.5) && v < tall && !one_side {
            run.get_or_insert(i);
        } else if let Some(from) = run.take() {
            heaps.push([from, i - 1]);
        }
    }
    let mut look = Look {
        p: &p,
        cap,
        plain,
        crossings,
        found: Vec::new(),
    };
    // A small print makes the rounded back nearly half as long as the arrow: that is tried when nothing else is found.
    for heap in heaps {
        if !look.grows(heap, tall, 2.5) {
            look.grows(heap, tall, 1.9);
        }
    }
    look.found.retain(|a| a.ends(ink, cap));
    // Where the two strokes of an open one meet there is as much ink as in a small filled one.
    let filled = look.found.len();
    look.open();
    look.found.retain(|a| a.ends(ink, cap));
    let of_open = look.found.split_off(filled);
    let mut all = look.found;
    let is_new = |o: &Arrow| all.iter().all(|a| (a.s - o.s).abs() > 0.5 * cap);
    let new: Vec<Arrow> = of_open.into_iter().filter(is_new).collect();
    all.extend(new);
    let blunt = blunt(&p.out, plain, tall, cap).into_iter();
    let blunt: Vec<Arrow> = blunt
        .map(|b| of_blunt(&p, &b, plain))
        .filter(|a| all.iter().all(|o| (o.s - a.s).abs() > 0.5 * cap) && a.ends(ink, cap))
        .collect();
    all.extend(blunt);
    // Of two at one tip the better one stays.
    let better = |a: &Arrow, o: &Arrow| {
        (o.s - a.s).abs() < 0.2 * cap
            && dot(o.way, a.way) > 0.0
            && (o.fit > a.fit || (o.fit == a.fit && o.s < a.s))
    };
    let best = all.iter().filter(|a| !all.iter().any(|o| better(a, o)));
    best.cloned().collect()
}

/// The arrows of all lines. A tip near to a circle is put on it; a line that ends short of its tip is drawn up to it.
pub fn arrows_on(ink: &Ink, lines: &mut [Stroke], bows: &[Bow], cap: f64) -> Vec<Arrow> {
    let mut out: Vec<Arrow> = Vec::new();
    for line in lines {
        if line.long() < 0.6 * cap {
            continue;
        }
        for mut a in on_line(ink, [line.a, line.b], cap) {
            let off = |c: &Bow| distance(a.tip, c.circle.centre) - c.circle.radius;
            let near = bows.iter().filter(|c| off(c).abs() < 0.4 * cap && !a.stop);
            if let Some(c) = near.min_by(|p, q| off(p).abs().total_cmp(&off(q).abs())) {
                let out = minus(a.tip, c.circle.centre);
                let along = dot(out, a.way) / out[0].hypot(out[1]).max(1e-9);
                let by = off(c) / along;
                if along.abs() > 0.6 {
                    a.tip = [0, 1].map(|k| a.tip[k] - a.way[k] * by);
                }
            }
            let twin = |o: &Arrow| distance(o.tip, a.tip) < 0.25 * cap && dot(o.way, a.way) > 0.9;
            if out.iter().any(twin) {
                continue;
            }
            let long = line.long();
            if distance(line.a, a.tip) < 0.7 * cap && distance(line.b, a.tip) > long - 0.7 * cap {
                line.a = a.tip;
            } else if distance(line.b, a.tip) < 0.7 * cap
                && distance(line.a, a.tip) > long - 0.7 * cap
            {
                line.b = a.tip;
            }
            out.push(a);
        }
    }
    out
}

/// Beside a black arrow the ink of a pale line is lost: a line that ends right behind an arrow, and points along it, goes to its tip. The
/// stroke within the arrow goes then.
pub fn reached(lines: &mut Vec<Stroke>, arrows: &[Arrow], cap: f64) {
    for a in arrows {
        // How far a place is behind the tip, and how far beside the arrow.
        let from = |p: Point| {
            let [x, y] = minus(a.tip, p);
            let side = x * a.way[1] - y * a.way[0];
            (dot([x, y], a.way), side.abs())
        };
        let inside = |l: &Stroke| {
            [l.a, l.b].map(from).iter().all(|(back, side)| {
                (-0.2 * cap..a.long + 0.2 * cap).contains(back) && *side < 0.12 * cap
            })
        };
        let behind = |l: &Stroke| {
            let (p, q) = (from(l.a), from(l.b));
            let near = p.0.min(q.0);
            let gap = near - a.long;
            (-0.3 * cap..0.4 * cap).contains(&gap)
                && p.0.max(q.0) - near > 0.6 * cap
                && p.1.max(q.1) < 0.12 * cap + 0.05 * p.0.max(q.0)
                && p.1.min(q.1) < 0.12 * cap
        };
        let Some(own) = lines.iter().position(inside) else {
            continue;
        };
        let Some(line) = lines.iter_mut().find(|l| behind(l)) else {
            continue;
        };
        if from(line.a).0 < from(line.b).0 {
            line.a = a.tip;
        } else {
            line.b = a.tip;
        }
        lines.remove(own);
    }
}

/// The arrows at the ends of arcs: the round lines of angles. Near its end an arc is as good as straight.
pub fn arrows_on_bows(ink: &Ink, bows: &mut [Bow], cap: f64) -> Vec<Arrow> {
    let mut out = Vec::new();
    for c in bows {
        let r = c.circle.radius;
        if c.is_whole() || r < 1.2 * cap || c.sweep * r < 1.6 * cap {
            continue;
        }
        let back = (c.sweep / 2.0).min(1.5 * cap / r);
        let (from, to) = (c.from, c.from + c.sweep);
        for (end, sign) in [(from, 1.0), (to, -1.0)] {
            let line = [c.circle.at(end), c.circle.at(end + sign * back)];
            let long = distance(line[0], line[1]);
            let away = minus(line[0], line[1]);
            let all = on_line(ink, line, cap).into_iter();
            let mine = all.filter(|a| a.s < 0.6 * cap && dot(a.way, away) / long > 0.9);
            let Some(mut a) = mine.max_by(|p, q| p.fit.total_cmp(&q.fit)) else {
                continue;
            };
            // The arc goes exactly to its tips.
            let angle = c.circle.angle(a.tip);
            let near = angle + TAU * ((end - angle) / TAU).round();
            let last = c.from + c.sweep;
            if sign > 0.0 {
                (c.from, c.sweep) = (near, last - near);
            } else {
                c.sweep = near - c.from;
            }
            a.tip = c.circle.at(near);
            out.push(a);
        }
    }
    out
}

impl Arrow {
    /// Behind an arrow there is only its line. Where a line touches a circle the ink grows in the same way, but then both go on.
    fn ends(&self, ink: &Ink, cap: f64) -> bool {
        let half = self.wide / 2.0;
        let (mut seen, mut full) = (0, 0);
        for k in 0..6 {
            let back = self.long + cap * (0.12 + 0.05 * f64::from(k));
            for side in [-1.0, 1.0] {
                for share in [0.7, 1.0, 1.3] {
                    let out = side * (half * share).max(self.line / 2.0 + 1.5);
                    let [x, y] = [0, 1].map(|i| self.tip[i] - self.way[i] * back);
                    seen += 1;
                    let is = ink.is(x - self.way[1] * out, y + self.way[0] * out);
                    full += usize::from(is);
                }
            }
        }
        4 * full < seen
    }

    /// It as a filled shape with three corners, as a CAD program would draw it.
    pub fn corners(&self) -> Vec<Point> {
        let half = self.wide.min(self.long / 1.6) / 2.0;
        let ([x, y], [u, v]) = (self.tip, self.way);
        let back = [x - u * self.long, y - v * self.long];
        vec![
            self.tip,
            [back[0] - v * half, back[1] + u * half],
            [back[0] + v * half, back[1] - u * half],
        ]
    }
}
