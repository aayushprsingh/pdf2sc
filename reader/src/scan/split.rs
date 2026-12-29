//! Cuts a run of pixels into straight pieces and round ones: from its start each piece goes on as long as one line, or one circle,
//! lies near to all of it, and then each cut is moved to where both sides fit best.
//! Provenance: original code. Least squares with sums that are added up once, so that each part of a run is fitted in one step.

use super::fit::Circle;
use crate::shapes::Point;

/// A part of a run: which of its places, and the circle when it is round.
#[derive(Clone, Copy, Debug)]
pub struct Part {
    pub from: usize,
    /// Behind its last place.
    pub to: usize,
    pub round: Option<Circle>,
}

/// The sums over the first places of a run, for a line and for a circle.
struct Run<'a> {
    points: &'a [Point],
    mean: Point,
    sums: Vec<[f64; 9]>,
}

struct Fit {
    /// How far its places are from it, as the root of the mean square.
    off: f64,
    round: Option<Circle>,
}

impl<'a> Run<'a> {
    fn new(points: &'a [Point]) -> Self {
        let n = points.len() as f64;
        let mean = [0, 1].map(|k| points.iter().map(|p| p[k]).sum::<f64>() / n);
        let mut sums = Vec::with_capacity(points.len() + 1);
        let mut all = [0.0; 9];
        sums.push(all);
        for p in points {
            let (x, y) = (p[0] - mean[0], p[1] - mean[1]);
            let z = x * x + y * y;
            let one = [1.0, x, y, x * x, x * y, y * y, x * z, y * z, z * z];
            all.iter_mut().zip(one).for_each(|(s, v)| *s += v);
            sums.push(all);
        }
        Self { points, mean, sums }
    }

    fn sum(&self, from: usize, to: usize) -> [f64; 9] {
        std::array::from_fn(|k| self.sums[to][k] - self.sums[from][k])
    }

    fn line(&self, from: usize, to: usize) -> Fit {
        let [n, x, y, xx, xy, yy, ..] = self.sum(from, to);
        let a = xx / n - (x / n).powi(2);
        let b = xy / n - x * y / (n * n);
        let c = yy / n - (y / n).powi(2);
        // The smaller one of the two main spreads.
        let off = (a + c) / 2.0 - ((a - c) / 2.0).hypot(b);
        Fit {
            off: off.max(0.0).sqrt(),
            round: None,
        }
    }

    fn circle(&self, from: usize, to: usize) -> Option<Fit> {
        let [n, x, y, xx, xy, yy, xz, yz, zz] = self.sum(from, to);
        let z = xx + yy;
        let [cxx, cxy, cyy] = [xx - x * x / n, xy - x * y / n, yy - y * y / n];
        let [cxz, cyz] = [xz - x * z / n, yz - y * z / n];
        let det = cxx * cyy - cxy * cxy;
        if det.is_nan() || det <= 1e-6 * (cxx + cyy).powi(2) {
            return None;
        }
        let a = (cxz * cyy - cyz * cxy) / (2.0 * det);
        let b = (cyz * cxx - cxz * cxy) / (2.0 * det);
        let c = (z - 2.0 * a * x - 2.0 * b * y) / n;
        let radius = (c + a * a + b * b).max(0.0).sqrt();
        // Of what is left of z - 2ax - 2by - c, which is twice the radius times the way to the circle.
        let left = zz - z * z / n - 2.0 * a * cxz - 2.0 * b * cyz;
        Some(Fit {
            off: (left.max(0.0) / n).sqrt() / (2.0 * radius.max(1e-6)),
            round: Some(Circle {
                centre: [a + self.mean[0], b + self.mean[1]],
                radius,
            }),
        })
    }

    /// How far the end of this part leaves the line, or the circle, through all of it.
    fn end_off(&self, from: usize, to: usize, fit: &Fit) -> f64 {
        let end = &self.points[to.saturating_sub(4).max(from)..to];
        if let Some(c) = fit.round {
            return c.worst(end);
        }
        let [n, x, y, xx, xy, yy, ..] = self.sum(from, to);
        let at = [x / n, y / n];
        let turn = 0.5
            * (2.0 * (xy / n - at[0] * at[1]))
                .atan2(xx / n - at[0] * at[0] - (yy / n - at[1] * at[1]));
        let (sin, cos) = turn.sin_cos();
        let off = |p: &Point| {
            ((p[1] - self.mean[1] - at[1]) * cos - (p[0] - self.mean[0] - at[0]) * sin).abs()
        };
        end.iter().map(off).fold(0.0, f64::max)
    }

