//! Equal rounds in a file that rounds its places (#106). The radius that follows from a part of a circle is then off by more
//! than the places are, and for each round by another bit. When a count or TYP says how many are equal, they are taken for
//! equal, and that is said. When nobody says how many, it is asked, as for rounds that are drawn exactly alike (#127). Two radii
//! that can be told apart on the drawing stay two.
//! Provenance: original code.

use super::counts::is_counted;
use super::given::Sizes;
use super::page::{Arc, P, View, circle, dist, near};
use super::unplaced::{EQUAL, equal, is_round, own};
use super::{Given, measured};
use crate::file::{File, Kind};
use std::f64::consts::{FRAC_PI_3, PI, TAU};

/// Points: how far the ends of two equal rounds may differ in width.
const ENDS: f64 = 0.3;

/// How far the widest and the narrowest of all equal rounds may differ, as a share of the widest: less than R5 and R5.2. Rounds
/// less than `EQUAL` apart on the paper are one before this is asked.
const SPREAD: f64 = 0.03;

/// Points: the places of two arcs of one circle lie so near to it. It tells R20 from R20.4 at 3
/// points for a mm only on arcs of 1 radian or more; at 0.5 radians R20 and R21 are one. So the size is asked about.
const ON: f64 = 0.06;
/// A share of the radius: as far the radii of two such arcs are off, not more.
const OFF: f64 = 0.05;

/// The circle that both arcs are a part of, when the ends and the middle of each lie on it (#188). A short arc has a radius and a
/// middle that are off by much more than its places are.
pub fn one_circle(a: &Arc, b: &Arc) -> Option<(P, f64)> {
    if a.whole() || b.whole() {
        return None;
    }
    let places = |c: &Arc| [c.at(0.0), c.at(c.sweep / 2.0), c.at(c.sweep)];
    let (first, second) = (places(a), places(b));
    let (centre, radius) = circle(&[first[0], first[2], second[1]])?;
    let mut all = first.iter().chain(&second);
    let is_on = all.all(|p| near(dist(*p, centre), radius, ON));
    let fits = [a, b].iter().all(|c| near(c.radius, radius, OFF * radius));
    (is_on && fits).then_some((centre, radius))
}

/// The words behind the two radii: the importer asks for a look at the size then.
pub const ONE_MIDDLE: &str = " around one middle, which differ by ";

/// Whether this is the only size at the arc, and it counts for one.
fn alone_at(view: &View, sizes: &Sizes, s: &Given) -> Option<Arc> {
    let arc = *own(view, s)?;
    let at_it = |o: &&Given| is_round(o) && own(view, o).is_some_and(|a| a.id == arc.id);
    let one = sizes.used.iter().filter(at_it).count() == 1;
    (one && s.count == 1 && !s.typical).then_some(arc)
}

/// Gives the arcs without a size the circle of the one that has it, when they are parts of one. A size at each of them, or one
/// that counts for more, says already what holds for them. Returns what is told about that.
fn of_one_circle(view: &mut View, sizes: &Sizes) -> Vec<String> {
    let mut told = Vec::new();
    let rounds = || sizes.used.iter().filter(|s| is_round(s));
    for s in rounds() {
        let Some(first) = alone_at(view, sizes, s) else {
            continue;
        };
        let aside = sizes.aside.iter().map(|a| &a.0).filter(|s| is_round(s));
        let sized: Vec<usize> = rounds()
            .chain(aside)
            .filter_map(|o| Some(own(view, o)?.id))
            .collect();
        let another = |a: &&Arc| a.id != first.id;
        let mut others = view.arcs.iter().filter(another);
        let Some((centre, radius)) = others.find_map(|a| one_circle(&first, a)) else {
            continue;
        };
        // One circle for all of them.
        let is_on = |a: &&Arc| {
            let places = [0.0, a.sweep / 2.0, a.sweep].map(|by| dist(a.at(by), centre));
            !a.whole()
                && near(a.radius, radius, OFF * radius)
                && places.iter().all(|r| near(*r, radius, ON))
        };
        let all: Vec<Arc> = view
            .arcs
            .iter()
            .filter(another)
            .filter(is_on)
            .copied()
            .collect();
        // Another size that can be the one of these too: what holds is not clear then.
        let counted = |o: &&Given| o.count > 1 || o.typical;
        let mut more = rounds().filter(counted).filter_map(|o| own(view, o));
        let is_more = |a: &Arc| {
            all.iter()
                .any(|o| !a.whole() && near(a.radius, o.radius, EQUAL))
        };
        // One without a place finds its arc later (unplaced.rs).
        let nowhere = |o: &Given| o.kind == Kind::Radius && o.points.is_empty();
        if rounds().any(nowhere) || more.any(is_more) || all.iter().any(|a| sized.contains(&a.id)) {
            continue;
        }
        let off = |a: &Arc| (a.radius - first.radius).abs();
        let farthest = all.iter().max_by(|a, b| off(a).total_cmp(&off(b)));
        // Those that the file has with one radius and one middle need no word.
        let apart = |a: &Arc| dist(a.centre, first.centre);
        let middles = all.iter().map(apart).fold(0.0, f64::max);
        if let Some(other) = farthest.filter(|a| off(a) > EQUAL || middles > 0.3) {
            told.push(format!(
                "{} is for arcs of {} and {}{ONE_MIDDLE}{:.1} %; their middles are drawn {} apart",
                s.name(),
                measured(first.radius),
                measured(other.radius),
                100.0 * off(other) / first.radius,
                measured(middles)
            ));
        }
        for arc in &mut view.arcs {
            if arc.id != first.id && all.iter().all(|a| a.id != arc.id) {
                continue;
            }
            let [from, to] = arc
                .ends()
                .map(|p| (p[1] - centre[1]).atan2(p[0] - centre[0]));
            *arc = Arc {
                centre,
                radius,
                from,
                sweep: (to - from).rem_euclid(TAU),
                ..*arc
            };
        }
    }
    told
}

