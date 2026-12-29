//! True places from the confirmed sizes: each line and middle of the views gets its place along x, y or z
//! only from them, walking from one to the next. The scale of the paper is never used for a size here: what lines measure comes
//! from assume.rs, as a size with a mark.
//! Provenance: original code, the same rules as tools/roundtrip/places.py of this repository.

use super::lack::Open;
use super::num::{Num, sizes_in};
use super::over_round::ends_at;
use super::page::{Arc, P, View, dist, near};
use super::sides::{place_on, runs};
use super::{Gap, Given, Res, Stop, measured, stop};
use crate::file::Kind;
use std::collections::BTreeSet;
use std::f64::consts::{FRAC_PI_2, TAU};

/// mm: two ways to one place may differ by this, from rounding on the sheet.
pub const AGREE: f64 = 0.004;

pub const NO_SIZE: &str = "a place without a size";
/// So little apart, in mm, two ways to one place can be from rounded numbers or a tolerance, and no size has to be wrong.
const ROUNDED: f64 = 0.05;
pub const NEARLY: &str = "sizes that add up only nearly, as after rounding";

/// A circle or an arc of a view with its size.
#[derive(Clone)]
pub struct Round {
    pub arc: Arc,
    pub radius: Num,
    /// The size that it has.
    pub given: usize,
}

struct Step {
    from: usize,
    to: usize,
    by: Num,
}

#[derive(Default)]
struct Axis {
    /// Places on the page, counted from the lowest end of the part.
    marks: Vec<f64>,
    steps: Vec<Step>,
    at: Vec<Option<Num>>,
}

impl Axis {
    fn mark(&mut self, value: f64) -> usize {
        let known = self.marks.iter().position(|m| near(*m, value, 0.5));
        known.unwrap_or_else(|| {
            self.marks.push(value);
            self.marks.len() - 1
        })
    }

    /// The place of a mark. None also for a mark that came after the last `solve`, which `at` does not have yet.
    fn place(&self, mark: usize) -> Option<&Num> {
        self.at.get(mark)?.as_ref()
    }

    /// All marks that the steps join to this one.
    fn joined(&self, start: usize) -> BTreeSet<usize> {
        let mut all = BTreeSet::from([start]);
        loop {
            let before = all.len();
            for s in &self.steps {
                if all.contains(&s.from) || all.contains(&s.to) {
                    all.extend([s.from, s.to]);
                }
            }
            if all.len() == before {
                return all;
            }
        }
    }

    /// Places are counted from the lowest one of those that belong together: those with the lowest end of the part, which
    /// always needs a place, or else the most.
    fn solve(&mut self) -> Res<()> {
        self.at = vec![None; self.marks.len()];
        let heaps = (0..self.marks.len()).map(|i| self.joined(i));
        let ends = |heap: &BTreeSet<usize>| {
            heap.len() > 1 && heap.iter().any(|m| near(self.marks[*m], 0.0, 0.5))
        };
        let Some(mine) = heaps.max_by_key(|heap| (ends(heap), heap.len())) else {
            return Ok(());
        };
        let low = mine
            .into_iter()
            .min_by(|a, b| self.marks[*a].total_cmp(&self.marks[*b]));
        self.at[low.unwrap_or(0)] = Some(Num::zero());
        loop {
            let mut grown = false;
            for s in &self.steps {
                match (&self.at[s.from], &self.at[s.to]) {
                    (Some(a), None) => (self.at[s.to], grown) = (Some(a.add(&s.by)), true),
                    (None, Some(b)) => (self.at[s.from], grown) = (Some(b.sub(&s.by)), true),
                    (Some(a), Some(b)) => {
                        let off = a.add(&s.by).sub(b);
                        if off.value.abs() > AGREE {
                            return Err(apart(&off));
                        }
                    }
                    (None, None) => {}
                }
            }
            if !grown {
                return Ok(());
            }
        }
    }
}