    /// The farthest end up to which one line, or one circle, lies near to all of it. `known`: so far it does.
    fn reach(&self, from: usize, slip: f64, round: bool, known: usize) -> usize {
        let all = self.points.len();
        let fits = |to: usize| {
            let fit = if round {
                self.circle(from, to)
            } else {
                Some(self.line(from, to))
            };
            fit.is_none_or(|f| f.off <= slip && self.end_off(from, to, &f) <= 3.0 * slip)
        };
        let (mut good, mut step) = (known.max(from + 3).min(all), 4);
        while good < all {
            let next = (good + step).min(all);
            if fits(next) {
                good = next;
                step *= 2;
            } else if step > 1 {
                step = (step / 4).max(1);
            } else {
                break;
            }
        }
        good
    }

    fn fit(&self, part: &Part) -> f64 {
        let n = (part.to - part.from) as f64;
        let off = match part.round {
            Some(_) => self.circle(part.from, part.to).map(|f| f.off),
            None => Some(self.line(part.from, part.to).off),
        };
        off.map_or(f64::INFINITY, |o| o * o * n)
    }
}

/// `least`: a shorter round piece is a stroke that is bent by a pixel or two. `slip`: how far pixels may be from their line.
pub fn split(points: &[Point], slip: f64, least: usize) -> Vec<Part> {
    let run = Run::new(points);
    let mut out: Vec<Part> = Vec::new();
    let mut from = 0;
    while from + 1 < points.len() {
        let line = run.reach(from, slip, false, 0);
        let bow = run.reach(from, slip, true, line.max(from + least));
        // Each line is also a piece of a very large circle.
        let much = bow - from > least && (bow - from) as f64 > 1.3 * (line - from) as f64 + 4.0;
        let circle = run.circle(from, bow).and_then(|f| f.round);
        let circle = circle.filter(|c| much && c.radius < 40.0 * (bow - from) as f64);
        let to = if circle.is_some() { bow } else { line };
        out.push(Part {
            from,
            to,
            round: circle,
        });
        if to >= points.len() {
            break;
        }
        // The next one begins where this one ends.
        from = to - 1;
    }
    settle(&run, &mut out);
    out.retain(|p| p.to - p.from > 1);
    out
}

/// How far these places are from one line, or from one circle when that is nearer.
pub fn off_one(points: &[Point]) -> f64 {
    let run = Run::new(points);
    let line = run.line(0, points.len()).off;
    run.circle(0, points.len())
        .map_or(line, |c| c.off.min(line))
}

/// Moves each cut to where both sides fit best.
fn settle(run: &Run, parts: &mut [Part]) {
    for _ in 0..3 {
        for k in 1..parts.len() {
            let (a, b) = (parts[k - 1], parts[k]);
            let reach = ((a.to - a.from).max(b.to - b.from) / 2).clamp(2, 60);
            let low = (a.from + 3).max(a.to.saturating_sub(reach));
            let high = b.to.saturating_sub(3).min(a.to + reach);
            let cost = |cut: usize| {
                run.fit(&Part { to: cut, ..a }) + run.fit(&Part { from: cut - 1, ..b })
            };
            let best = (low..=high).min_by(|x, y| cost(*x).total_cmp(&cost(*y)));
            if let Some(cut) = best {
                parts[k - 1].to = cut;
                parts[k].from = cut - 1;
            }
        }
    }
    for p in parts.iter_mut().filter(|p| p.round.is_some()) {
        p.round = run.circle(p.from, p.to).and_then(|f| f.round);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shapes::distance;

    /// A line, a round corner and a line, as pixels.
    #[test]
    fn a_round_corner_is_cut_where_it_begins() {
        let mut points: Vec<Point> = (0..200).map(|x| [f64::from(x), 100.0]).collect();
        let c = [200.0, 140.0];
        points.extend((0..63).map(|i| {
            let (sin, cos) = (f64::from(i) / 40.0).sin_cos();
            [(c[0] + 40.0 * sin).round(), (c[1] - 40.0 * cos).round()]
        }));
        points.extend((140..300).map(|y| [240.0, f64::from(y)]));
        let parts = split(&points, 0.7, 12);
        let round: Vec<bool> = parts.iter().map(|p| p.round.is_some()).collect();
        assert_eq!(round, [false, true, false], "{parts:?}");
        let circle = parts[1].round.unwrap();
        assert!((circle.radius - 40.0).abs() < 1.5, "{circle:?}");
        assert!(distance(circle.centre, c) < 1.5, "{circle:?}");
    }

    #[test]
    fn a_corner_stays_sharp() {
        let mut points: Vec<Point> = (0..150).map(|x| [f64::from(x), 50.0]).collect();
        points.extend((50..90).map(|y| [149.0, f64::from(y)]));
        let parts = split(&points, 0.7, 12);
        assert_eq!(parts.len(), 2, "{parts:?}");
        assert!(parts.iter().all(|p| p.round.is_none()));
        assert!((148..=152).contains(&parts[0].to), "{parts:?}");
    }
}
