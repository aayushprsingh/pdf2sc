//! The outer loop of a view: the usual walk along the outer face of a plane graph.
//! Provenance: original code, the same rules as tools/roundtrip/linework.py of this repository.

use super::in_pieces::whole_sides;
use super::lost::no_short_edge;
use super::page::{Arc, P, TOUCH, View, bounds, dist, near};
use super::{Res, stop};
use std::collections::BTreeSet;
use std::f64::consts::{FRAC_PI_2, PI, TAU};

/// A corner of a loop, the arc that leads on from it (or a straight line), and whether that arc is
/// walked from its start.
#[derive(Clone, Copy, Debug)]
pub struct Corner {
    pub at: P,
    pub arc: Option<Arc>,
    pub forward: bool,
}

#[derive(Clone, Debug)]
pub enum Loop {
    /// One whole circle.
    Circle(Arc),
    Corners(Vec<Corner>),
}

impl Loop {
    pub fn corners(&self) -> &[Corner] {
        match self {
            Loop::Circle(_) => &[],
            Loop::Corners(all) => all,
        }
    }

    pub fn arcs(&self) -> Vec<usize> {
        match self {
            Loop::Circle(c) => vec![c.id],
            Loop::Corners(all) => all.iter().filter_map(|c| c.arc.map(|a| a.id)).collect(),
        }
    }

    /// A rectangle that lies straight.
    pub fn is_box(&self) -> bool {
        let all = self.corners();
        let straight = |i: usize| {
            let (p, q) = (all[i].at, all[(i + 1) % 4].at);
            all[i].arc.is_none() && (p[0] - q[0]).abs().min((p[1] - q[1]).abs()) < 0.1
        };
        all.len() == 4 && (0..4).all(straight)
    }
}

/// The lines and arcs between the places where they meet: (from, to, arc).
pub struct Pieces {
    pub corners: Vec<P>,
    pub all: BTreeSet<(usize, usize, Option<usize>)>,
}

impl Pieces {
    pub fn near(&self, p: P) -> Option<usize> {
        self.corners.iter().position(|c| dist(*c, p) < TOUCH)
    }

    fn corner(&mut self, p: P) -> usize {
        self.near(p).unwrap_or_else(|| {
            self.corners.push(p);
            self.corners.len() - 1
        })
    }
}

pub fn split(view: &View) -> Pieces {
    let lines = whole_sides(&view.lines);
    let mut ends: Vec<P> = lines.iter().flat_map(|(a, b)| [*a, *b]).collect();
    let open = |c: &&Arc| !c.whole();
    ends.extend(view.arcs.iter().filter(open).flat_map(Arc::ends));
    let mut out = Pieces {
        corners: Vec::new(),
        all: BTreeSet::new(),
    };
    for &(a, b) in &lines {
        let long = dist(a, b);
        if long < 0.05 {
            continue;
        }
        let way = [(b[0] - a[0]) / long, (b[1] - a[1]) / long];
        let mut on = vec![(0.0, a), (long, b)];
        for &p in &ends {
            let from = [p[0] - a[0], p[1] - a[1]];
            let t = from[0] * way[0] + from[1] * way[1];
            let off = (from[0] * way[1] - from[1] * way[0]).abs();
            if TOUCH < t && t < long - TOUCH && off < 0.3 {
                on.push((t, p));
            }
        }
        on.sort_by(|x, y| x.0.total_cmp(&y.0));
        let on: Vec<usize> = on.into_iter().map(|(_, p)| out.corner(p)).collect();
        for pair in on.windows(2) {
            if pair[0] != pair[1] {
                out.all
                    .insert((pair[0].min(pair[1]), pair[0].max(pair[1]), None));
            }
        }
    }
    for (n, c) in view.arcs.iter().enumerate().filter(|(_, c)| !c.whole()) {
        let [start, end] = c.ends().map(|p| out.corner(p));
        if start != end {
            out.all.insert((start, end, Some(n)));
        }
    }
    out
}

fn open_outline(view: &View) -> super::Stop {
    stop("a view without a closed outline", view.called())
}

/// The outer loop of each view, when no drawn edge is too short to be in it.
pub fn outer_loops(views: &[View]) -> Res<Vec<Loop>> {
    views.iter().try_for_each(no_short_edge)?;
    views.iter().map(outer_loop).collect()
}