/// Two ways to one place that differ by `off`: the sizes on these ways are named.
pub fn apart(off: &Num) -> Stop {
    let all: BTreeSet<usize> = sizes_in(&off.text()).collect();
    let named: Vec<String> = all.iter().map(|i| format!("{{{i}}}")).collect();
    let by = crate::measure::tidy(off.value.abs(), 3);
    let rule = if off.value.abs() <= ROUNDED {
        NEARLY
    } else {
        "sizes that do not add up"
    };
    stop(rule, &format!("{} differ by {by} mm", named.join(", ")))
}

pub struct Solver<'a> {
    pub views: &'a [View],
    pub sizes: &'a [Given],
    axes: [Axis; 3],
    /// (number of the view, round) of the arcs whose size was read.
    pub radii: Vec<(usize, Round)>,
    /// The same of the circles that only dashed lines show (behind.rs). They are in `radii` too.
    pub hidden: Vec<(usize, Round)>,
    /// The sizes of rounds that belong to an arc of a view.
    pub used: BTreeSet<usize>,
    /// What the sheet says about a place without a size of its own, and why that is not clear (follows.rs): the axis and
    /// how far along it.
    pub doubts: Vec<(usize, f64, Stop)>,
    /// What was taken for the slanted lengths (diagonal.rs).
    pub slanted: Vec<String>,
}

impl<'a> Solver<'a> {
    pub fn new(views: &'a [View], sizes: &'a [Given]) -> Res<Self> {
        let mut solver = Solver {
            views,
            sizes,
            axes: Default::default(),
            radii: Vec::new(),
            hidden: Vec::new(),
            used: BTreeSet::new(),
            doubts: Vec::new(),
            slanted: Vec::new(),
        };
        for s in sizes {
            let (Kind::Length, &[p, q]) = (s.kind, s.points.as_slice()) else {
                continue;
            };
            if solver.aslant(s)? {
                continue;
            }
            let k = usize::from(!near(p[1], q[1], 0.3));
            let view = solver
                .view_of(p, q, k)
                .ok_or_else(|| stop("a length that belongs to no view", &s.name()))?;
            let (axis, a) = solver.on(view, k, p[k]);
            let (_, b) = solver.on(view, k, q[k]);
            let by = s.num().times(if b > a { 1.0 } else { -1.0 });
            solver.step(axis, a, b, by);
        }
        Ok(solver)
    }

    /// From one place of an axis to another one it is so far.
    pub fn step(&mut self, axis: usize, a: f64, b: f64, by: Num) {
        let axis = &mut self.axes[axis];
        let (from, to) = (axis.mark(a), axis.mark(b));
        axis.steps.push(Step { from, to, by });
    }

    /// A place on the page along the paper's x (k = 0) or y (k = 1) of a view: (axis, how far along it).
    pub fn on(&self, view: usize, k: usize, value: f64) -> (usize, f64) {
        place_on(&self.views[view], k, value)
    }

    /// The view that a length belongs to: both of its ends stand at a line or a middle of it, or, where no view
    /// has that, at the outermost point of a round.
    pub fn view_of(&self, p: P, q: P, k: usize) -> Option<usize> {
        let has = |v: &View, value: f64| {
            let straight = |(a, b): &(P, P)| near(a[k], b[k], 0.05) && near(a[k], value, 0.4);
            let arc = |c: &Arc| near(c.centre[k], value, 0.4);
            v.lines
                .iter()
                .chain(&v.dashed)
                .chain(&v.middles)
                .chain(&v.axes)
                .any(straight)
                || v.arcs.iter().chain(&v.dashed_arcs).any(arc)
                || v.lines
                    .iter()
                    .any(|(a, b)| near(a[k], value, 0.4) || near(b[k], value, 0.4))
                || super::side_drill::between_dashed(v, k, value)
        };
        let away = |v: &View| {
            let (low, high, at) = if k == 0 {
                (v.y0, v.y1, p[1])
            } else {
                (v.x0, v.x1, p[0])
            };
            (low - at).max(at - high).max(0.0)
        };
        let over = |v: &View, value: f64| has(v, value) || ends_at(v, k, value);
        let nearest = |has: &dyn Fn(&View, f64) -> bool| {
            (0..self.views.len())
                .filter(|&i| has(&self.views[i], p[k]) && has(&self.views[i], q[k]))
                .min_by(|a, b| away(&self.views[*a]).total_cmp(&away(&self.views[*b])))
        };
        nearest(&has).or_else(|| nearest(&over))
    }

