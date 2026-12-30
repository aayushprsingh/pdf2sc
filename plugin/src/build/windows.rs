//! Windows inside of a view: closed loops of lines and rounds that do not touch its outline, such as a slot
//! or the hollow of a square tube. That one goes through has to be shown by another view.
//! Provenance: original code, the same rules as tools/roundtrip/windows.py of this repository.

use super::outer::{Corner, Loop, Pieces, outer_loop, split};
use super::page::{Arc, Line, P, View, dist, near};
use super::places::Solver;
use super::sides::{runs, toward};
use super::{Res, stop};
use std::collections::BTreeMap;

pub const NOT_THROUGH: &str = "a window that is not shown to go through";
const POCKET: &str = "a window that could be a pocket: its lines are also those of something else";

pub struct Window {
    pub lines: Vec<Line>,
    pub arcs: Vec<Arc>,
    pub outline: Loop,
    /// Left, top, right, bottom.
    bounds: [f64; 4],
}

impl Window {
    fn new(lines: Vec<Line>, arcs: Vec<Arc>, of: &View) -> Res<Self> {
        let mut view = View::new(lines, &arcs);
        view.role = of.role;
        view.arcs = arcs; // as they are in the view: their sizes are known by their numbers there
        Ok(Window {
            bounds: [view.x0, view.y0, view.x1, view.y1],
            outline: outer_loop(&view)?,
            lines: view.lines,
            arcs: view.arcs,
        })
    }

    /// Its outermost points: left, right, above and below.
    fn sides(&self) -> [P; 4] {
        let mut spots: Vec<P> = self.lines.iter().flat_map(|(a, b)| [*a, *b]).collect();
        spots.extend(self.arcs.iter().flat_map(Arc::extremes));
        let least = |k: usize, sign: f64| {
            let by = |a: &&P, b: &&P| (a[k] * sign).total_cmp(&(b[k] * sign));
            spots.iter().min_by(by).copied().unwrap_or_default()
        };
        [least(0, 1.0), least(0, -1.0), least(1, 1.0), least(1, -1.0)]
    }
}

/// Which corners hang together.
fn heaps(pieces: &Pieces) -> Vec<usize> {
    let mut of: Vec<usize> = (0..pieces.corners.len()).collect();
    for &(i, k, _) in &pieces.all {
        let (a, b) = (of[i], of[k]);
        if a != b {
            of.iter_mut().filter(|n| **n == a).for_each(|n| *n = b);
        }
    }
    of
}

/// The names of the heaps that hang on an outline.
fn on_outline(pieces: &Pieces, heap: &[usize], outline: &Loop) -> Vec<usize> {
    let all = outline.corners().iter();
    all.filter_map(|c| pieces.near(c.at).map(|i| heap[i]))
        .collect()
}

/// The numbers of the arcs that hang on the outline of a view. The others are in closed loops of their own, and those are windows.
pub fn arcs_on_outline(view: &View, outline: &Loop) -> Vec<usize> {
    let pieces = split(view);
    let heap = heaps(&pieces);
    let outer = on_outline(&pieces, &heap, outline);
    let hangs = pieces.all.iter().filter(|p| outer.contains(&heap[p.0]));
    hangs.filter_map(|p| Some(view.arcs[p.2?].id)).collect()
}

/// The windows of a view. What hangs on its outline is not looked at here.
pub fn windows_of(view: &View, outline: &Loop) -> Res<Vec<Window>> {
    let pieces = split(view);
    let heap = heaps(&pieces);
    let outer = on_outline(&pieces, &heap, outline);
    let mut found: BTreeMap<usize, Vec<(usize, usize, Option<usize>)>> = BTreeMap::new();
    for &(i, k, n) in &pieces.all {
        if !outer.contains(&heap[i]) {
            found.entry(heap[i]).or_default().push((i, k, n));
        }
    }
    let mut out = Vec::new();
    for (name, mine) in found {
        let ends: Vec<usize> = mine.iter().flat_map(|(i, k, _)| [*i, *k]).collect();
        let twice = |e: &usize| ends.iter().filter(|x| *x == e).count() == 2;
        if !ends.iter().all(twice) {
            return Err(stop(
                "lines inside a view that form no closed window",
                view.called(),
            ));
        }
        let here =
            |l: &&Line| dist(l.0, l.1) >= 0.05 && pieces.near(l.0).is_some_and(|i| heap[i] == name);
        let lines = view.lines.iter().filter(here).copied().collect();
        let arcs = mine.iter().filter_map(|(_, _, n)| n.map(|n| view.arcs[n]));
        out.push(Window::new(lines, arcs.collect(), view)?);
    }
    let own = outline.arcs();
    let circles = view
        .arcs
        .iter()
        .filter(|c| c.whole() && !own.contains(&c.id))
        .map(|c| {
            let ([x, y], r) = (c.centre, c.radius);
            [x - r, y - r, x + r, y + r]
        });
    let all: Vec<[f64; 4]> = out.iter().map(|w| w.bounds).chain(circles).collect();
    for (i, w) in out.iter().enumerate() {
        let meets = |b: &[f64; 4]| (0..2).all(|k| w.bounds[k] < b[k + 2] && b[k] < w.bounds[k + 2]);
        if all.iter().enumerate().any(|(k, b)| k != i && meets(b)) {
            return Err(stop("something inside of a window", view.called()));
        }
    }
    Ok(out)
}

