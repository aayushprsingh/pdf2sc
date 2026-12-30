//! From which side the views of a plate or a block are seen, on a sheet that does not name its projection (#201). An edge that runs
//! from end to end of a view in a full line is seen there, so nothing stands before it; the view beside it shows whether that is so
//! from the one side or from the other. When only one projection fits all of them, it is the one of the sheet.
//! Provenance: original code; plane geometry and the meaning of full and dashed lines, as every book of drawing has it.

use super::Res;
use super::explain::UNEXPLAINED;
use super::page::{Line, P, dist, near};
use super::plan::Plan;
use super::sheet::Shown;
use super::sides::{place_on, runs, toward};
use super::straight::is_straight;
use crate::file::File;

/// Points: how far apart two places of one edge may be drawn in two views.
pub const SAME: f64 = 0.3;
/// Points: two places that are as near to the eye.
pub const DEEP: f64 = 1.0;

/// The full lines that run from end to end of a view, not along its sides: across which way of the paper, and where.
fn edges(shown: &Shown) -> Vec<(usize, f64)> {
    let [x0, y0, x1, y1] = shown.bounds;
    let ends = [[x0, x1], [y0, y1]];
    let mut out = Vec::new();
    for (a, b) in &shown.seen.lines {
        for k in 0..2 {
            let whole = ends[1 - k][1] - ends[1 - k][0];
            let inside = ends[k][0] + DEEP < a[k] && a[k] < ends[k][1] - DEEP;
            if near(a[k], b[k], 0.05) && inside && (a[1 - k] - b[1 - k]).abs() > whole - DEEP {
                out.push((k, a[k]));
            }
        }
    }
    out
}

/// How near to the eye this line comes within `SAME` of a place. Its points: that place, and how near they are.
pub fn nearest((a, b): &Line, at: f64) -> Option<f64> {
    let (low, high) = (a[0].min(b[0]), a[0].max(b[0]));
    let (from, to) = (low.max(at - SAME), high.min(at + SAME));
    if from > to {
        return None;
    }
    if high - low < 1e-6 {
        return Some(a[1].max(b[1]));
    }
    let deep = |x: f64| a[1] + (b[1] - a[1]) * (x - a[0]) / (b[0] - a[0]);
    Some(deep(from).max(deep(to)))
}

/// Whether the view `beside` shows an edge at this place, across the paper's `k` of `shown`, with nothing before it. None when it
/// does not look along that edge.
fn is_seen(shown: &Shown, (k, at): (usize, f64), beside: &Shown) -> Option<bool> {
    let (v, w) = (shown.view(), beside.view());
    let (axis, place) = place_on(&v, k, at);
    let (deep, sign) = toward(v.role);
    let j = (0..2).find(|j| runs(w.role)[*j].0 == axis && runs(w.role)[1 - j].0 == deep)?;
    let turned = |p: P| {
        [
            place_on(&w, j, p[j]).1,
            sign * place_on(&w, 1 - j, p[1 - j]).1,
        ]
    };
    let (mut lines, mut corners): (Vec<Line>, Vec<P>) = (Vec::new(), Vec::new());
    for (a, b) in &beside.seen.lines {
        lines.push((turned(*a), turned(*b)));
        corners.extend([turned(*a), turned(*b)]);
    }
    for c in &beside.seen.arcs {
        let pieces = c.pieces().into_iter().filter(|(a, b)| dist(*a, *b) > 0.0);
        lines.extend(pieces.map(|(a, b)| (turned(a), turned(b))));
        corners.extend(c.extremes().into_iter().map(turned));
    }
    let front = lines.iter().filter_map(|l| nearest(l, place));
    let front = front.fold(f64::NEG_INFINITY, f64::max);
    let is = |c: &P| near(c[0], place, SAME) && near(c[1], front, DEEP);
    Some(corners.iter().any(is))
}

/// Whether each edge that is drawn in a full line is seen, and how many could be looked at.
fn fits(plan: &Plan) -> Option<usize> {
    let views = &plan.sheet.views;
    let mut looked = 0;
    for shown in views {
        for edge in edges(shown) {
            for seen in views.iter().filter_map(|w| is_seen(shown, edge, w)) {
                if !seen {
                    return None;
                }
                looked += 1;
            }
        }
    }
    Some(looked)
}

/// The one of the two projections that gives a part, when in the other one dashed lines of a view show nothing: such lines are
/// drawn for something (#301).
pub fn the_one_that_explains(ways: [Res<Plan>; 2]) -> Option<Plan> {
    let (mut plan, name) = match ways {
        [Ok(third), Err(why)] if why.rule == UNEXPLAINED => (third, "third"),
        [Err(why), Ok(first)] if why.rule == UNEXPLAINED => (first, "first"),
        _ => return None,
    };
    // The end view of a turned part says which end it shows (which_end.rs), and a section cuts away what would hide.
    if plan.sheet.side.is_some() || plan.sheet.section.is_some() {
        return None;
    }
    plan.assumed.push(format!(
        "the views are in {name}-angle projection, which the sheet does not say: in the other one dashed lines would show nothing"
    ));
    Some(plan)
}

/// Whether two plans make the same part, though they take a length from two sizes that say the same number. Not asked of a straight
/// part, whose lines have to fit too (straight.rs).
pub fn same_part(file: &File, one: &Plan, other: &Plan) -> bool {
    let steps = |p: &Plan| {
        let text = serde_json::to_string(&p.steps).ok()?;
        let sizes = file.dimensions.iter().enumerate().rev();
        Some(sizes.fold(text, |text, (n, d)| {
            text.replace(&format!("{{{n}}}"), &format!("<{:?}>", d.value))
        }))
    };
    // The end view of a turned part has to show one of its ends (which_end.rs).
    let is_open = one.sheet.side.is_none() && !is_straight(one);
    is_open && steps(one).is_some() && steps(one) == steps(other)
}

/// The one of two plans, for third-angle and for first-angle projection, whose full lines are all seen. None when both fit or
/// neither does.
pub fn the_one_that_is_seen([third, first]: [Plan; 2]) -> Option<Plan> {
    let is_turned = |p: &Plan| p.sheet.side.is_some();
    // Where a section cuts something away, more is seen than stands before it.
    let is_cut = |p: &Plan| p.sheet.section.is_some();
    if [&third, &first].iter().any(|p| is_turned(p) || is_cut(p)) {
        return None;
    }
    let (mut plan, name) = match (fits(&third), fits(&first)) {
        (Some(1..), None) => (third, "third"),
        (None, Some(1..)) => (first, "first"),
        _ => return None,
    };
    plan.assumed.push(format!(
        "the views are in {name}-angle projection, which the sheet does not say: in the other one an edge that is drawn in a full line would be hidden"
    ));
    Some(plan)
}
