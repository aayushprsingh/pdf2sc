//! A turned part that the sheet shows in another way than the builder of turned parts expects (#188): standing, with the view of
//! its end anywhere on the sheet, or with diameters that have no sign. Each way to read it is redrawn as that builder has it, lying
//! and in line, and goes through all of its checks. Only a way that explains the lines and the sizes makes a part, and what was
//! taken for it is told. When two ways make two parts, the question stays.
//! Provenance: original code; plane geometry. The rule is docs/decisions/188-turned-readings.md.

use super::axis_holes::about_the_axis;
use super::given::{Sizes, Turn};
use super::num::sizes_in;
use super::page::{Arc, Bounds, Group, Line, P, TOUCH, View, bounds, dist, near};
use super::plan::{Plan, Which};
use super::unplaced::marks;
use super::views::Chosen;
use super::which_end::of_chosen;
use super::{Given, Res, stop};
use crate::file::{File, Kind};

/// How the text of `assumed` about such a diameter ends. The importer and the page mark its size by it.
pub const NO_SIGN: &str = "is taken as a diameter: it goes across the middle from edge to edge, and no sign for a diameter was read beside it";
/// The view of the end stands anywhere.
pub const ANYWHERE: &str =
    "the view with the circles shows the end of the part, though it does not stand in line with it";
/// The builder of the panel has every turned part lying. The importer stands it up.
pub const LIES: &str = "it lies along X in the design, and is drawn standing";
/// A way to read the sheet that is none. Nobody sees it: the first question stays.
pub const NOT_SO: &str = "the sheet is not to be read so";
/// Views of a turned part: from its side, and from its two ends.
const MOST: usize = 3;
/// Points: how far the marks of a size may be from the edges that they mean.
const MARK: f64 = 1.0;
/// Points: between the sheet and a view that is moved beside it.
const APART: f64 = 50.0;

/// The sheet as the builder of turned parts has it.
pub struct Reading {
    pub views: Vec<View>,
    pub groups: Vec<Group>,
    /// The lines that belong to no view.
    pub loose: Group,
    pub page: Bounds,
    pub told: Vec<String>,
    /// The drawing shows the part standing.
    pub stands: bool,
}

/// What was taken for a round part that its sheet does not say.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Round {
    /// The lengths that are taken as diameters.
    pub signs: Vec<usize>,
    /// The circles stand out of line with the side, and are taken as its end.
    pub end: bool,
}

impl Round {
    /// From the texts of `assumed`. None when nothing was taken.
    pub fn taken(assumed: &[String]) -> Option<Round> {
        let signs = assumed.iter().filter(|t| t.ends_with(NO_SIGN));
        let signs: Vec<usize> = signs.filter_map(|t| sizes_in(t).next()).collect();
        let end = assumed.iter().any(|t| t == ANYWHERE);
        (end || !signs.is_empty()).then_some(Round { signs, end })
    }
}

/// Where a piece of the sheet goes: a turn, and then so far.
struct Way {
    turn: Turn,
    by: P,
}

impl Way {
    fn at(&self, p: P) -> P {
        let p = self.turn.at(p);
        [p[0] + self.by[0], p[1] + self.by[1]]
    }

    fn line(&self, l: &Line) -> Line {
        (self.at(l.0), self.at(l.1))
    }

    fn arc(&self, c: &Arc) -> Arc {
        Arc {
            centre: self.at(c.centre),
            from: c.from + self.turn.by,
            ..*c
        }
    }

    fn view(&self, v: &View) -> View {
        let lines = |all: &[Line]| all.iter().map(|l| self.line(l)).collect::<Vec<_>>();
        let arcs = |all: &[Arc]| all.iter().map(|c| self.arc(c)).collect::<Vec<_>>();
        let mut out = View::new(lines(&v.lines), &arcs(&v.arcs));
        (out.dashed, out.middles) = (lines(&v.dashed), lines(&v.middles));
        out.dashed_arcs = arcs(&v.dashed_arcs);
        out
    }
}

fn box_of(v: &View) -> Bounds {
    [v.x0, v.y0, v.x1, v.y1]
}

fn middle(v: &View) -> P {
    [(v.x0 + v.x1) / 2.0, (v.y0 + v.y1) / 2.0]
}

fn gap(a: &Bounds, b: &Bounds) -> f64 {
    let along = |k: usize| (a[k] - b[k + 2]).max(b[k] - a[k + 2]).max(0.0);
    along(0).hypot(along(1))
}

