//! Holes beside the axis of a turned part (#201), such as one in its flange: the view of an end shows them as circles beside the
//! middle. The part is turned without them, and then each is cut along the axis. Only a hole that the sheet calls THRU, whose place
//! has its sizes, that cuts no other edge, and whose walls are drawn when it can go through more than one flange; all else stays a
//! question.
//! Provenance: original code; plane geometry. The rule is docs/decisions/201-axis-holes.md.

use super::angles::Angles;
use super::chamfers::Edge;
use super::corners::Side;
use super::floors::HOW_MANY;
use super::given::Sizes;
use super::lack::Lack;
use super::num::Num;
use super::page::{Arc, Group, Line, P, TOUCH, View, circle, dist, near};
use super::places::{AGREE, NO_SIZE, apart};
use super::plan::Plan;
use super::steps::{Cut, How, Script};
use super::turned::{turned, turned_view};
use super::{Draft, Given, Res, Stop, stop};
use crate::file::Kind;

pub const OFF_THE_MIDDLE: &str = "a diameter off the middle of a turned part";
/// Points: a hole that is so near to the height of the axis is drawn at it.
const EVEN: f64 = 0.2;
/// Points: a size is marked so near to the middle of its hole.
const MARK: f64 = 0.4;

/// Whether this circle lies beside the middle of an end view, within its outside.
fn is_beside(c: &Arc, middle: &Arc) -> bool {
    let off = dist(c.centre, middle.centre);
    off > 1.0 && c.whole() && off + c.radius < middle.radius - TOUCH
}

/// The outside of a view that has nothing but whole circles.
fn outside(v: &View) -> Option<Arc> {
    let round = v.lines.is_empty() && v.arcs.iter().all(Arc::whole);
    widest(&v.arcs).filter(|_| round)
}

fn widest(arcs: &[Arc]) -> Option<Arc> {
    let all = arcs.iter().copied();
    all.max_by(|a, b| a.radius.total_cmp(&b.radius))
}

/// The circles of the view of an end without the holes beside the axis.
pub fn about_the_axis(arcs: &[Arc]) -> impl Iterator<Item = &Arc> {
    let outside = widest(arcs);
    let beside = move |c: &Arc| outside.is_some_and(|o| is_beside(c, &o));
    arcs.iter().filter(move |c| !beside(c))
}

/// The views without the holes beside the axis, and these holes, each with the number of its view.
fn without(views: &[View]) -> (Vec<View>, Vec<(usize, Arc)>) {
    let mut clean = views.to_vec();
    let mut holes = Vec::new();
    for (n, v) in clean.iter_mut().enumerate() {
        let Some(outside) = outside(v) else {
            continue;
        };
        let its = v.arcs.iter().filter(|c| is_beside(c, &outside));
        holes.extend(its.map(|c| (n, *c)));
        v.arcs.retain(|c| !is_beside(c, &outside));
        v.dashed_arcs.retain(|c| !is_beside(c, &outside));
    }
    (clean, holes)
}

/// The number of the view from the side of a turned part. `beside`: only of one with holes beside its axis.
pub fn side_of(views: &[View], beside: bool) -> Res<Option<usize>> {
    if !beside {
        return Ok(turned_view(views));
    }
    let (clean, holes) = without(views);
    let side = turned_view(&clean).filter(|_| !holes.is_empty());
    side.map(Some).ok_or_else(|| stop(OFF_THE_MIDDLE, ""))
}

/// Whether a diameter is that of a circle beside the middle of a view: the side view is not where it is measured.
pub fn is_at_a_hole(views: &[View], s: &Given) -> bool {
    circle(&s.points).is_some_and(|(c, r)| without(views).1.iter().any(|(_, a)| is_at(a, c, r)))
}

fn is_at(hole: &Arc, centre: P, radius: f64) -> bool {
    dist(hole.centre, centre) < TOUCH && near(hole.radius, radius, TOUCH)
}