/// The outer loop of a view.
pub fn outer_loop(view: &View) -> Res<Loop> {
    let around = |c: &&Arc| {
        c.whole()
            && near(c.centre[0] - c.radius, view.x0, 1.0)
            && near(c.centre[0] + c.radius, view.x1, 1.0)
            && near(c.centre[1] - c.radius, view.y0, 1.0)
            && near(c.centre[1] + c.radius, view.y1, 1.0)
    };
    if let Some(c) = view.arcs.iter().find(around) {
        return Ok(Loop::Circle(*c));
    }
    let pieces = split(view);
    let corners = &pieces.corners;
    struct Way {
        angle: f64,
        to: usize,
        arc: Option<usize>,
        forward: bool,
    }
    let mut ways: Vec<Vec<Way>> = corners.iter().map(|_| Vec::new()).collect();
    for &(i, k, arc) in &pieces.all {
        for (a, b, forward) in [(i, k, true), (k, i, false)] {
            let angle = match arc {
                None => (corners[b][1] - corners[a][1]).atan2(corners[b][0] - corners[a][0]),
                Some(n) => {
                    let c = &view.arcs[n];
                    if forward {
                        c.from + FRAC_PI_2
                    } else {
                        c.from + c.sweep - FRAC_PI_2
                    }
                }
            };
            ways[a].push(Way {
                angle,
                to: b,
                arc,
                forward,
            });
        }
    }
    let tenth = |x: f64| (x * 10.0).round();
    let start = (0..corners.len())
        .filter(|i| !ways[*i].is_empty())
        .min_by(|a, b| {
            let (a, b) = (corners[*a], corners[*b]);
            tenth(a[0])
                .total_cmp(&tenth(b[0]))
                .then(a[1].total_cmp(&b[1]))
        })
        .ok_or_else(|| open_outline(view))?;
    let mut found = Vec::new();
    let mut here = start;
    let mut came = -FRAC_PI_2; // as if it came from below, going up along the left side
    for _ in 0..4 * pieces.all.len() + 4 {
        // The next way clockwise from where it came from is the outermost one; the way back itself comes last.
        let turn = |w: &&Way| (w.angle - came - PI - 0.02).rem_euclid(TAU);
        let next = ways[here]
            .iter()
            .min_by(|a, b| turn(a).total_cmp(&turn(b)))
            .ok_or_else(|| open_outline(view))?;
        let arc = next.arc.map(|n| view.arcs[n]);
        found.push(Corner {
            at: corners[here],
            arc,
            forward: next.forward,
        });
        came = match arc {
            None => next.angle,
            Some(c) => next.angle + if next.forward { c.sweep } else { -c.sweep },
        };
        here = next.to;
        if here == start {
            let found = straight(&found);
            if !as_large(&found, view) {
                return Err(stop(
                    "an outline that is not the outermost one",
                    view.called(),
                ));
            }
            return Ok(Loop::Corners(found));
        }
    }
    Err(open_outline(view))
}

/// Does the loop reach as far as the view on all four sides?
fn as_large(found: &[Corner], view: &View) -> bool {
    let arcs = found.iter().filter_map(|c| c.arc);
    let mut spots: Vec<P> = found.iter().map(|c| c.at).collect();
    spots.extend(arcs.flat_map(|a| a.extremes()));
    let ends = [view.x0, view.y0, view.x1, view.y1];
    bounds(&spots)
        .iter()
        .zip(ends)
        .all(|(a, b)| near(*a, b, 1.0))
}

/// Leaves out the corners in the middle of a straight side, where only a line from inside ends.
fn straight(all: &[Corner]) -> Vec<Corner> {
    let n = all.len();
    let bends = |i: &usize| {
        let (before, here, after) = (&all[(i + n - 1) % n], &all[*i], &all[(i + 1) % n]);
        let (a, p, b) = (before.at, here.at, after.at);
        let long = dist(a, b);
        let off = ((p[0] - a[0]) * (b[1] - a[1]) - (p[1] - a[1]) * (b[0] - a[0])).abs();
        let on = long > 0.0 && off / long < 0.1 && dist(a, p) < long;
        !(here.arc.is_none() && before.arc.is_none() && on)
    };
    (0..n).filter(bends).map(|i| all[i]).collect()
}
