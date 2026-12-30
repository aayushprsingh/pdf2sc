//! A diameter about the middle line of a view (#301, slice 9): on the side view of a turned part with steps, the diameters stand
//! at the steps, and often none of them goes from one end of the view to the other, because the thickest step has no number or
//! is said elsewhere. Such a diameter still says what kind of part it is: its two ends lie on edges that are seen, as far above
//! the middle of the view as below it, and no circle is drawn there. How large the part is across stays with the witnesses of
//! extent.rs: without a number from end to end it is measured and says "check this".
//! Provenance: original code. That a diameter at the side view of a part of revolution lies about its axis is the common rule of
//! dimensioning such parts, as in docs/decisions/301-outline.md.

use super::axes::ends;
use crate::build::Given;
use crate::build::page::{View, circle, near};
use crate::file::Kind;

/// Points: the middle of a diameter is the middle of the view, and its end lies on an edge.
const AT: f64 = 0.8;

/// Whether an edge of the view that is seen runs along the paper's other way at this place along k.
fn on_edge(v: &View, k: usize, at: f64) -> bool {
    let along = |(a, b): &([f64; 2], [f64; 2])| {
        near(a[k], at, AT) && near(b[k], at, AT) && !near(a[1 - k], b[1 - k], AT)
    };
    v.lines.iter().any(along)
}

/// Whether a diameter lies across the paper's k about the middle line of this view, between two of its edges.
pub fn about_middle(v: &View, k: usize, sizes: &[&Given]) -> bool {
    let [low, high] = ends(v, k);
    let middle = (low + high) / 2.0;
    let one = |s: &&&Given| {
        let Some((c, r)) = circle(&s.points).filter(|_| s.value > 0.0) else {
            return false;
        };
        let drawn = |a: &crate::build::page::Arc| {
            near(a.centre[0], c[0], AT) && near(a.centre[1], c[1], AT) && near(a.radius, r, AT)
        };
        r > AT
            && near(c[k], middle, AT)
            && c[k] - r > low - AT
            && c[k] + r < high + AT
            && !v.arcs.iter().any(drawn)
            && on_edge(v, k, c[k] - r)
            && on_edge(v, k, c[k] + r)
    };
    sizes
        .iter()
        .filter(|s| s.kind == Kind::Diameter)
        .any(|s| one(&s))
}

#[cfg(test)]
mod tests {
    use super::super::kinds::Kind;
    use super::super::tests::{body_of, diameter, rectangle, wide};
    use super::super::{State, View};

    /// The side of a shaft: thick in the middle, 200 by 80 points, and a thinner end at the right, 40 points high.
    fn shaft() -> View {
        let mut lines = rectangle(100.0, 100.0, 160.0, 80.0);
        lines.extend(rectangle(260.0, 120.0, 40.0, 40.0));
        View::new(lines, &[])
    }

    #[test]
    fn a_diameter_at_a_step_about_the_middle_line_says_that_the_part_is_turned() {
        // The diameter of the thin end stands beside the view; the thick step has no number.
        let sizes = [wide(100.0), diameter(1, 20.0, [320.0, 140.0], 20.0)];
        let body = body_of(&[shaft()], &sizes, None);
        assert_eq!(body.kind, Some(Kind::Turned));
        // No number says how thick it is: that is measured, or asked, and never sure.
        assert_ne!(body.state(), State::Sure);
        assert_eq!(body.long.first().and_then(|c| c.mm), Some(100.0));
    }

    #[test]
    fn a_diameter_off_the_middle_line_or_between_no_edges_says_nothing() {
        let off = [wide(100.0), diameter(1, 20.0, [320.0, 130.0], 20.0)];
        assert_eq!(body_of(&[shaft()], &off, None).kind, None);
        let between_nothing = [wide(100.0), diameter(1, 10.0, [320.0, 140.0], 10.0)];
        assert_eq!(body_of(&[shaft()], &between_nothing, None).kind, None);
    }
}
