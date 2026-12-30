//! The floor of a blind hole beside one of its hidden walls: a thin line across the wall that ends at it, or one gap before it. The
//! floor of a small hole has too few dashes to look dashed, so a plain thin piece counts too. Where a floor is, a wall does not go on.
//! Provenance: original code.

use super::fit::{cross, dot, minus};
use super::pens::Drawn;
use super::walls::{GAP, PAST};
use crate::shapes::{Point, distance};

/// Is this a floor at a wall of this width, which runs from `from` along `way`? It meets the line of the wall between `low` and `high`
/// along it, ends there or one gap before it, and goes away to one side. A line that crosses the wall and goes on at both sides is
/// none, nor is the center line of something, nor an edge that is drawn wider than the wall.
pub fn is_floor(c: &Drawn, wall: f64, from: Point, way: Point, along: [f64; 2], cap: f64) -> bool {
    if c.dash == "chain" || c.dash == "none" && c.width > wall {
        return false;
    }
    let ends = c.ends.map(|p| minus(p, from));
    let off = ends.map(|p| cross(way, p));
    // Nearly along the wall it is a piece of it, or of the other wall.
    if (off[0] - off[1]).abs() < 0.5 * distance(c.ends[0], c.ends[1]) {
        return false;
    }
    let (near, far) = if off[0].abs() < off[1].abs() {
        (0, 1)
    } else {
        (1, 0)
    };
    let past = PAST * cap;
    let crosses = off[0].min(off[1]) < -past && off[0].max(off[1]) > past;
    let ends_here = off[near].abs() < GAP * cap && off[far].abs() > past && !crosses;
    let at = ends.map(|p| dot(way, p));
    let on = at[near] - (at[far] - at[near]) * off[near] / (off[far] - off[near]);
    ends_here && (along[0]..=along[1]).contains(&on)
}

#[cfg(test)]
mod tests {
    use super::super::walls::walls;
    use super::*;

    fn line(a: Point, b: Point, width: f64, dash: &'static str) -> Drawn {
        Drawn {
            ends: [a, b],
            width,
            dash,
        }
    }

    /// A plate from y = 100 to y = 180, with the two walls of a hole from its lower edge up to `top`.
    fn plate(top: f64) -> Vec<Drawn> {
        vec![
            line([0.0, 100.0], [400.0, 100.0], 3.0, "none"),
            line([0.0, 180.0], [400.0, 180.0], 3.0, "none"),
            line([150.0, 180.0], [150.0, top], 1.0, "dash"),
            line([250.0, 180.0], [250.0, top], 1.0, "dash"),
        ]
    }

    /// The floor of a small hole is two dashes, which do not look dashed, and it begins one gap beside each wall: the hole stays
    /// blind, though its walls end one gap below the upper edge.
    #[test]
    fn a_thin_floor_with_a_gap_at_the_wall_keeps_the_hole_blind() {
        let mut all = plate(108.0);
        all.push(line([160.0, 108.0], [195.0, 108.0], 1.0, "none"));
        all.push(line([205.0, 108.0], [240.0, 108.0], 1.0, "none"));
        walls(&mut all, 24.0);
        assert_eq!(all[2].ends[1], [150.0, 108.0]);
        assert_eq!(all[3].ends[1], [250.0, 108.0]);
        // A thin line between the walls far below their ends is not at them.
        let mut all = plate(108.0);
        all.push(line([160.0, 150.0], [240.0, 150.0], 1.0, "none"));
        walls(&mut all, 24.0);
        assert_eq!(all[2].ends[1], [150.0, 100.0]);
    }

    /// Two blind holes on one axis, from below and from above, with a web between their floors that is thinner than the gap of a
    /// dashed line: they stay two, with floors that touch the walls and with floors that begin one gap beside them, and also when
    /// their center line lies between the walls (mirror.rs).
    #[test]
    fn two_blind_holes_with_a_thin_web_stay_two() {
        let floors = [(150.0, 250.0, "dash"), (160.0, 240.0, "none")];
        for ((from, to, dash), axis) in floors.into_iter().flat_map(|f| [(f, false), (f, true)]) {
            let mut all = plate(150.0);
            if axis {
                all.push(line([200.0, 80.0], [200.0, 200.0], 1.0, "chain"));
            }
            for x in [150.0, 250.0] {
                all.push(line([x, 140.0], [x, 100.0], 1.0, "dash"));
            }
            for y in [150.0, 140.0] {
                all.push(line([from, y], [to, y], 1.0, dash));
            }
            walls(&mut all, 24.0);
            let wall = |l: &&Drawn| l.dash == "dash" && l.ends[0][0] == l.ends[1][0];
            let mut tops: Vec<[f64; 2]> = all
                .iter()
                .filter(wall)
                .map(|l| l.ends.map(|p| p[1]))
                .collect();
            tops.sort_by(|a, b| a[0].total_cmp(&b[0]));
            let two = [
                [140.0, 100.0],
                [140.0, 100.0],
                [180.0, 150.0],
                [180.0, 150.0],
            ];
            assert_eq!(tops, two, "{dash}, {axis}: {all:?}");
        }
    }
}
