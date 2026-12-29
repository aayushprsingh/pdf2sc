//! Which end of a turned part a view shows, on a sheet that does not name its projection (#201). The part is the same either
//! way, and the circles of the view say which end it is: from there a wider step is seen, and one behind it is not.
//! Provenance: original code; plane geometry.

use super::look::NEAR;
use super::num::Num;
use super::page::{Role, near};
use super::plan::Plan;

/// The radii in mm of the edges that are seen from the left and from the right end.
pub type Ends = [Vec<f64>; 2];

/// The radii that are seen one behind the other: each has to go beyond (`by` 1) or into (-1) all that come before it.
fn seen<'a>(places: impl Iterator<Item = &'a [Num; 2]>, by: f64) -> Vec<f64> {
    let mut out: Vec<f64> = Vec::new();
    for [_, r] in places {
        if out.last().is_none_or(|last| (r.value - last) * by > 1e-6) {
            out.push(r.value);
        }
    }
    out
}

/// `outer`: the places of the outline from left to right. `bore`: those of each hollow along the axis. `open`: whether the first
/// begins at the left end, and the last ends at the right one.
pub fn seen_from(outer: &[[Num; 2]], bore: &[Vec<[Num; 2]>], open: [bool; 2]) -> Ends {
    let mut out = [seen(outer.iter(), 1.0), seen(outer.iter().rev(), 1.0)];
    if let Some(first) = bore.first().filter(|_| open[0]) {
        out[0].extend(seen(first.iter(), -1.0));
    }
    if let Some(last) = bore.last().filter(|_| open[1]) {
        out[1].extend(seen(last.iter().rev(), -1.0));
    }
    out
}

/// Whether each end view has the circles that are seen from its side, and no others.
fn fits(plan: &Plan) -> bool {
    let sheet = &plan.sheet;
    let Some(side) = sheet.side.and_then(|i| sheet.views.get(i)) else {
        return false;
    };
    let widest = plan.ends.iter().flatten().fold(0.0, |a: f64, b| a.max(*b));
    let scale = (side.bounds[3] - side.bounds[1]) / (2.0 * widest);
    let ends = sheet.views.iter().enumerate();
    let mut ends = ends.filter(|(i, _)| Some(*i) != sheet.side);
    ends.all(|(_, v)| {
        let there = &plan.ends[usize::from(v.view().role == Role::Right)];
        let drawn = || v.seen.arcs.iter().map(|c| c.radius);
        let has = |r: &f64| drawn().any(|d| near(d, r * scale, NEAR));
        there.iter().all(has) && drawn().all(|d| there.iter().any(|r| near(d, r * scale, NEAR)))
    })
}

/// The one of two plans of a part, for both projections: of a turned one that whose end views show what is there. None when it
/// is not the same part, or when neither fits.
pub fn the_one_that_fits(both: [Plan; 2]) -> Option<Plan> {
    let steps = |p: &Plan| serde_json::to_string(&p.steps).ok();
    if steps(&both[0]) != steps(&both[1]) {
        return None;
    }
    // A plate is the same from behind when each cut goes through all of it. A blind hole opens toward the one side or toward the
    // other in the view beside it, and only the projection says which.
    let deep = both[0]
        .steps
        .iter()
        .filter(|s| s.1.get("distance").is_some());
    let through = both[0].sheet.side.is_none() && deep.count() == 1;
    both.into_iter().find(|plan| through || fits(plan))
}