    /// The straight sides of a view that an arc runs into smoothly: along which way of the paper, and where.
    pub fn sides_at(&self, view: usize, c: &Arc) -> Vec<(usize, f64)> {
        let mut out = Vec::new();
        for (a, b) in &self.views[view].lines {
            for k in 0..2 {
                if !near(a[k], b[k], 0.05) || !near((a[k] - c.centre[k]).abs(), c.radius, 0.3) {
                    continue;
                }
                let ends = c.ends();
                if ends
                    .iter()
                    .any(|e| dist(*e, *a) < 0.8 || dist(*e, *b) < 0.8)
                {
                    out.push((k, a[k]));
                }
            }
        }
        out
    }

    /// A round that runs smoothly into a straight side: its middle lies one radius beside it.
    pub fn touch(&mut self, view: usize, round: &Round) {
        for (k, side) in self.sides_at(view, &round.arc) {
            let (axis, side) = self.on(view, k, side);
            let (_, middle) = self.on(view, k, round.arc.centre[k]);
            let sign = if middle > side { 1.0 } else { -1.0 };
            self.step(axis, side, middle, round.radius.times(sign));
        }
    }

    pub fn solve(&mut self) -> Res<()> {
        // Where no size runs along an axis, the part lies evenly about one middle, and that is the place to
        // count from. A round with another middle still has no size then.
        for (view, round) in &self.radii {
            for (k, at) in round.arc.centre.iter().enumerate() {
                let (axis, value) = place_on(&self.views[*view], k, *at);
                if self.axes[axis].marks.is_empty() {
                    self.axes[axis].mark(value);
                }
            }
        }
        self.axes.iter_mut().try_for_each(Axis::solve)
    }

    pub fn known(&self, axis: usize, value: f64) -> Option<&Num> {
        let axis = &self.axes[axis];
        let fits = |i: &usize| near(axis.marks[*i], value, 0.5);
        (0..axis.marks.len())
            .filter(fits)
            .find_map(|i| axis.place(i))
    }

    /// Whether sizes say how far these two places of an axis are apart.
    pub fn joined(&self, axis: usize, a: f64, b: f64) -> bool {
        let axis = &self.axes[axis];
        let marks = |value: f64| {
            let fits = move |i: &usize| near(axis.marks[*i], value, 0.5);
            (0..axis.marks.len()).filter(fits)
        };
        marks(a).any(|i| {
            let all = axis.joined(i);
            marks(b).any(|k| all.contains(&k))
        })
    }

    /// The outermost point of a round whose middle has a place: how far along the axis the middle is, and from there to here.
    fn outermost(&self, axis: usize, value: f64) -> Option<(f64, Num)> {
        for (v, round) in &self.radii {
            let c = &round.arc;
            for (j, sign) in [(0, 1.0), (0, -1.0), (1, 1.0), (1, -1.0)] {
                let angle = FRAC_PI_2 * (j as f64 + if sign > 0.0 { 0.0 } else { 2.0 });
                let (along, way) = runs(self.views[*v].role)[j];
                let there = self.on(*v, j, c.centre[j] + sign * c.radius).1;
                if along != axis
                    || (angle - c.from).rem_euclid(TAU) > c.sweep + 0.01
                    || !near(there, value, 0.5)
                {
                    continue;
                }
                let middle = self.on(*v, j, c.centre[j]).1;
                if self.known(axis, middle).is_some() {
                    return Some((middle, round.radius.times(sign * way)));
                }
            }
        }
        None
    }

