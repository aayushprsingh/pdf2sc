//! Which lines of the page are in which view, and of which kind: an edge that is seen (a full line of the widest pen), a hidden
//! edge (dashes), a middle line (dashes of two lengths). Thin full lines are dimension lines, leaders and hatching: they are
//! the marks of slice 6 and are not looked at here.
//! Provenance: original code. That a hidden line is told by its dashes and a seen edge by the widest pen is how
//! `plugin/src/build/page.rs` sorts them today.

use crate::drawn::{Dash, Drawn};
use crate::frame::NEAR;
use pdf2sc_sheet::{Area, Point};

/// A full line is an edge when it is at least this share of the widest full line in the views.
const THICK: f64 = 0.7;

/// The lines and rounds of one view, by their numbers in `Drawn`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sorted {
    pub edges: Vec<usize>,
    pub hidden: Vec<usize>,
    pub middles: Vec<usize>,
    pub rounds: Vec<usize>,
    pub hidden_rounds: Vec<usize>,
    pub middle_rounds: Vec<usize>,
}

fn holds(area: &Area, p: Point, by: f64) -> bool {
    area.left - by <= p[0]
        && p[0] <= area.right + by
        && area.top - by <= p[1]
        && p[1] <= area.bottom + by
}

pub fn sorted(drawn: &Drawn, areas: &[Area]) -> Vec<Sorted> {
    let in_any = |p: Point| areas.iter().any(|a| holds(a, p, NEAR));
    let full_lines = drawn.lines.iter().filter(|l| l.dash == Dash::None);
    let lines = full_lines
        .filter(|l| in_any(l.a) && in_any(l.b))
        .map(|l| l.width);
    let full_arcs = drawn.arcs.iter().filter(|a| a.dash == Dash::None);
    let arcs = full_arcs.filter(|a| in_any(a.centre)).map(|a| a.width);
    let widest = lines.chain(arcs).fold(0.0, f64::max);
    let mut all = vec![Sorted::default(); areas.len()];
    for (area, view) in areas.iter().zip(all.iter_mut()) {
        for (i, line) in drawn.lines.iter().enumerate() {
            let inside = holds(area, line.a, NEAR) && holds(area, line.b, NEAR);
            let middle = [(line.a[0] + line.b[0]) / 2.0, (line.a[1] + line.b[1]) / 2.0];
            match line.dash {
                Dash::None if inside && line.width >= THICK * widest => view.edges.push(i),
                Dash::Dash if inside => view.hidden.push(i),
                Dash::Chain if holds(area, middle, NEAR) => view.middles.push(i),
                _ => {}
            }
        }
        for (i, arc) in drawn.arcs.iter().enumerate() {
            // A whole round lies in the view with all of it, a piece of one with its middle and both ends.
            let inside = if arc.is_whole() {
                holds(area, arc.centre, NEAR - arc.radius)
            } else {
                holds(area, arc.centre, NEAR) && arc.ends().iter().all(|p| holds(area, *p, NEAR))
            };
            match arc.dash {
                Dash::None if inside && arc.width >= THICK * widest => view.rounds.push(i),
                Dash::Dash if inside => view.hidden_rounds.push(i),
                Dash::Chain if holds(area, arc.centre, NEAR) => view.middle_rounds.push(i),
                _ => {}
            }
        }
    }
    all
}
