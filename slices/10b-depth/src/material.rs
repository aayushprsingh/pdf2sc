//! Where the part has material along the line of a feature: the body from face to face, less what the steps and the rings of
//! slice 10 take away there. A hole in the lower part of a stepped block goes through when it reaches the step.
//! Provenance: original code.

use pdf2sc_features::{Feature, Role, Shape};

/// A piece along the axis, in mm.
pub(crate) type Piece = [f64; 2];

/// The pieces of the body along the axis of `feature`, at its middle, the lowest first, and the features that took material
/// away there. `long`: the three lengths of the body.
pub(crate) fn material(
    all: &[&Feature],
    feature: &Feature,
    long: [f64; 3],
) -> (Vec<Piece>, Vec<usize>) {
    let mut gone: Vec<Piece> = Vec::new();
    let mut took = Vec::new();
    let other: Vec<usize> = (0..3).filter(|a| *a != feature.axis).collect();
    // The place of the feature along each edge of the body that is not its axis.
    let at = |axis: usize| feature.at[usize::from(other[1] == axis)];
    for (n, one) in all.iter().enumerate() {
        if std::ptr::eq(*one, feature) {
            continue;
        }
        let plane: Vec<usize> = (0..3).filter(|a| *a != one.axis).collect();
        match (&one.shape, &one.role) {
            (Shape::Step { low, high }, Role::Step) if one.axis != feature.axis => {
                // The step is cut along another edge: it takes a piece of this line when the line runs through its box.
                let along = usize::from(plane[1] == feature.axis);
                let across = plane[1 - along];
                if low[1 - along] < at(across) && at(across) < high[1 - along] {
                    gone.push([low[along], high[along]]);
                    took.push(n);
                }
            }
            (Shape::Ring { diameter, from, to }, _) if one.axis == feature.axis => {
                let far = (0..2)
                    .map(|i| (feature.at[i] - long[other[i]] / 2.0).powi(2))
                    .sum::<f64>()
                    .sqrt();
                if far > diameter / 2.0 {
                    gone.push([*from, *to]);
                    took.push(n);
                }
            }
            _ => {}
        }
    }
    gone.sort_by(|a, b| a[0].total_cmp(&b[0]));
    let (mut out, mut from) = (Vec::new(), 0.0);
    for piece in gone {
        if piece[0] > from + 1e-9 {
            out.push([from, piece[0]]);
        }
        from = f64::max(from, piece[1]);
    }
    if long[feature.axis] > from + 1e-9 {
        out.push([from, long[feature.axis]]);
    }
    (out, took)
}
