//! The second head of a dimension line, when it is worn, blurred or grown together with the line at its tip: no even ramp. The two
//! heads of one line are alike. So where one is clear, and the other end of its line meets a line that crosses there, with about as
//! much ink beside it as the clear one has, there is the other. It is marked like a head that only the grey shows.
//! Provenance: original code.

use super::arrows::Arrow;
use super::fit::{dot, minus};
use super::grey::Ink;
use super::lines::Stroke;
use super::profile::profile;
use crate::shapes::{Point, distance};

/// Of the ink that the clear head has beside its line: so much the worn one has at least and at most.
const SHARE: [f64; 2] = [0.45, 1.7];

/// Does the way from one place to another lie on the line of this arrow, and how far behind its tip is it?
fn behind(a: &Arrow, p: Point, cap: f64) -> Option<f64> {
    let [x, y] = minus(a.tip, p);
    let on = x * a.way[0] + y * a.way[1];
    let off = (x * a.way[1] - y * a.way[0]).abs();
    (off < 0.2 * cap && on > 0.0).then_some(on)
}

/// The worn head at this end of a line that goes on along `way` from there, as the clear one is.
fn at_end(ink: &Ink, cap: f64, end: Point, way: Point, clear: &Arrow) -> Option<Arrow> {
    let over = (0.5 * cap).round();
    let far = 1.6 * clear.long + 0.3 * cap;
    let to = [0, 1].map(|k| end[k] + way[k] * far);
    let p = profile(ink, [end, to], over, 1.65 * cap);
    let is_wall = |i: usize| p.out[i].abs() >= 1.6 * cap;
    let wall: Vec<usize> = (0..p.out.len().min(2 * over as usize))
        .filter(|i| is_wall(*i))
        .collect();
    let (first, last) = (*wall.first()?, *wall.last()?);
    let tip = (first + last) as f64 / 2.0;
    let more = |i: usize| (p.out[i].abs() - clear.line).max(0.0);
    let step = |s: f64| (tip + s).round() as usize;
    // The corner to the line that crosses is round, also without a head.
    let from = last + 1 + (0.1 * cap) as usize;
    let back = step(1.25 * clear.long).min(p.out.len());
    let rest = step(1.55 * clear.long).min(p.out.len());
    if from + 2 > back || (from..rest).any(|i| p.out[i] == 0.0 || is_wall(i)) {
        return None;
    }
    let own: f64 = (from..back).map(more).sum();
    let full = (clear.wide - clear.line) * clear.long / 2.0;
    let two_sided = (from..back).filter(|i| more(*i) > 1.0 && p.out[*i] > 0.0);
    let bumps = (from..back).filter(|i| more(*i) > 1.0).count();
    // Behind it there is only the line.
    let thin = (back..rest).all(|i| more(i) < 0.35 * (clear.wide - clear.line));
    let is = (SHARE[0] * full..SHARE[1] * full).contains(&own)
        && 3 * two_sided.count() > 2 * bumps
        && thin;
    is.then(|| Arrow {
        tip: [0, 1].map(|k| p.a[k] + p.way[k] * (tip - p.over)),
        way: way.map(|v| -v),
        stop: true,
        s: tip - p.over,
        weighed: true,
        ..clear.clone()
    })
}

/// Adds the worn heads; their lines go up to their tips.
pub fn second(ink: &Ink, cap: f64, lines: &mut [Stroke], arrows: &mut Vec<Arrow>) {
    let known = arrows.clone();
    for line in lines {
        let long = line.long();
        if long < 0.6 * cap {
            continue;
        }
        for first in [true, false] {
            let (end, other) = if first {
                (line.a, line.b)
            } else {
                (line.b, line.a)
            };
            if known.iter().any(|a| distance(a.tip, end) < 0.8 * cap) {
                continue;
            }
            let way = minus(other, end).map(|v| v / long);
            // A clear head that points away from here, and that no other one faces already.
            let faces = |a: &&Arrow| {
                !a.weighed && dot(a.way, way) > 0.995 && a.stop && a.wide > a.line + 2.0
            };
            let clear = known.iter().filter(faces);
            let clear = clear.filter_map(|a| Some((a, behind(a, end, cap)?)));
            let Some((clear, on)) = clear.min_by(|a, b| a.1.total_cmp(&b.1)) else {
                continue;
            };
            let is_taken = known.iter().any(|b| {
                dot(b.way, clear.way) < -0.995 && behind(clear, b.tip, cap).is_some_and(|s| s < on)
            });
            if is_taken || on < 2.0 * clear.long {
                continue;
            }
            let Some(head) = at_end(ink, cap, end, way, clear) else {
                continue;
            };
            if first {
                line.a = head.tip;
            } else {
                line.b = head.tip;
            }
            arrows.push(head);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A line from x 40 on, two pixels thick, with a line that crosses at its end and this much ink around it in between.
    fn ink(out: impl Fn(usize) -> usize) -> Ink {
        let (w, h) = (200, 100);
        let is = |x: usize, y: usize| match x {
            40..=41 => (10..90).contains(&y),
            42..190 => y.abs_diff(50) <= out(x - 42).max(1),
            _ => false,
        };
        let b = (0..w * h).map(|i| u8::from(is(i % w, i / w))).collect();
        Ink { w, h, b }
    }

    #[test]
    fn a_lump_like_the_clear_head_is_the_other_one() {
        let clear = Arrow {
            wide: 11.0,
            line: 3.0,
            ..Arrow::at([180.0, 50.0], [1.0, 0.0], 20.0)
        };
        let at = |ink: &Ink| at_end(ink, 24.0, [41.0, 50.0], [1.0, 0.0], &clear);
        let lump = at(&ink(|k| if k < 17 { 4 } else { 1 })).expect("a worn head");
        assert!(lump.weighed && lump.way == [-1.0, 0.0] && (lump.tip[0] - 40.5).abs() < 1.0);
        // Only the round corner of the line that crosses; a thick line that goes on; ink far larger than the clear head.
        for out in [[3, 1, 1], [4, 4, 4], [15, 1, 1]] {
            let of = |k: usize| out[usize::from(k > 2) + usize::from(k > 17)];
            let wide = |k: usize| if out[0] == 15 && k < 17 { 15 } else { of(k) };
            assert!(at(&ink(wide)).is_none(), "{out:?}");
        }
    }
}
