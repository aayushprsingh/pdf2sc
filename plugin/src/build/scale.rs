//! What a length on the page is on the part, by the scale of the drawing.
//! Provenance: original code.

use super::Given;
use super::page::{Arc, View, circle, dist, near};
use super::unplaced::{OFF, ROUNDED};
use crate::file::{Drawing, Kind, Unit};
use crate::measure::tidy;

/// What the page measures as so many mm of the part, for one point of the page.
pub fn scale(drawing: &Drawing) -> Option<f64> {
    let (scale, unit) = (drawing.scale.as_ref()?, drawing.unit?);
    let long = dist(scale.from, scale.to);
    (long > 0.0).then(|| scale.distance * unit.factor() / long)
}

/// The marked diameters that are drawn in another size than the number says, each with the one that is drawn, in mm. The look
/// after building sees that only on a large sheet, because its slack is a length on the paper (#82). `by`: how many mm of the
/// part a point of the page is. `edges`: those of a turned part, with the size that each was built by; elsewhere the whole circle
/// at the marks counts. A part of a circle is left out: a file that rounds its places draws its radius less well (alike.rs).
pub fn drawn_otherwise(
    views: &[View],
    edges: &[(usize, f64)],
    sizes: &[Given],
    by: f64,
) -> Vec<(usize, f64)> {
    let other = |s: &Given| {
        let (centre, r) = circle(&s.points)?;
        let said = 0.5 * s.value / by;
        let nearest = |a: &f64, b: &f64| (a - said).abs().total_cmp(&(b - said).abs());
        let its = edges.iter().filter(|e| e.0 == s.size).map(|e| e.1);
        let marked = |a: &&Arc| a.whole() && dist(a.centre, centre) < 1.0 && near(a.radius, r, 1.0);
        let seen = views.iter().flat_map(|v| &v.arcs).filter(marked);
        let hidden = views.iter().flat_map(|v| &v.dashed_arcs).filter(marked);
        let drawn = its.min_by(nearest);
        let drawn = drawn.or_else(|| seen.map(|a| a.radius).min_by(nearest));
        let drawn = drawn.or_else(|| hidden.map(|a| a.radius).min_by(nearest))?;
        (!near(drawn, said, OFF * said + ROUNDED)).then_some((s.size, 2.0 * drawn * by))
    };
    // A thread has a drill, a core and an outside, and look_thread.rs compares all of them.
    let plain = |s: &&Given| s.kind == Kind::Diameter && s.tap.is_none();
    sizes.iter().filter(plain).filter_map(other).collect()
}

/// `<12.5>` in a text becomes what it is on the part.
pub fn on_part(text: &str, drawing: &Drawing) -> String {
    let mut out = String::new();
    for (i, part) in text.split('<').enumerate() {
        let number = part
            .split_once('>')
            .and_then(|(n, rest)| Some((n.parse::<f64>().ok()?, rest)));
        out += &match (i, number, scale(drawing)) {
            (0, ..) | (_, None, _) => part.to_string(),
            (_, Some((n, rest)), Some(by)) if drawing.unit == Some(Unit::Inch) => {
                format!("about {} in{rest}", tidy(n * by / Unit::Inch.factor(), 2))
            }
            (_, Some((n, rest)), Some(by)) => format!("about {} mm{rest}", tidy(n * by, 1)),
            (_, Some((n, rest)), None) => format!("{} points of the page{rest}", tidy(n, 0)),
        };
    }
    out
}