/// Where a line across a view, at `value` along the paper's k, meets its outer loop: the other
/// coordinates, sorted.
pub fn crossings(of: &Loop, k: usize, value: f64) -> Vec<f64> {
    let all: &[Corner] = match of {
        Loop::Circle(c) => {
            let off = value - c.centre[k];
            let half = (c.radius * c.radius - off * off).max(0.0).sqrt();
            return vec![c.centre[1 - k] - half, c.centre[1 - k] + half];
        }
        Loop::Corners(all) => all,
    };
    let mut out = Vec::new();
    for (i, c) in all.iter().enumerate() {
        let mut steps = vec![c.at, all[(i + 1) % all.len()].at];
        if let Some(arc) = c.arc {
            let share = |n: u32| f64::from(if c.forward { n } else { 24 - n }) / 24.0;
            steps = (0..=24).map(|n| arc.at(arc.sweep * share(n))).collect();
        }
        for pair in steps.windows(2) {
            let (a, b) = (pair[0], pair[1]);
            if (a[k] < value) != (b[k] < value) {
                out.push(a[1 - k] + (b[1 - k] - a[1 - k]) * (value - a[k]) / (b[k] - a[k]));
            }
        }
    }
    out.sort_by(f64::total_cmp);
    out
}

/// What another view shows of how deep a window is.
pub struct Deep {
    pub view: usize,
    /// The paper's way of the depth there.
    pub k: usize,
    /// Where the part begins and ends there.
    pub at: Vec<f64>,
    /// The places of the window's two sides.
    pub spots: [f64; 2],
}

pub fn depths(solver: &Solver, loops: &[Loop], view: usize, window: &Window) -> Vec<Deep> {
    let [left, right, up, down] = window.sides();
    let role = solver.views[view].role;
    let deep = toward(role).0;
    let mut out = Vec::new();
    for (i, w) in solver.views.iter().enumerate() {
        for k in 0..2 {
            if i == view || runs(w.role)[k].0 != deep {
                continue;
            }
            let (axis, sign) = runs(w.role)[1 - k];
            let j = usize::from(runs(role)[0].0 != axis);
            let low = match (k, sign > 0.0) {
                (1, true) => w.x0,
                (1, false) => w.x1,
                (_, true) => w.y0,
                (_, false) => w.y1,
            };
            let pair = [[left, right], [up, down]][j];
            let spots = pair.map(|p| low + sign * solver.on(view, j, p[j]).1);
            let at = crossings(&loops[i], 1 - k, (spots[0] + spots[1]) / 2.0);
            out.push(Deep {
                view: i,
                k,
                at,
                spots,
            });
        }
    }
    out
}

