//! Cuts a run of pixels where a heavy line goes on as a thin one: the outline of a part and the extension line of a size often lie in
//! one line without a gap, and taken as one the part would reach as far as the size.
//! Provenance: original code.

use super::lines::{ALIKE, Sight};
use crate::shapes::Point;

/// Heights of a capital: each side of a cut is at least so long. An arrow or a crossing is shorter.
const LEAST: f64 = 1.2;

/// The run in pieces that are each as heavy all along.
pub fn by_weight<'a>(points: &'a [Point], sight: &Sight) -> Vec<&'a [Point]> {
    let mut todo = vec![points];
    let mut out = Vec::new();
    while let Some(p) = todo.pop() {
        match change(p, sight) {
            Some(k) => todo.extend([&p[k..], &p[..k]]),
            None => out.push(p),
        }
    }
    out
}

/// The values at a tenth part, in the middle and at nine tenths.
fn spread(own: &[f64]) -> [f64; 3] {
    let mut own = own.to_vec();
    own.sort_by(f64::total_cmp);
    [1, 5, 9].map(|k| own[(own.len() * k / 10).min(own.len() - 1)])
}

/// Where the weight changes once and for good.
fn change(points: &[Point], sight: &Sight) -> Option<usize> {
    let least = (LEAST * sight.cap) as usize;
    if least == 0 || points.len() < 2 * least {
        return None;
    }
    let all = sight.weights(points[0], points[points.len() - 1]);
    let n = all.len();
    if n < 2 * least {
        return None;
    }
    let whole: f64 = all.iter().sum();
    let mut left: f64 = all[..least].iter().sum();
    let mut best = (0.0, least);
    for k in least..=n - least {
        let (a, b) = (left / k as f64, (whole - left) / (n - k) as f64);
        let apart = (a - b).powi(2) * (k as f64) * ((n - k) as f64);
        if apart > best.0 {
            best = (apart, k);
        }
        left += all[k.min(n - 1)];
    }
    let k = best.1;
    let (a, b) = (spread(&all[..k]), spread(&all[k..]));
    let (thin, heavy) = if a[1] < b[1] { (a, b) } else { (b, a) };
    // Each side is even in itself: an arrow grows from its tip, and without this it would cut its line.
    let even = |s: [f64; 3]| s[1] < 1.25 * s[0];
    let is_change = heavy[1] > ALIKE * thin[1] && even(thin) && even(heavy);
    is_change.then_some((k * points.len() / n).clamp(1, points.len() - 1))
}
