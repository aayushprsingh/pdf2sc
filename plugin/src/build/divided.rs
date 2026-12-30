//! A line right across a view where another view, which looks along that line, shows no step: there its edge goes straight on, and is
//! only drawn in two pieces. The line divides a flat face and is no edge of the shape, so it is left out and told (#201).
//! Provenance: original code; plane geometry.

use super::page::{Group, Line, P, TOUCH, View, dist, near};
use super::sides::{page_at, place_on, runs, toward};
use super::turned::hatching;
use super::windows::covered;

/// Points: two places that are one along an axis, as for a step that another view shows (explain.rs).
const SAME: f64 = 0.5;

/// Whether an edge of the view goes straight on here: two level lines end in this place, one from each side, and nothing else does.
/// `j`: the paper's way along them.
fn goes_on(v: &View, p: P, j: usize) -> bool {
    let away = |(a, b): &Line| {
        let far = match (dist(*a, p) < TOUCH, dist(*b, p) < TOUCH) {
            (true, false) => b,
            (false, true) => a,
            _ => return None,
        };
        Some((near(a[1 - j], b[1 - j], 0.05), far[j] > p[j]))
    };
    let all: Vec<(bool, bool)> = v.lines.iter().filter_map(away).collect();
    let straight = matches!(all[..], [(true, one), (true, other)] if one != other);
    let mut rounds = v.arcs.iter().filter(|c| !c.whole());
    straight && !rounds.any(|c| c.ends().iter().any(|e| dist(*e, p) < TOUCH))
}

/// Whether the sheet would show a face at one side of such a line that leans back or is hollow. The views along the line show only
/// its ends, and such a face can begin and end with nothing. The view from one side can have it behind the other half: it shows it
/// when it has hidden lines of its own, and else the views from both sides do, in full lines. A section is none of them: the half with
/// the face can be the one that is cut away. `cut`: which views have hatching. `k`: the paper's way across the line.
fn would_show(views: &[View], cut: &[bool], v: &View, k: usize) -> bool {
    let across = runs(v.role)[k].0;
    let whole = views.iter().zip(cut).filter(|(_, cut)| !**cut);
    let beside = whole.filter(|(w, _)| toward(w.role).0 == across);
    let sides: Vec<&View> = beside.map(|(w, _)| w).collect();
    let from = |up: bool| sides.iter().any(|w| (toward(w.role).1 > 0.0) == up);
    from(true) && from(false) || sides.iter().any(|w| w.shows_hidden())
}

/// Whether the lines at this place of a view, across the paper's k, only divide a face: another view, which looks along them, shows it
/// going on there. What lies deeper at the same place is hidden behind that face.
fn divides((views, cut): (&[View], &[bool]), n: usize, k: usize, at: f64) -> bool {
    let v = &views[n];
    let level = |l: &&Line| near(l.0[k], l.1[k], 0.05) && near(l.0[k], at, 0.05);
    let its: Vec<Line> = v.lines.iter().filter(level).copied().collect();
    let [low, high] = [[v.y0, v.y1], [v.x0, v.x1]][k];
    // A step over a part of the width would be drawn only as long as it is.
    if !covered(&its, k, at, low, high) || !would_show(views, cut, v, k) {
        return false;
    }
    let (axis, along) = place_on(v, k, at);
    let sign = toward(v.role).1;
    let goes_on_there = |w: &View| {
        let Some(j) = (0..2).find(|j| runs(w.role)[*j].0 == axis) else {
            return false;
        };
        let place = page_at(w, j, along);
        let ends = w.lines.iter().flat_map(|(a, b)| [*a, *b]);
        let rounds = w.arcs.iter().flat_map(|c| c.extremes());
        let here = ends.chain(rounds).filter(|p| near(p[j], place, SAME));
        // The nearest one to the eye of the first view.
        let height = |p: &P| sign * place_on(w, 1 - j, p[1 - j]).1;
        let first = here.max_by(|p, q| height(p).total_cmp(&height(q)));
        first.is_some_and(|p| goes_on(w, p, j))
    };
    let along_it = |w: &&View| toward(w.role).0 == runs(v.role)[1 - k].0;
    let mut there = views.iter().filter(along_it).peekable();
    there.peek().is_some() && there.all(goes_on_there)
}

/// Takes such lines out of the views, and says so. The views have their roles already. `groups`: all lines of the page.
pub fn undivided(views: &mut [View], groups: &[Group]) -> Vec<String> {
    let cut: Vec<bool> = views.iter().map(|v| hatching(groups, v) > 0).collect();
    let mut told = Vec::new();
    for n in 0..views.len() {
        let v = &views[n];
        let mut gone: Vec<(usize, f64)> = Vec::new();
        for (a, b) in &v.lines {
            let Some(k) = (0..2).find(|k| near(a[*k], b[*k], 0.05)) else {
                continue;
            };
            let at = a[k];
            let inside = [v.x0, v.y0][k] + TOUCH < at && at < [v.x1, v.y1][k] - TOUCH;
            let known = gone.iter().any(|g| g.0 == k && near(g.1, at, 0.05));
            if inside && !known && divides((views, &cut), n, k, at) {
                gone.push((k, at));
            }
        }
        if gone.is_empty() {
            continue;
        }
        let is = |(a, b): &Line, (k, at): &(usize, f64)| {
            near(a[*k], b[*k], 0.05) && near(a[*k], *at, 0.05)
        };
        let v = &mut views[n];
        v.lines.retain(|l| !gone.iter().any(|g| is(l, g)));
        let what = match gone.len() {
            1 => "one line right across it only divides a flat face".into(),
            many => format!("{many} lines right across it only divide a flat face"),
        };
        told.push(format!(
            "{}: {what}, because another view shows the edge there going straight on",
            v.called()
        ));
    }
    told
}
