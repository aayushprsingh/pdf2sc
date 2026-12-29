//! The center lines of a circle. In a small one they are two or three dashes with a point between them, too few to look like a dashed
//! line: where they stand says what they are.
//! Provenance: original code.

use super::fit::{Circle, dot, minus};
use super::lines::Bow;
use super::pens::Drawn;
use crate::shapes::Point;

/// Heights of a capital: so far a center line goes out of its circle, and so far a dash lies beside it.
const OUT: f64 = 1.6;
const OFF: f64 = 0.12;

/// The dashes on each axis of each whole circle become one center line, when they reach the circle at both sides.
pub fn centered(lines: &mut Vec<Drawn>, bows: &[Bow], cap: f64) {
    for c in bows.iter().filter(|b| b.is_whole()).map(|b| b.circle) {
        for way in [[1.0, 0.0], [0.0, 1.0]] {
            let on = |p: Point| dot(minus(p, c.centre), way);
            parted(lines, c, way, cap);
            let is_dash = |l: &Drawn| {
                l.ends.iter().all(|p| {
                    let [x, y] = minus(*p, c.centre);
                    let beside = (x * way[1] - y * way[0]).abs();
                    beside < OFF * cap && on(*p).abs() < c.radius + OUT * cap
                })
            };
            let mine = lines.iter().filter(|l| is_dash(l));
            let count = mine.clone().count();
            let all: Vec<f64> = mine.flat_map(|l| l.ends).map(on).collect();
            let dashed = lines.iter().any(|l| is_dash(l) && l.dash != "none");
            let least = c.radius - OFF * cap;
            let low = all.iter().copied().fold(0.0, f64::min);
            let high = all.iter().copied().fold(0.0, f64::max);
            // One line through all of it can be a line of the part.
            if count < 2 && !dashed || low > -least || high < least {
                continue;
            }
            let width = lines.iter().filter(|l| is_dash(l)).map(|l| l.width);
            let width = width.fold(f64::MAX, f64::min);
            lines.retain(|l| !is_dash(l));
            lines.push(Drawn {
                ends: [low, high].map(|s| [0, 1].map(|k| c.centre[k] + way[k] * s)),
                width,
                dash: "chain",
            });
        }
    }
}

/// The center line of the next hole in the row can have taken the last dash of this one: it is cut between them.
fn parted(lines: &mut Vec<Drawn>, c: Circle, way: Point, cap: f64) {
    let out = c.radius + OUT * cap;
    let cut = c.radius + OUT / 2.0 * cap;
    let mut more = Vec::new();
    for l in lines.iter_mut().filter(|l| l.dash == "chain") {
        let ends = l.ends.map(|p| minus(p, c.centre));
        if ends
            .iter()
            .any(|[x, y]| (x * way[1] - y * way[0]).abs() > OFF * cap)
        {
            continue;
        }
        let at = ends.map(|p| dot(p, way));
        let near = usize::from(at[1].abs() < at[0].abs());
        let side = at[1 - near].signum();
        // It begins at the rim of this one and goes away from it.
        let begins = (c.radius - OFF * cap..cut).contains(&(side * at[near]));
        if begins && at[1 - near].abs() > out {
            let place = |s: f64| [0, 1].map(|k| c.centre[k] + way[k] * side * s);
            more.push(Drawn {
                ends: [l.ends[near], place(cut)],
                ..*l
            });
            l.ends[near] = place(cut);
        }
    }
    lines.extend(more);
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f64::consts::TAU;

    fn line(a: Point, b: Point) -> Drawn {
        Drawn {
            ends: [a, b],
            width: 1.0,
            dash: "none",
        }
    }

    #[test]
    fn the_dashes_through_a_hole_are_its_center_line() {
        let hole = Bow {
            circle: Circle {
                centre: [100.0, 100.0],
                radius: 40.0,
            },
            from: 0.0,
            sweep: TAU,
            weight: None,
        };
        let edge = line([20.0, 160.0], [180.0, 160.0]);
        let mut all = vec![
            line([48.0, 100.0], [70.0, 100.0]),
            line([86.0, 101.0], [114.0, 100.0]),
            line([130.0, 100.0], [152.0, 100.0]),
            // One line through the hole is no center line for sure.
            line([100.0, 50.0], [100.0, 150.0]),
            edge,
        ];
        // One line with dashes is one, also when it ends at the circle.
        let mut dashed = vec![Drawn {
            dash: "dash",
            ..line([100.0, 61.0], [100.0, 150.0])
        }];
        centered(&mut dashed, std::slice::from_ref(&hole), 24.0);
        assert_eq!((dashed.len(), dashed[0].dash), (1, "chain"));
        let next = Drawn {
            dash: "chain",
            ..line([140.0, 100.0], [260.0, 100.0])
        };
        let mut two = [all.clone(), vec![next]].concat();
        centered(&mut two, std::slice::from_ref(&hole), 24.0);
        let ends: Vec<_> = two
            .iter()
            .filter(|l| l.dash == "chain")
            .map(|l| l.ends)
            .collect();
        // 40 and 0.8 capitals of 24 pixels from the middle.
        assert_eq!(ends[0], [[159.2, 100.0], [260.0, 100.0]]);
        assert!(
            crate::shapes::distance(ends[1][1], [159.2, 100.0]) < 1e-9,
            "{ends:?}"
        );
        centered(&mut all, &[hole], 24.0);
        let said: Vec<_> = all.iter().map(|l| (l.ends, l.dash)).collect();
        assert_eq!(
            said,
            [
                ([[100.0, 50.0], [100.0, 150.0]], "none"),
                (edge.ends, "none"),
                ([[48.0, 100.0], [152.0, 100.0]], "chain"),
            ]
        );
    }
}
