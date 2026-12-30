//! The volume of a part, counted by many lines through it, row by row.
//! Provenance: original code; school geometry.

use crate::solid::{Shape, Solid, ends};

/// So many rows, and so many lines in each.
const N: usize = 700;

/// Whether this shape cuts the lines of a row at `y` as those of any other row where it is so too. `None`: it can be another cut in
/// each row, as at the side of a round.
fn is_in(shape: &Shape, y: f64) -> Option<bool> {
    match shape {
        Shape::Long { axis: 1, reach, .. } => Some(y > reach[0] && y < reach[1]),
        Shape::Long { axis, sides, .. } => {
            // The place along Y is the first one on a side that is seen along X, and else the second one.
            let k = usize::from(*axis == 2);
            let [low, high] = ends(sides);
            (y < low[k] || y > high[k]).then_some(false)
        }
        _ => None,
    }
}

impl Solid {
    /// About its volume in mm³, from many lines through it: a thousandth off, and no more.
    pub fn volume(&self) -> f64 {
        let [low, high] = self.ends;
        let step = [1, 2].map(|k| (high[k] - low[k]) / N as f64);
        let long = |y: f64, z: f64| {
            let spans = self.along([0.0, y, z], 0);
            spans.iter().map(|s| s[1] - s[0]).sum::<f64>()
        };
        let mut sum = 0.0;
        // The last row, and what it went through. Most parts are the same for many rows, and a full one has many shapes (#288).
        let mut last: (Option<Vec<bool>>, Vec<f64>) = (None, Vec::new());
        for i in 0..N {
            let y = low[1] + (i as f64 + 0.5) * step[0];
            let through: Option<Vec<bool>> = self.shapes.iter().map(|s| is_in(&s.0, y)).collect();
            if through.is_none() || through != last.0 {
                let z = |k: usize| low[2] + (k as f64 + 0.5) * step[1];
                last = (through, (0..N).map(|k| long(y, z(k))).collect());
            }
            last.1.iter().for_each(|n| sum += n);
        }
        sum * step[0] * step[1]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::How;
    use crate::solid::Side;
    use crate::tests::{built_from, sheet};

    /// Line by line, without a look at the row before.
    fn counted(solid: &Solid) -> f64 {
        let [low, high] = solid.ends;
        let step = [1, 2].map(|k| (high[k] - low[k]) / N as f64);
        let at = |k: usize, i: usize| low[k] + (i as f64 + 0.5) * step[k - 1];
        let mut sum = 0.0;
        for (i, k) in (0..N).flat_map(|i| (0..N).map(move |k| (i, k))) {
            let spans = solid.along([0.0, at(1, i), at(2, k)], 0);
            sum += spans.iter().map(|s| s[1] - s[0]).sum::<f64>();
        }
        sum * step[0] * step[1]
    }

    #[test]
    fn a_row_like_the_last_one_changes_no_digit() {
        let round = |x: f64, y: f64, radius: f64| {
            vec![Side::Arc {
                centre: [x, y],
                radius,
                from: 0.0,
                sweep: std::f64::consts::TAU,
            }]
        };
        let long = |axis, sides, reach| Shape::Long { axis, sides, reach };
        // A bar that is turned around X, with a hole along each axis, a block on it and the chamfer of a mouth.
        let corners = [[0.0, 0.0], [30.0, 0.0], [30.0, 10.0], [0.0, 10.0]];
        let turned = (0..4).map(|i| Side::Line(corners[i], corners[(i + 1) % 4]));
        let mouth = Shape::Mouth {
            axis: 2,
            centre: [20.0, 1.0],
            start: -5.0,
            grow: 1.0,
            reach: [8.0, 10.0],
        };
        let shapes = vec![
            (Shape::Around(turned.collect()), How::New),
            (long(1, round(8.0, 2.0, 7.0), [-9.0, 4.0]), How::Join),
            (long(0, round(-3.0, 1.0, 2.0), [5.0, 25.0]), How::Cut),
            (long(1, round(15.0, 0.0, 3.0), [-10.0, 6.0]), How::Cut),
            (long(2, round(20.0, 1.0, 3.0), [-10.0, 10.0]), How::Cut),
            (mouth, How::Cut),
        ];
        let ends = [[0.0, -10.0, -10.0], [30.0, 10.0, 10.0]];
        for solid in [built_from(sheet()).solid, Solid { shapes, ends }] {
            assert!(solid.volume() > 1000.0);
            assert_eq!(solid.volume().to_bits(), counted(&solid).to_bits());
        }
    }
}
