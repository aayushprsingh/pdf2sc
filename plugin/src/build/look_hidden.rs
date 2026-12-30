//! A sheet without any hidden line. Its maker left them out, so that none stands in a view says nothing. The built part may
//! then have hidden lines, but each has to lie where another view shows an edge or the side of a round: so every place that
//! the builder made has been seen somewhere. A CAD program can also leave them out of one view alone (#188): the same counts for a
//! view without any, and the person is told which one it is. Decision: docs/decisions/201-assumed.md.
//! Provenance: original code; plane geometry.

use super::explain::way;
use super::look::{Built, NEAR, built};
use super::page::{Line, near};
use super::sheet::{Lines, Sheet};
use super::sides::{place_on, runs};
use serde_json::Value;

pub const ASSUMED: &str =
    "the drawing shows no hidden lines, so what none of its views shows was taken as not there";

pub fn none(l: &Lines) -> bool {
    l.lines.is_empty() && l.arcs.is_empty()
}

/// Whether no view of the sheet has a hidden line.
pub fn bare(sheet: &Sheet) -> bool {
    sheet.views.iter().all(|v| none(&v.hidden))
}

/// The views that alone are drawn without their hidden lines, where the part has some: the row of the report for each. Not a
/// section, which has none as a rule. `shots`: the answers to the questions of look.rs, and the part has passed the look.
pub fn left_off(sheet: &Sheet, shots: &[Value]) -> Vec<String> {
    let Ok((_, built)) = built(sheet, shots) else {
        return Vec::new();
    };
    if bare(sheet) {
        return Vec::new();
    }
    let is_cut = |i: usize| sheet.section.is_some_and(|s| s.view == i);
    let pairs = built.iter().zip(&sheet.views).enumerate();
    let alone = pairs.filter(|(i, (part, on))| {
        !is_cut(*i) && none(&on.hidden) && !part.hidden.all_on(&[&part.seen])
    });
    let told = |(_, (part, _)): (usize, (&Built, _))| {
        let view = part.view.called();
        format!("{view} is drawn without its hidden lines")
    };
    alone.map(told).collect()
}

/// Whether each hidden line of this view of the built part lies where another view has a line that is seen, or at a floor that the
/// person is asked about (`asked`, sheet.rs).
pub fn shown_elsewhere(view: usize, built: &[Built], asked: &[(usize, f64)]) -> bool {
    let part = &built[view];
    // Whether another view has a line or the side of a round at this place along the paper's k.
    let seen = |k: usize, on_page: f64| {
        let (axis, at) = place_on(&part.view, k, on_page);
        let others = built.iter().enumerate().filter(|(i, _)| *i != view);
        let is_asked = asked.iter().any(|f| f.0 == axis && near(f.1, at, NEAR));
        is_asked
            || others.into_iter().any(|(_, other)| {
                let ways = runs(other.view.role);
                (0..2).filter(|m| ways[*m].0 == axis).any(|m| {
                    let here = |on_page: f64| near(place_on(&other.view, m, on_page).1, at, NEAR);
                    // A slanted edge ends at an edge that this view shows as a point, as at the corner of a tab.
                    let level = |l: &Line| match way(l.0, l.1) {
                        Some(k) => k == m && here(l.0[m]),
                        None => here(l.0[m]) || here(l.1[m]),
                    };
                    let mut rounds = other.seen.arcs.iter().flat_map(|c| c.extremes());
                    other.seen.lines.iter().any(level) || rounds.any(|p| here(p[m]))
                })
            })
    };
    let shown = |line: &Line| match way(line.0, line.1) {
        Some(k) => seen(k, line.0[k]),
        // Aslant, as at the chamfer around a hole: both of its ends are at places that are seen.
        None => [line.0, line.1]
            .iter()
            .all(|p| (0..2).all(|k| seen(k, p[k]))),
    };
    part.hidden.arcs.is_empty() && part.hidden.lines.iter().all(shown)
}

#[cfg(test)]
mod tests {
    use super::super::page::{Role, View};
    use super::*;
    use serde_json::{Value, json};

    fn shot(lines: &[([f64; 4], &str)], wide: f64) -> Value {
        let line = |([x, y, u, v], seen): &([f64; 4], &str)| {
            let path = json!([{"type": "line", "a": [x, y], "b": [u, v]}]);
            json!({"source": {"tangent": false}, "pieces": [{"visibility": seen, "path": path}]})
        };
        let lines: Vec<Value> = lines.iter().map(line).collect();
        json!({"boundary_mm": {"min": [0, 0], "max": [wide, 30]}, "lines": lines})
    }

    /// A plate of 40 x 30 x 5 mm with its corner cut off from half of its height on, a point for a mm. From the side a hidden line
    /// is so high.
    fn hidden_at(high: f64) -> bool {
        let front = [
            [0.0, 0.0, 40.0, 0.0],
            [40.0, 0.0, 40.0, 15.0],
            [40.0, 15.0, 32.0, 30.0],
            [32.0, 30.0, 0.0, 30.0],
            [0.0, 30.0, 0.0, 0.0],
        ];
        let side = ([0.0, high, 5.0, high], "hidden");
        let view = |x: f64, wide: f64, role: Role| View {
            role,
            ..View::new(vec![([x, 100.0], [x + wide, 130.0])], &[])
        };
        let front = shot(&front.map(|l| (l, "visible")), 40.0);
        let built = [
            Built::new(&front, view(100.0, 40.0, Role::Front), 1.0),
            Built::new(&shot(&[side], 5.0), view(200.0, 5.0, Role::Right), 1.0),
        ];
        shown_elsewhere(1, &built.map(Option::unwrap), &[])
    }

    #[test]
    fn the_end_of_a_slanted_edge_shows_a_place() {
        assert!(hidden_at(15.0));
        assert!(!hidden_at(20.0));
    }
}