/// Whether a view has nothing but whole circles, and all about one middle but for holes beside it.
fn is_end(v: &View) -> bool {
    let its = middle(v);
    let mut round = about_the_axis(&v.arcs);
    let whole = v.lines.is_empty() && !v.arcs.is_empty() && v.arcs.iter().all(Arc::whole);
    whole && round.all(|c| dist(c.centre, its) < TOUCH)
}

/// Whether what stands above the level middle of this view stands below it once more.
fn is_even(v: &View) -> bool {
    let axis = middle(v)[1];
    let over = |p: P| [p[0], 2.0 * axis - p[1]];
    let same = |(a, b): &Line, (p, q): &Line| {
        let is = |p: &P, q: &P| dist(over(*a), *p) < TOUCH && dist(over(*b), *q) < TOUCH;
        is(p, q) || is(q, p)
    };
    let twice = |l: &Line| v.lines.iter().any(|other| same(l, other));
    // An edge across the part can be drawn in pieces.
    let across = |(a, b): &Line| near(a[0], b[0], TOUCH);
    v.lines.iter().all(|l| across(l) || twice(l))
}

/// The view that a place of the sheet belongs to: the nearest.
fn nearest(spots: &[P], views: &[View]) -> usize {
    let mine = bounds(spots);
    let far = |i: &usize| gap(&mine, &box_of(&views[*i]));
    let all = 0..views.len();
    all.min_by(|a, b| far(a).total_cmp(&far(b))).unwrap_or(0)
}

/// Whether the two marks of a length lie at both sides of the middle of a view, on a line across it, or through the middle of the
/// circles of an end; and where that middle is.
fn across(p: P, q: P, v: &View, is_side: bool) -> Option<P> {
    let half = dist(p, q) / 2.0;
    let its = middle(v);
    let at = [(p[0] + q[0]) / 2.0, (p[1] + q[1]) / 2.0];
    if is_side {
        let edge = |l: &Line| [l.0, l.1].iter().any(|e| near(its[1] - e[1], half, MARK));
        let upright = near(p[0], q[0], MARK) && near(at[1], its[1], MARK);
        let seen = v.lines.iter().chain(&v.dashed).any(edge);
        return (upright && seen).then_some([at[0], its[1]]);
    }
    let round = v.arcs.iter().chain(&v.dashed_arcs);
    let is = |c: &Arc| near(c.radius, half, MARK);
    // Its dimension line runs through the middle, or stands beside the view, level or upright.
    let through = dist(at, its) < MARK;
    let beside = (0..2).any(|k| near(p[k], q[k], MARK) && near(at[1 - k], its[1 - k], MARK));
    let mut round = round.filter(|c| is(c));
    ((through || beside) && round.next().is_some()).then_some(its)
}

/// The view that a size is for: where its marks go across a middle, and else the nearest.
fn whose(points: &[P], views: &[View], side: usize) -> usize {
    let near_by = nearest(points, views);
    let &[p, q] = points else { return near_by };
    let is = |i: &usize| across(p, q, &views[*i], *i == side).is_some();
    if is(&near_by) {
        return near_by;
    }
    (0..views.len()).find(is).unwrap_or(near_by)
}

/// A length across the part from edge to edge is a diameter of it. With words beside it that the builder does not know, such as
/// "square", it can be something else.
fn as_diameter(s: &mut Given, views: &[View], side: usize) -> bool {
    let (Kind::Length, &[p, q]) = (s.kind, s.points.as_slice()) else {
        return false;
    };
    let all = views.iter().enumerate();
    let Some(at) = all
        .filter_map(|(i, v)| across(p, q, v, i == side))
        .next()
        .filter(|_| s.count == 1 && s.centered.is_none() && s.other.is_none())
    else {
        return false;
    };
    s.kind = Kind::Diameter;
    s.points = marks(at, dist(p, q) / 2.0);
    true
}

