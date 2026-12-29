//! Which end of a turned part a view shows, on a sheet that does not name its projection (#201). The part is the same either
//! way, and the circles of the view say which end it is: from there a wider step is seen, and one behind it is not.
//! Provenance: original code; plane geometry.

use super::axis_holes::about_the_axis;
use super::look::NEAR;
use super::num::Num;
use super::page::{Role, near};
use super::plan::Plan;
use super::steps::Step;
use super::which_side::the_one_that_is_seen;
use std::collections::BTreeSet;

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

/// Whether the part is one outline, drawn out straight, and all that is cut goes right through it. It is its own mirror image then, so
/// the views make the same part in both projections (#188): only which way it lies can be another.
fn is_straight(steps: &[Step]) -> bool {
    let (mut planes, mut bodies) = (BTreeSet::new(), 0);
    for (command, args) in steps {
        match command.as_str() {
            "sketch.create" => {
                planes.insert(args["plane"].to_string());
            }
            "solid.extrude" if args["operation"] == "new" => bodies += 1,
            "solid.extrude" if args["operation"] == "cut" && args["through_all"] == true => {}
            other if other.starts_with("sketch.") => {}
            _ => return false,
        }
    }
    bodies == 1 && planes.len() == 1
}

/// The one of two plans, for both projections, that is right whichever of them the sheet has: of a straight part either. Else the one
/// that the views themselves show; of a turned part the one whose end views show what is there. None when that is not the same part,
/// or when neither fits.
pub fn the_one_that_fits(both: [Plan; 2]) -> Option<Plan> {
    if let Some(i) = both.iter().position(|p| is_straight(&p.steps)) {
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

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{Value, json};

    fn sketch(plane: &str) -> Step {
        ("sketch.create".into(), json!({"plane": plane}))
    }

    fn solid(command: &str, args: Value) -> Step {
        (command.into(), args)
    }

    /// An outline that is drawn out along Z.
    fn body() -> Vec<Step> {
        let circle = ("sketch.circle.center".into(), json!({}));
        let new = json!({"operation": "new", "distance": "10 mm"});
        vec![sketch("XY"), circle, solid("solid.extrude", new)]
    }

    #[test]
    fn only_what_goes_right_through_one_way_is_straight() {
        let with = |more: [Step; 2]| is_straight(&[body(), more.to_vec()].concat());
        let through = json!({"operation": "cut", "through_all": true});
        assert!(is_straight(&body()));
        assert!(with([
            sketch("XY"),
            solid("solid.extrude", through.clone())
        ]));
        // Across, with a floor, a boss, a second outline that the first is cut down to, a groove around it.
        assert!(!with([sketch("XZ"), solid("solid.extrude", through)]));
        for other in [
            json!({"operation": "cut", "distance": "4 mm"}),
            json!({"operation": "join", "distance": "4 mm"}),
            json!({"operation": "intersect", "distance": "4 mm"}),
        ] {
            assert!(!with([sketch("XY"), solid("solid.extrude", other)]));
        }
        assert!(!with([sketch("XY"), solid("solid.revolve", json!({}))]));
        assert!(!is_straight(&[]));
    }
}