/// The less of its circle a round shows, the more its radius is off for the same slip of its ends. A whole circle has a good
/// radius in any file.
fn alike(a: &Arc, b: &Arc) -> bool {
    let sweep = a.sweep.min(b.sweep).clamp(FRAC_PI_3, PI);
    let by = ENDS / (2.0 * (sweep / 2.0).sin());
    !a.whole() && !b.whole() && near(a.radius, b.radius, by)
}

/// The rounds that are like this one, or like one of those.
fn group(view: &View, first: &Arc) -> Vec<Arc> {
    let mut out = vec![*first];
    let mut i = 0;
    while i < out.len() {
        let more = view.arcs.iter().filter(|a| alike(a, &out[i]));
        let more: Vec<Arc> = more
            .filter(|a| out.iter().all(|o| o.id != a.id))
            .copied()
            .collect();
        out.extend(more);
        i += 1;
    }
    out
}

fn one_radius(rounds: &[Arc]) -> bool {
    let all = || rounds.iter().map(|a| a.radius);
    let widest = all().fold(0.0, f64::max);
    near(widest, all().fold(widest, f64::min), SPREAD * widest)
}

/// What a size at a round says about its radius.
fn radius(s: &Given) -> f64 {
    let by = if s.kind == Kind::Diameter { 0.5 } else { 1.0 };
    by * s.value
}

fn middles(rounds: &[Arc]) -> usize {
    let mut out: Vec<P> = Vec::new();
    for a in rounds {
        if out.iter().all(|p| dist(*p, a.centre) > 0.3) {
            out.push(a.centre);
        }
    }
    out.len()
}

/// Whether another round lies inside of this one, about the same middle: then this one is the outer round of a wall, and its
/// radius follows from the wall (bent.rs).
fn is_outer(view: &View, arc: &Arc) -> bool {
    let inside = |a: &Arc| {
        let smaller = a.radius < arc.radius - EQUAL;
        !a.whole() && smaller && dist(a.centre, arc.centre) < 0.3
    };
    view.arcs.iter().any(inside)
}

/// Gives the rounds that a size counts for the radius of the one that it stands at. Returns what is told about that. So it does
/// for a size that nobody counted: round_sizes.rs then asks whether it is for all of them, and never takes that by itself. When
/// the drawing says that the size is there once, the others stay rounds without one.
pub fn level(views: &mut [View], sizes: &Sizes, file: &File) -> Vec<String> {
    let mut told: Vec<String> = Vec::new();
    for view in views.iter_mut() {
        told.extend(of_one_circle(view, sizes));
    }
    for s in &sizes.used {
        let said = s.typical || s.count > 1;
        if !is_round(s) || !said && is_counted(file, s.size) {
            continue;
        }
        let mut at = views.iter().enumerate();
        let Some((i, first)) = at.find_map(|(i, v)| Some((i, *own(v, s)?))) else {
            continue;
        };
        let view = &mut views[i];
        let all = group(view, &first);
        let n = middles(&all);
        let many = n > equal(view, &first, |_| true).len();
        // Another radius that one of them can have: what is equal is not clear then.
        let other = |o: &Given| {
            let its = own(view, o).is_some_and(|arc| all.iter().any(|a| a.id == arc.id));
            its || o.points.is_empty() && o.kind == Kind::Radius
        };
        // One for reference may say the same radius.
        let differs = |o: &Given| !near(radius(o), radius(s), 1e-6);
        let mut aside = sizes.aside.iter().map(|a| &a.0);
        let clear = !sizes.used.iter().any(|o| o.size != s.size && other(o))
            && !aside.any(|o| differs(o) && other(o));
        let outer = !said && all.iter().any(|a| is_outer(view, a));
        let miscounted = s.count > 1 && s.count as usize != n;
        if !many || !clear || outer || miscounted || !one_radius(&all) {
            continue;
        }
        for arc in &mut view.arcs {
            if all.iter().any(|a| a.id == arc.id) {
                arc.radius = first.radius;
            }
        }
        told.push(format!(
            "{} holds for {n} rounds that the file draws almost alike, as one does that rounds its places",
            s.name()
        ));
    }
    told
}

