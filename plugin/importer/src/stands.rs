//! A turned part that the drawing shows standing (#188): what is up on the drawing is up in the design. The plan has every turned
//! part lying along X, and all looks at it are made there; its sketches are turned up only for the design, and what SolidCraft says
//! about it is turned back.
//! Provenance: original code; plane geometry.

use crate::formula::Formula;
use crate::model::{Curve, Extent, Feature, Spot};
use crate::solid::P3;

/// On the plane XZ the second direction of a sketch is that of -z.
const FRONT: usize = 1;

fn minus(n: &Formula) -> Formula {
    if n.value == 0.0 {
        return n.clone();
    }
    Formula {
        text: format!("-({})", n.text),
        value: -n.value,
    }
}

/// What lies at x stands at z.
fn spot(s: &Spot) -> Spot {
    [s[1].clone(), minus(&s[0])]
}

/// The same part around the axis Z. None when it has more than what is turned from straight sides, such as a hole beside the axis:
/// then it stays as it lies.
pub fn stood(features: &[Feature]) -> Option<Vec<Feature>> {
    let up = |c: &Curve| match c {
        Curve::Line(p, q) => Some(Curve::Line(spot(p), spot(q))),
        _ => None,
    };
    let one = |f: &Feature| {
        let lies = matches!(f.extent, Extent::Around { up: false });
        let plain = lies && f.axis == FRONT && f.offset.as_ref().is_none_or(|o| o.value == 0.0);
        let curves: Option<Vec<Curve>> = f.curves.iter().map(up).collect();
        plain.then_some(Feature {
            curves: curves?,
            extent: Extent::Around { up: true },
            ..f.clone()
        })
    };
    features.iter().map(one).collect()
}

/// Where a place of the part that stands is in the one that lies.
pub fn lying(p: P3) -> P3 {
    [p[2], p[1], -p[0]]
}

/// The box of the part that stands, from that of the one that lies.
pub fn upright([low, high]: [P3; 2]) -> [P3; 2] {
    [[-high[2], low[1], low[0]], [-low[2], high[1], high[0]]]
}
