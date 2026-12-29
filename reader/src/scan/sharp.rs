//! Puts a circle on the middle of its ink. The thinned line moves where another line joins it, and of a small round that is a large part.
//! Provenance: original code; the middle of the darkness across the line, and a circle by least squares.

use super::fit::{Circle, minus};
use super::lines::Sight;
use crate::shapes::Point;

/// So many places of it are looked at.
const PLACES: usize = 90;

/// How wide the ink is across the circle at one place, and where its middle is, out from the circle. None: no ink, or no end of it.
fn across(sight: &Sight, at: Point, out: Point, reach: f64) -> Option<(f64, f64)> {
    let dark = |s: f64| {
        let g = sight.pic.between(at[0] + out[0] * s, at[1] + out[1] * s);
        ((sight.paper - g) / sight.paper).max(0.0)
    };
    // The circle can lie beside its ink by a pixel or two.
    let from = [0.0, 1.0, -1.0, 2.0, -2.0]
        .into_iter()
        .find(|s| dark(*s) > 0.25)?;
    let (mut sum, mut moved) = (dark(from), from * dark(from));
    for side in [-1.0, 1.0] {
        let mut k = 1;
        loop {
            let s = from + side * 0.5 * f64::from(k);
            if (s - from).abs() > reach {
                return None;
            }
            let v = dark(s);
            if v < 0.12 {
                break;
            }
            (sum, moved) = (sum + v, moved + s * v);
            k += 1;
        }
    }
    Some((sum / 2.0, moved / sum))
}

/// The same circle, on the middle of its ink. `points`: its pixels.
pub fn sharpened(sight: &Sight, circle: Circle, points: &[Point]) -> Circle {
    let step = (points.len() / PLACES).max(1);
    let seen = points.iter().step_by(step).filter_map(|p| {
        let out = minus(*p, circle.centre);
        let long = out[0].hypot(out[1]).max(1e-9);
        let out = out.map(|v| v / long);
        let at = [0, 1].map(|k| circle.centre[k] + out[k] * circle.radius);
        let (wide, by) = across(sight, at, out, 0.4 * sight.cap)?;
        Some((wide, [0, 1].map(|k| at[k] + out[k] * by)))
    });
    let seen: Vec<(f64, Point)> = seen.collect();
    let mut wide: Vec<f64> = seen.iter().map(|s| s.0).collect();
    wide.sort_by(f64::total_cmp);
    let Some(usual) = wide.get(wide.len() / 2).copied() else {
        return circle;
    };
    // Where another line joins it there is more ink.
    let own = seen
        .iter()
        .filter(|s| (s.0 - usual).abs() < 0.25 * usual + 0.2);
    let own: Vec<Point> = own.map(|s| s.1).collect();
    if own.len() < 8 || 2 * own.len() < seen.len() {
        return circle;
    }
    let near = |c: &Circle| {
        let off = [0, 1].map(|k| (c.centre[k] - circle.centre[k]).abs());
        let most = 1.5 + 0.12 * circle.radius;
        off[0].max(off[1]).max((c.radius - circle.radius).abs()) < most
    };
    Circle::through(&own).filter(near).unwrap_or(circle)
}
