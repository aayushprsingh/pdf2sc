//! Which lines of the views are explained: by the outline of the body, by the shape of a feature, or by the box that a feature
//! is in a view from the side. What is left is named line by line: a feature that the slice cannot read is never dropped in
//! silence, because its lines are left over.
//! Provenance: original code.

use crate::draft::{Draft, Kind};
use crate::drawn::{Drawn, Line};
use crate::feature::Left;
use crate::frame::{Frame, Look, NEAR};
use crate::nodes::Coords;
use crate::shapes::Shapes;
use crate::sizes::HoleCircle;
use crate::sort::Sorted;

/// A box on the page: where a feature can have an edge in a view from the side. `along`: 0 when its axis runs across the page.
struct Box {
    along: usize,
    /// From..to along the axis, and across it, in points.
    axis: [f64; 2],
    across: [f64; 2],
}

impl Box {
    fn has(&self, l: &Line) -> bool {
        let (k, s) = (self.along, 1 - self.along);
        let on = |p: f64, some: &[f64; 2]| some.iter().any(|q| (p - q).abs() <= NEAR);
        let within = |a: f64, b: f64, some: &[f64; 2]| {
            a.min(b) >= some[0] - NEAR && a.max(b) <= some[1] + NEAR
        };
        let runs = (l.a[s] - l.b[s]).abs() <= NEAR;
        let crosses = (l.a[k] - l.b[k]).abs() <= NEAR;
        (runs && on(l.a[s], &self.across) && within(l.a[k], l.b[k], &self.axis))
            || (crosses && on(l.a[k], &self.axis) && within(l.a[s], l.b[s], &self.across))
    }

    /// Does a middle line run along the axis of the box, through its middle?
    fn has_middle(&self, l: &Line) -> bool {
        let s = 1 - self.along;
        let middle = (self.across[0] + self.across[1]) / 2.0;
        (l.a[s] - middle).abs() <= NEAR && (l.b[s] - middle).abs() <= NEAR
    }
}

fn ordered(a: f64, b: f64) -> [f64; 2] {
    [a.min(b), a.max(b)]
}

/// The boxes of all features in one view from the side.
fn boxes(look: &Look, frame: &Frame, drafts: &[Draft], coords: &Coords) -> Vec<Box> {
    let mut out = Vec::new();
    for draft in drafts
        .iter()
        .filter(|d| d.kind != Kind::Ring && d.view != look.view)
    {
        let Some(across) = look.other(draft.axis) else {
            continue;
        };
        if !draft.plane.contains(&across) {
            continue;
        }
        let reach = draft.reach(coords, across, frame.long[across]);
        let seen: Vec<[f64; 2]> = draft
            .seen
            .iter()
            .filter(|s| s.view == look.view)
            .map(|s| [coords.drawn(s.ends[0]), coords.drawn(s.ends[1])])
            .collect();
        let whole = [[0.0, frame.long[draft.axis]]];
        for far in if seen.is_empty() {
            &whole[..]
        } else {
            &seen[..]
        } {
            out.push(Box {
                along: usize::from(look.up.0 == draft.axis),
                axis: ordered(look.page(draft.axis, far[0]), look.page(draft.axis, far[1])),
                across: ordered(look.page(across, reach[0]), look.page(across, reach[1])),
            });
        }
    }
    out
}

/// What was found on the page, for the question what explains each line.
#[derive(Clone, Copy)]
pub(crate) struct Page<'a> {
    pub drawn: &'a Drawn,
    pub frame: &'a Frame,
    pub sorted: &'a [Sorted],
    pub shapes: &'a [Shapes],
    pub drafts: &'a [Draft],
    /// The rounds that are the body itself.
    pub body: &'a [usize],
}

/// Each line and round of the views that are looked at which nothing explains.
pub(crate) fn left(page: &Page, circles: &[HoleCircle], coords: &Coords) -> Vec<Left> {
    let Page {
        drawn,
        frame,
        sorted,
        shapes,
        drafts,
        body,
    } = *page;
    let mut out = Vec::new();
    for look in frame.looks.iter().flatten() {
        let (view, lines, found) = (look.view, &sorted[look.view], &shapes[look.view]);
        let boxes = boxes(look, frame, drafts, coords);
        let own = |i: &usize| drafts.iter().any(|d| d.lines.contains(i));
        for &i in lines.edges.iter().chain(&lines.hidden) {
            let l = &drawn.lines[i];
            if !found.outline.contains(&i) && !own(&i) && !boxes.iter().any(|b| b.has(l)) {
                out.push(Left::Line { view, line: i });
            }
        }
        let middles: Vec<[f64; 2]> = drafts
            .iter()
            .flat_map(|d| d.arcs.iter().map(|a| drawn.arcs[*a].centre))
            .chain(circles.iter().map(|c| drawn.arcs[c.arc].centre))
            .collect();
        let area = &look.area;
        let half = [
            (area.left + area.right) / 2.0,
            (area.top + area.bottom) / 2.0,
        ];
        for &i in &lines.middles {
            let l = &drawn.lines[i];
            let long = l.long().max(1e-9);
            let off = |p: &[f64; 2]| {
                ((l.b[0] - l.a[0]) * (p[1] - l.a[1]) - (l.b[1] - l.a[1]) * (p[0] - l.a[0])).abs()
                    / long
            };
            let through = middles.iter().any(|p| off(p) <= NEAR) || off(&half) <= NEAR;
            if !through && !boxes.iter().any(|b| b.has_middle(l)) {
                out.push(Left::Line { view, line: i });
            }
        }
        let used = |arc: &usize| body.contains(arc) || drafts.iter().any(|d| d.arcs.contains(arc));
        for &arc in lines.rounds.iter().chain(&lines.hidden_rounds) {
            if !used(&arc) {
                out.push(Left::Round { view, arc });
            }
        }
        for &arc in &lines.middle_rounds {
            let c = &drawn.arcs[arc];
            let on = |p: &[f64; 2]| {
                ((p[0] - c.centre[0]).hypot(p[1] - c.centre[1]) - c.radius).abs() <= NEAR
            };
            if !circles.iter().any(|h| h.arc == arc) && !middles.iter().any(on) {
                out.push(Left::Round { view, arc });
            }
        }
    }
    out
}
