//! Which end of a turned part a view shows, on a sheet that does not name its projection (#201). The part is the same either
//! way, and the circles of the view say which end it is: from there a wider step is seen, and one behind it is not.
//! Provenance: original code; plane geometry.

use super::axis_holes::about_the_axis;
use super::look::NEAR;
use super::num::Num;
use super::page::{Role, near};
use super::plan::{Plan, Which, drawn};
use super::sides::fit;
use super::straight::is_as_drawn;
use super::views::{Chosen, NO_PROJECTION};
use super::which_side::{same_part, the_one_that_explains, the_one_that_is_seen};
use super::{Res, stop};
use crate::file::{File, Projection};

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
        let drawn = || about_the_axis(&v.seen.arcs).map(|c| c.radius);
        let has = |r: &f64| drawn().any(|d| near(d, r * scale, NEAR));
        there.iter().all(has) && drawn().all(|d| there.iter().any(|r| near(d, r * scale, NEAR)))
    })
}

/// The one of two plans, for both projections, that is right: of a straight part one whose views are drawn as they would be seen
/// (straight.rs). Else the one that the views themselves show; of a turned part the one whose end views show what is there. None when
/// that is not the same part, or when neither fits.
pub fn the_one_that_fits(both: [Plan; 2]) -> Option<Plan> {
    if let Some(i) = both.iter().position(is_as_drawn) {
        return both.into_iter().nth(i);
    }
    let steps = |p: &Plan| serde_json::to_string(&p.steps).ok();
    if both[0].sheet.side.is_none() {
        return the_one_that_is_seen(both);
    }
    if steps(&both[0]) != steps(&both[1]) {
        return None;
    }
    both.into_iter().find(fits)
}

/// The plan in the projection of the sheet. When it names none, the one that both make, or that the views show.
pub(super) fn of_chosen(file: &File, chosen: &Chosen, which: Which) -> Res<Plan> {
    let not_named = || stop(NO_PROJECTION, "");
    let ways = || [false, true].map(|first| drawn(file, chosen, first, which));
    // The views say which projections fit (sides.rs); here one is chosen.
    match fit(*file.drawing.projection).as_slice() {
        [one] => drawn(file, chosen, *one == Projection::First, which),
        // Only when the answer makes a difference has somebody to give it.
        _ => match ways() {
            [Ok(one), Ok(other)] if one.same(&other) => Ok(one),
            [Err(one), Err(other)] if one == other || one.lacks_as(&other) => Err(one),
            [Ok(one), Ok(other)] => {
                // The views say it first. When they do not and it is the same part either way, nobody has to be asked (#301).
                let either = same_part(file, &one, &other).then(|| one.clone());
                let shown = the_one_that_fits([one, other]);
                shown.or(either).ok_or_else(not_named)
            }
            // Only with the sheet itself: a file that was saved was asked about at the page, and its answer is in it.
            ways if file.unread.is_some() => the_one_that_explains(ways).ok_or_else(not_named),
            _ => Err(not_named()),
        },
    }
}