/// The part as it was built before, or when there is none the one with holes beside its axis. The question is the one of the first
/// way, unless the other one knows what can be measured, or that a hole can go through one flange or through more.
pub fn either(sizes: &Sizes, made: impl Fn(Sizes) -> Res<Plan>) -> Res<Plan> {
    let first = match made(sizes.clone()) {
        Err(why) => why,
        plan => return plan,
    };
    let can = |s: &Stop| !matches!(s.lack.as_deref(), None | Some(Lack::Not(_)));
    let known = |s: &Stop| can(s) || s.rule == HOW_MANY;
    // What is taken without asking anybody goes before a round, which needs a yes.
    let by_itself = can(&first) && !matches!(first.lack.as_deref(), Some(Lack::Round(..)));
    let mut beside = sizes.clone();
    beside.beside_axis = true;
    match made(beside) {
        Err(other) if known(&other) && !by_itself => Err(other),
        Err(_) => Err(first),
        plan => plan,
    }
}

struct Hole {
    view: usize,
    arc: Arc,
    given: Given,
    /// How far it is from the axis on the paper: to the right, and up.
    at: [Num; 2],
    /// Its two walls in the view from the side, as far as they are drawn there.
    walls: [Vec<Line>; 2],
}

impl Hole {
    /// Whether nothing shows through how many walls of the part it goes: its line leaves the material and enters it again, as
    /// between two flanges, and not each piece of the material has both walls of the hole drawn.
    fn is_open(&self, along: &[([f64; 2], Vec<f64>)]) -> bool {
        let off = self.at[0].value.hypot(self.at[1].value);
        let is_solid = |edges: &[f64]| edges.iter().filter(|r| **r > off).count() % 2 == 1;
        let solid = along.iter().filter(|(_, edges)| is_solid(edges));
        let pieces: Vec<[f64; 2]> = solid.map(|p| p.0).collect();
        let shown = |[low, high]: &[f64; 2]| {
            self.walls.iter().all(|wall| {
                let mut its = wall.iter().map(|(a, b)| [a[0].min(b[0]), a[0].max(b[0])]);
                its.any(|w| w[0] < low + TOUCH && w[1] > high - TOUCH)
            })
        };
        let is_gap = pieces.windows(2).any(|p| !near(p[0][1], p[1][0], TOUCH));
        is_gap && !pieces.iter().all(shown)
    }
}

/// How far a hole is from the axis along the paper's k: by its size, or nothing when it is drawn at the height of the axis. The
/// sizes that say it are taken out.
fn offset(k: usize, hole: &Arc, axis: P, sizes: &mut Vec<Given>) -> Res<Num> {
    let (from, to) = (axis[k], hole.centre[k]);
    if near(from, to, EVEN) {
        return Ok(Num::zero());
    }
    let says = |s: &mut Given| match (s.kind, &s.points[..]) {
        (Kind::Length, &[p, q]) => {
            let ends = |a: P, b: P| near(a[k], from, MARK) && near(b[k], to, MARK);
            near(p[1 - k], q[1 - k], 0.3) && (ends(p, q) || ends(q, p))
        }
        _ => false,
    };
    let all: Vec<Given> = sizes.extract_if(.., says).collect();
    let Some(first) = all.first() else {
        return Err(stop(NO_SIZE, "the middle of the hole beside the axis"));
    };
    for other in &all {
        let off = first.num().sub(&other.num());
        if off.value.abs() > AGREE {
            return Err(apart(&off));
        }
    }
    // Up is where the page's y is small.
    let up = (to > from) == (k == 0);
    Ok(first.num().times(if up { 1.0 } else { -1.0 }))
}

/// Whether an edge that runs along the part, or aslant, lies as far from the axis as the hole does. An edge across it is cut.
fn meets(side: &View, middle: f64, off: f64, radius: f64) -> bool {
    let is = |(a, b): &Line| {
        let far = [a, b].map(|p| (p[1] - middle).abs());
        let within =
            far[0].max(far[1]) > off - radius - TOUCH && far[0].min(far[1]) < off + radius + TOUCH;
        !near(a[0], b[0], 0.05) && within
    };
    side.lines.iter().chain(&side.dashed).any(is)
}