    /// Joins the outermost point of a round to its middle, so that a step can begin there: `place` finds it, but no size
    /// leads there.
    pub fn join_round(&mut self, axis: usize, value: f64) {
        if self.known(axis, value).is_none()
            && let Some((middle, by)) = self.outermost(axis, value)
        {
            self.step(axis, middle, value, by);
        }
    }

    /// How many places the sizes lead to.
    pub fn reached(&self) -> usize {
        let all = self.axes.iter().flat_map(|a| &a.at);
        all.filter(|at| at.is_some()).count()
    }

    /// The axis and the true place of a place on the page, when a size leads there.
    pub fn place(&self, view: usize, k: usize, on_page: f64) -> Res<(usize, Num)> {
        let (axis, value) = self.on(view, k, on_page);
        if let Some(at) = self.known(axis, value) {
            return Ok((axis, at.clone()));
        }
        if let Some((middle, by)) = self.outermost(axis, value)
            && let Some(at) = self.known(axis, middle)
        {
            return Ok((axis, at.add(&by)));
        }
        let here = |d: &&(usize, f64, Stop)| d.0 == axis && near(d.1, value, 0.5);
        if let Some((.., why)) = self.doubts.iter().find(here) {
            return Err(why.clone());
        }
        let v = &self.views[view];
        let from = if k == 0 { v.x0 } else { v.y0 };
        let side = ["its left end", "its upper end"][k];
        let away = measured((on_page - from).abs());
        let about = format!("{}, {away} from {side}", v.called());
        let gap = self.gap(view, k, on_page);
        let end = gap.as_ref().map(|g| g.from[k]);
        let open = Open::Place {
            view,
            k,
            at: on_page,
            from: end.or_else(|| self.beside(view, k, on_page)),
        };
        Err(Stop {
            open: Some(open.into()),
            gap,
            ..stop(NO_SIZE, &about)
        })
    }

    /// The length that would give this place: from the nearer end of its view that has a place.
    fn gap(&self, view: usize, k: usize, on_page: f64) -> Option<Gap> {
        let v = &self.views[view];
        let ends = [
            [(v.x0, "left"), (v.x1, "right")],
            [(v.y0, "upper"), (v.y1, "lower")],
        ][k];
        let known = |end: &(f64, &str)| {
            let (axis, value) = self.on(view, k, end.0);
            !near(end.0, on_page, 0.5) && self.known(axis, value).is_some()
        };
        let away = |end: &(f64, &str)| (end.0 - on_page).abs();
        let known = ends.into_iter().filter(known);
        let (end, name) = known.min_by(|a, b| away(a).total_cmp(&away(b)))?;
        // Drawn through the round that has no place, or else through the middle of the view.
        let round = v.arcs.iter().find(|c| near(c.centre[k], on_page, 0.5));
        let middle = [(v.x0 + v.x1) / 2.0, (v.y0 + v.y1) / 2.0];
        let mut from = round.map_or(middle, |c| c.centre);
        let mut to = from;
        (from[k], to[k]) = (end, on_page);
        let end = format!("the {name} edge of {}", v.called());
        Some(Gap { from, to, end })
    }

    /// Every length has to lead to a place that the part goes by, or say once more how far two of them are apart.
    pub fn all_reached(&self) -> Res<()> {
        for axis in &self.axes {
            let lost = |s: &&Step| axis.place(s.from).is_none() || axis.place(s.to).is_none();
            if let Some(step) = axis.steps.iter().find(lost) {
                let by = step.by.text();
                let names = sizes_in(&by).map(|i| format!("{{{i}}}"));
                let names: Vec<String> = names.collect();
                return Err(stop(
                    "a size that no place of the part goes by",
                    &names.join(", "),
                ));
            }
        }
        Ok(())
    }
}
