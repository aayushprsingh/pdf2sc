//! Dashed and middle lines that are only partly inside of a view (#78). The look afterwards compares those that lie inside; the
//! others would be left out in silence. The two axes of a sheet, which cross a whole view, are named and passed over (#201).
//! Provenance: original code; plane geometry.

use super::frame::place;
use super::page::{Group, Line, P, TOUCH, View, bounds, dist, near};
use super::side_drill::SideHole;
use super::sides::place_on;
use super::{Res, stop};

/// Points: a line that is less inside of a view only ends at it.
const INSIDE: f64 = 2.0;

/// How much of a line lies inside of a view.
pub fn inside((a, b): Line, v: &View) -> f64 {
    let (mut from, mut to) = (0.0_f64, 1.0_f64);
    for (k, low, high) in [(0, v.x0, v.x1), (1, v.y0, v.y1)] {
        let way = b[k] - a[k];
        if way.abs() < 1e-9 {
            if a[k] <= low || high <= a[k] {
                return 0.0;
            }
            continue;
        }
        let (s, t) = ((low - a[k]) / way, (high - a[k]) / way);
        (from, to) = (from.max(s.min(t)), to.min(s.max(t)));
    }
    (to - from).max(0.0) * dist(a, b)
}

/// Whether a middle line belongs to a round (or side-only hole) that a view shows, or to the middle of its own view.
fn has_round((a, b): Line, own: usize, views: &[View], side: &[SideHole]) -> bool {
    let v = &views[own];
    let long = dist(a, b).max(1e-9);
    let off = |c: P| ((c[0] - a[0]) * (b[1] - a[1]) - (c[1] - a[1]) * (b[0] - a[0])).abs() / long;
    if v.arcs.iter().any(|c| off(c.centre) < TOUCH) {
        return true;
    }
    let Some(k) = (0..2).find(|k| near(a[*k], b[*k], 0.05)) else {
        return false;
    };
    let on_side = side.iter().any(|h| {
        h.sides
            .iter()
            .any(|s| s.view == own && s.across_k == k && near(a[k], s.middle, 0.6))
    });
    let middle = [(v.x0 + v.x1) / 2.0, (v.y0 + v.y1) / 2.0][k];
    let (axis, at) = place_on(v, k, a[k]);
    let elsewhere = |w: &View| {
        (0..2).any(|j| {
            let there = w.arcs.iter().map(|c| place_on(w, j, c.centre[j]));
            there
                .into_iter()
                .any(|(b, m)| b == axis && near(m, at, 0.6))
        })
    };
    on_side || near(a[k], middle, 1.0) || views.iter().any(elsewhere)
}

/// Whether these are two middle lines, one level and one upright, and each crosses the whole view: the axes that a sheet measures
/// from. One alone can be the only trace of a hole that the builder does not see, and so can a third one.
fn axes(lines: &[Line], v: &View) -> bool {
    let crosses = |l: &Line, k: usize| {
        let [low, high] = [[v.x0, v.x1], [v.y0, v.y1]][k];
        let level = near(l.0[1 - k], l.1[1 - k], 0.05);
        level && l.0[k].min(l.1[k]) < low - 1.0 && high + 1.0 < l.0[k].max(l.1[k])
    };
    matches!(lines, [a, b] if (0..2).any(|k| crosses(a, k) && crosses(b, 1 - k)))
}

/// The question about the first line that goes on beyond a view and has no reason to. `cut`: a view is a section, and the line
/// where it is cut runs across another one. Comes back with what is passed over.
pub fn no_line_beyond(
    groups: &[Group],
    views: &[View],
    side: &[SideHole],
    page: [f64; 4],
    cut: bool,
) -> Res<Vec<String>> {
    let edges = groups.iter().filter(|g| !g.dash).map(|g| g.width);
    let edges = edges.fold(0.0, f64::max);
    let spot = |l: &Line| place(bounds(&[l.0, l.1]), page);
    let mut over = Vec::new();
    for (i, v) in views.iter().enumerate() {
        // The middle lines that have no round and are not the middle of the view.
        let mut loose: Vec<Line> = Vec::new();
        for group in groups.iter().filter(|g| g.dash) {
            for line in &group.lines {
                let out = [line.0, line.1].map(|p| !v.holds(&p));
                if out == [false, false] || inside(*line, v) < INSIDE {
                    continue;
                }
                if !group.chain && group.width < edges {
                    let rule = "a dashed line that goes on beyond its view";
                    return Err(stop(rule, &spot(line)));
                }
                let is_cut = cut && out == [true, true];
                if group.chain && !is_cut && !has_round(*line, i, views, side) {
                    loose.push(*line);
                }
            }
        }
        if let Some(first) = loose.first() {
            if !axes(&loose, v) {
                return Err(stop("a middle line where no round is", &spot(first)));
            }
            over.push(format!(
                "the two middle lines across the whole of {}, where no round is (if a hole belongs there, this is not the whole part)",
                v.called()
            ));
        }
    }
    Ok(over)
}