/// The same as `turned`, with the holes beside the axis, if there are any.
pub fn turned_with_holes(
    groups: &[Group],
    views: &[View],
    at: usize,
    sizes: &[Given],
    known: (&[Edge], &Angles),
) -> Res<Draft> {
    let (mut clean, found) = without(views);
    let (mut rest, mut holes) = (sizes.to_vec(), Vec::<Hole>::new());
    let middle = (views[at].y0 + views[at].y1) / 2.0;
    for (view, arc) in found {
        let is = |s: &mut Given| {
            let there = circle(&s.points).filter(|_| s.kind == Kind::Diameter);
            there.is_some_and(|(c, r)| is_at(&arc, c, r))
        };
        let its: Vec<Given> = rest.extract_if(.., is).collect();
        let [given] = &its[..] else {
            return Err(stop("a round without a size", ""));
        };
        let plain = given.count == 1 && !given.wider && given.depth.is_none();
        if !given.through || !plain || given.tap.is_some() || given.other.is_some() {
            return Err(stop(OFF_THE_MIDDLE, &given.name()));
        }
        let axis = outside(&views[view]).map_or(arc.centre, |c| c.centre);
        let mut along = |k: usize| offset(k, &arc, axis, &mut rest);
        let place = [along(0)?, along(1)?];
        let y = middle + arc.centre[1] - axis[1];
        let walls = [y - arc.radius, y + arc.radius].map(|y| {
            let its = |(a, b): &mut Line| near(a[1], y, TOUCH) && near(b[1], y, TOUCH);
            clean[at].dashed.extract_if(.., its).collect()
        });
        holes.push(Hole {
            view,
            arc,
            given: given.clone(),
            at: place,
            walls,
        });
    }
    let mut script = Script::new(sizes);
    let mut told = Vec::new();
    for (n, h) in holes.iter().enumerate() {
        let axis = outside(&views[h.view]).map_or(h.arc.centre, |c| c.centre);
        let off = dist(h.arc.centre, axis);
        let two = |o: &Hole| dist(o.arc.centre, h.arc.centre) < o.arc.radius + h.arc.radius;
        if meets(&clean[at], middle, off, h.arc.radius) || holes[..n].iter().any(two) {
            return Err(stop(OFF_THE_MIDDLE, &h.given.name()));
        }
        let name = format!("hole {} beside the axis", n + 1);
        let round = Side::Circle(h.at.clone(), h.given.num().times(0.5));
        let all = Cut::Through([Num::zero(), Num::zero()]);
        script.extrude(views[h.view].role, &[round], &all, How::Cut, &name);
        let far = h.at.iter().filter(|a| a.value != 0.0);
        let far: Vec<String> = far.map(|a| a.times(a.value.signum()).text()).collect();
        told.push(format!(
            "a hole {} through, {} beside the axis",
            h.given.name(),
            far.join(" and ")
        ));
    }
    let mut draft = turned(groups, &clean, at, &rest, known)?;
    if let Some(h) = holes.iter().find(|h| h.is_open(&draft.along)) {
        return Err(stop(HOW_MANY, &h.given.name()));
    }
    // What each size of a hole measures (#154).
    for (n, h) in (1..).zip(&holes) {
        draft
            .roles
            .insert(h.given.size, format!("hole_{n}_diameter"));
        let far = h.at.iter().filter(|a| a.value != 0.0);
        for size in far.filter_map(|a| a.times(a.value.signum()).only()) {
            draft.roles.insert(size, format!("hole_{n}_from_axis"));
        }
    }
    draft.will.extend(told);
    draft.steps.extend(script.steps);
    draft.tolerated.extend(script.tolerated);
    Ok(draft)
}