/// The `n`-th way to read these views as those of a turned part: which of them is the one from the side, and whether it stands. The
/// sizes go with their views.
pub fn reading(
    n: usize,
    (groups, loose): (&[Group], &Group),
    views: &[View],
    page: Bounds,
    all: &mut Sizes,
) -> Res<Reading> {
    let not = || stop(NOT_SO, "");
    if views.len() > MOST || n >= 2 * views.len() {
        return Err(not());
    }
    let (side, stands) = (n / 2, n % 2 == 1);
    // What stands at the bottom comes to the left: there the part begins.
    let turn = || Turn::new(if stands { 90.0 } else { 0.0 });
    let base = Way {
        turn: turn()?,
        by: [0.0, 0.0],
    };
    let from_side = base.view(&views[side]);
    let is_round = |(i, v): (usize, &View)| i == side || is_end(v);
    if !from_side.arcs.is_empty() || !views.iter().enumerate().all(is_round) || !is_even(&from_side)
    {
        return Err(not());
    }
    // Something has to say that the part is round.
    let has_sign = all.used.iter().any(|s| s.kind == Kind::Diameter);
    if views.len() == 1 && !has_sign {
        return Err(not());
    }
    let [axis, high] = [middle(&from_side)[1], from_side.size()[1] / 2.0];
    let turned_page = bounds(&[base.at([page[0], page[1]]), base.at([page[2], page[3]])]);
    let mut out = Reading {
        views: Vec::new(),
        groups: Vec::new(),
        loose: Group::default(),
        page: turned_page,
        told: Vec::new(),
        stands,
    };
    let mut ways = Vec::new();
    for (i, v) in views.iter().enumerate() {
        let v = base.view(v);
        let mut by = [0.0, 0.0];
        if i != side {
            if !near(v.size()[1] / 2.0, high, MARK) {
                return Err(not());
            }
            let beside = v.x1 < from_side.x0 || from_side.x1 < v.x0;
            if !beside || !near(middle(&v)[1], axis, MARK) {
                // Beside the whole sheet it comes to lie on nothing else.
                let wide = turned_page[2] - turned_page[0] + APART;
                let left = v.x1 < from_side.x0;
                by = [if left { -wide } else { wide }, axis - middle(&v)[1]];
                if !out.told.iter().any(|t| t == ANYWHERE) {
                    out.told.push(ANYWHERE.into());
                }
            }
        }
        ways.push(Way { turn: turn()?, by });
    }
    out.views = ways.iter().zip(views).map(|(w, v)| w.view(v)).collect();
    let moved = |g: &Group| Group {
        lines: g
            .lines
            .iter()
            .map(|l| ways[nearest(&[l.0, l.1], views)].line(l))
            .collect(),
        arcs: g
            .arcs
            .iter()
            .map(|c| ways[nearest(&c.extremes(), views)].arc(c))
            .collect(),
        ..*g
    };
    out.groups = groups.iter().map(moved).collect();
    out.loose = moved(loose);
    let standing: Vec<View> = views.iter().map(|v| base.view(v)).collect();
    let go = |points: &mut Vec<P>| {
        let turned: Vec<P> = points.iter().map(|p| base.at(*p)).collect();
        let way = &ways[whose(&turned, &standing, side)];
        points.iter_mut().for_each(|p| *p = way.at(*p));
    };
    let aside = all.aside.iter_mut().map(|a| &mut a.0);
    let given = all.used.iter_mut().chain(aside);
    for s in given.chain(&mut all.angles.all).chain(&mut all.thick) {
        go(&mut s.points);
        if as_diameter(s, &out.views, side) {
            out.told.push(format!("{} {NO_SIGN}", s.name()));
        }
    }
    all.threads.iter_mut().for_each(|t| go(&mut t.points));
    Ok(out)
}

/// The plan of the sheet as it stands, or when there is none the one part that the other ways to read it make. When these make none,
/// or two that are not the same, the question is the first one.
pub fn another_way(file: &File, mut chosen: Chosen, which: Which) -> Res<Plan> {
    let why = match of_chosen(file, &chosen, which) {
        Ok(plan) => return Ok(plan),
        Err(why) => chosen.question(why),
    };
    // What the person calls a flat plate is no turned part, and a no to this question is one to each other way.
    if file.plate.is_some() || file.not_round {
        return Err(why);
    }
    let steps = |p: &Plan| serde_json::to_string(&p.steps).ok();
    let mut found: Option<Plan> = None;
    for n in 0..2 * MOST {
        chosen.reading = Some(n);
        let Ok(plan) = of_chosen(file, &chosen, which) else {
            continue;
        };
        if found.as_ref().is_some_and(|f| steps(f) != steps(&plan)) {
            return Err(why);
        }
        found = found.or(Some(plan));
    }
    found.ok_or(why)
}