/// A window counts as open on both sides only when each of its sides that another view can show is a line
/// from end to end there. Such a line can belong to something else at the same place, and then a pocket
/// looks like a window. So one view more has to show that there is no floor, or one side has to be at a
/// place where nothing else is. A view without hidden lines of its own can lack the floor, when the sheet has some elsewhere.
/// `hatched`: the view that is a section.
pub fn goes_through(
    solver: &Solver,
    loops: &[Loop],
    hatched: Option<usize>,
    view: usize,
    window: usize,
    windows: &[Window],
) -> Res<()> {
    let has_hidden = solver.views.iter().any(View::shows_hidden);
    let closed = || stop(NOT_THROUGH, solver.views[view].called());
    let mut doubt = Vec::new();
    for Deep {
        view: i,
        k,
        at,
        spots,
    } in depths(solver, loops, view, &windows[window])
    {
        let &[from, to] = at.as_slice() else { continue };
        let w = &solver.views[i];
        let lines: Vec<Line> = w.dashed.iter().chain(&w.lines).copied().collect();
        if !spots.iter().all(|s| covered(&lines, 1 - k, *s, from, to)) {
            return Err(closed());
        }
        let (low, high) = (spots[0].min(spots[1]), spots[0].max(spots[1]));
        let floor = |(a, b): &Line| {
            near(a[k], b[k], 0.05)
                && from + 0.5 < a[k]
                && a[k] < to - 0.5
                && covered(&lines, k, a[k], low, high)
        };
        let can_lack_it = has_hidden && !w.shows_hidden() && hatched != Some(i);
        doubt.push(
            (can_lack_it || lines.iter().any(floor)) && {
                let axis = runs(w.role)[1 - k].0;
                let others = places_along(solver, loops, axis, view, window, windows);
                let mine = spots.map(|s| solver.on(i, 1 - k, s).1);
                mine.iter()
                    .all(|m| others.iter().any(|o| near(*m, *o, super::page::TOUCH)))
            },
        );
    }
    if doubt.is_empty() {
        return Err(closed());
    }
    if doubt.iter().all(|d| *d) {
        return Err(stop(POCKET, solver.views[view].called()));
    }
    Ok(())
}

/// Whether a closed loop is the plan of something that stands up: every other view that shows how high the part is there
/// shows it higher than right beside the loop, on both sides. Such a rib is made by the outlines already.
pub fn stands_up(solver: &Solver, loops: &[Loop], view: usize, window: &Window) -> bool {
    let sign = toward(solver.views[view].role).1;
    let all = depths(solver, loops, view, window);
    let rises = |d: &Deep| {
        let up = sign * runs(solver.views[d.view].role)[d.k].1;
        let top = |at: &[f64]| at.iter().map(|v| v * up).max_by(f64::total_cmp);
        let beside = |spot: f64, other: f64| {
            let out = spot + 1.5 * (spot - other).signum();
            top(&crossings(&loops[d.view], 1 - d.k, out))
        };
        let [a, b] = d.spots;
        let mine = top(&d.at);
        let lower = |t: Option<f64>| t.zip(mine).is_none_or(|(t, m)| t < m - 0.5);
        lower(beside(a, b)) && lower(beside(b, a))
    };
    !all.is_empty() && all.iter().all(rises)
}

/// Do lines at `value` along the paper's k run from `low` to `high` together, without a gap?
pub fn covered(lines: &[Line], k: usize, value: f64, low: f64, high: f64) -> bool {
    let mut pieces: Vec<[f64; 2]> = lines
        .iter()
        .filter(|(a, b)| near(a[k], value, 0.5) && near(b[k], value, 0.5))
        .map(|(a, b)| [a[1 - k].min(b[1 - k]), a[1 - k].max(b[1 - k])])
        .collect();
    pieces.sort_by(|a, b| a[0].total_cmp(&b[0]).then(a[1].total_cmp(&b[1])));
    let mut low = low;
    for [a, b] in pieces {
        if a > low + 0.8 {
            break;
        }
        low = low.max(b);
    }
    low > high - 0.8
}

/// The places along an axis where something else has a side: corners of outlines, rounds and other windows
/// of this view. Not the outer ends of the part.
fn places_along(
    solver: &Solver,
    loops: &[Loop],
    axis: usize,
    view: usize,
    window: usize,
    windows: &[Window],
) -> Vec<f64> {
    let mut out = Vec::new();
    for (i, w) in solver.views.iter().enumerate() {
        for j in 0..2 {
            if runs(w.role)[j].0 != axis {
                continue;
            }
            let circles = w.arcs.iter().filter(|c| c.whole());
            let mut here: Vec<f64> = circles
                .flat_map(|c| [c.centre[j] - c.radius, c.centre[j] + c.radius])
                .collect();
            here.extend(loops[i].corners().iter().map(|c| c.at[j]));
            if i == view {
                let others = windows.iter().enumerate().filter(|(n, _)| *n != window);
                here.extend(others.flat_map(|(_, x)| x.sides().map(|p| p[j])));
            }
            out.extend(here.into_iter().map(|p| solver.on(i, j, p).1));
        }
    }
    out
}