/// Whether a size at `own`, which counts for so many, can be the one of this equal round too. When there are exactly so many of
/// its own kind, whole circles or arcs, it is for them only: a hole says nothing about a corner of the same radius (#201).
pub fn can_be_for(view: &View, own: &Arc, count: u32, other: &Arc) -> bool {
    let one_kind = own.whole() == other.whole() || dist(own.centre, other.centre) < 0.3;
    near(own.radius, other.radius, EQUAL)
        && (one_kind || equal(view, own, |_| true).len() != count as usize)
}

/// Whether the equal rounds of a view are drawn in more than one width of line. That speaks against one size for all of them: one
/// can be only a mark (#201).
pub fn in_two_widths(view: &View, like: &Arc) -> bool {
    let equal = |a: &&Arc| a.whole() == like.whole() && near(a.radius, like.radius, EQUAL);
    let mut all = view.arcs.iter().filter(equal);
    all.any(|a| a.other != like.other)
}

pub fn by_typ(name: &str, n: usize) -> String {
    format!("{name} counts for {n} equal rounds of its view, because TYP stands beside it")
}

/// TYP at a round: it counts for all equal ones of its view that have no size of their own. Not when
/// they are drawn in two widths of line: it is a size at one of several then, and that is a question.
pub fn typical(views: &[View], sizes: &mut [Given], told: &mut Vec<String>) {
    for i in 0..sizes.len() {
        let s = &sizes[i];
        if !s.typical || s.count > 1 || !is_round(s) {
            continue;
        }
        let Some((view, arc)) = views.iter().find_map(|v| Some((v, own(v, s)?))) else {
            continue;
        };
        if in_two_widths(view, arc) {
            continue;
        }
        let others: Vec<usize> = (0..sizes.len())
            .filter(|k| *k != i && is_round(&sizes[*k]))
            .filter_map(|k| Some(own(view, &sizes[k])?.id))
            .collect();
        let n = equal(view, arc, |a| !others.contains(&a.id)).len();
        if n > 1 {
            told.push(by_typ(&sizes[i].name(), n));
            sizes[i].count = n as u32;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The upper arc over a chord of 60 points, `high` points high at its middle.
    fn over(high: f64) -> Arc {
        let radius = (900.0 + high * high) / (2.0 * high);
        let sweep = 2.0 * (30.0 / radius).asin();
        Arc {
            centre: [0.0, radius - high],
            radius,
            from: 1.5 * PI - sweep / 2.0,
            sweep,
            id: 0,
            other: None,
        }
    }

    #[test]
    fn flat_arcs_with_quite_other_radii_are_not_one_circle() {
        assert!(one_circle(&over(8.0), &over(8.05)).is_some());
        // As near to each other on the paper, but one radius is 900 points and the other 818.
        assert!(one_circle(&over(0.5), &over(0.55)).is_none());
    }

    #[test]
    fn two_radii_around_one_middle_are_two_rounds() {
        // 3 points for a mm: R20 above, and below R20 or R20.4.
        let arc = |radius: f64, toward: f64, sweep: f64| Arc {
            centre: [0.0, 0.0],
            radius,
            from: toward * PI - sweep / 2.0,
            sweep,
            id: 0,
            other: None,
        };
        let one = |radius: f64, sweep: f64| {
            one_circle(&arc(60.0, 1.5, sweep), &arc(radius, 0.5, sweep)).is_some()
        };
        assert!(one(60.0, 1.0));
        assert!(!one(61.2, 1.0));
        // The limit: short arcs do not show it. That is why the size gets a question.
        assert!(one(61.2, 0.8) && one(61.8, 0.6) && one(63.0, 0.5));
        assert!(!one(63.0, 0.8));
    }

    #[test]
    fn a_size_elsewhere_that_counts_for_more_can_be_the_one_of_the_other_arc() {
        let arc = |id: usize, x: f64, toward: f64| Arc {
            centre: [x, 0.0],
            radius: 60.0,
            from: toward * PI - 0.5,
            sweep: 1.0,
            id,
            other: None,
        };
        let at = |id: usize, count: u32, arc: Arc| Given {
            value: 20.0,
            count,
            points: [0.2, 0.5, 0.8].map(|by| arc.at(by * arc.sweep)).to_vec(),
            ..Given::new(id, Kind::Radius)
        };
        // Both ends of a key whose lower middle is a little off, and a third round far away.
        let arcs = [arc(0, 0.0, 1.5), arc(1, 0.02, 0.5), arc(2, 400.0, 0.5)];
        let joined = |count: u32| {
            let box_of = ([-60.0, -60.0], [460.0, 60.0]);
            let mut view = View::new(vec![box_of], &arcs);
            let used = vec![at(0, 1, arcs[0]), at(1, count, arcs[2])];
            let sizes = Sizes {
                used,
                ..Sizes::default()
            };
            of_one_circle(&mut view, &sizes);
            view.arcs[0].centre == view.arcs[1].centre
        };
        assert!(joined(1));
        assert!(!joined(2));
    }
}
