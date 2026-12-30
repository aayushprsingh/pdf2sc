//! Pieces of one dashed line, which others cut where they cross it, become one line again.
//! Provenance: original code.

use super::fit::{cross, dot, minus};
use super::floors::is_floor;
use super::pens::Drawn;
use super::walls::{GAP, OFF, PAST};
use crate::shapes::{Point, distance};

/// Heights of a capital: the largest gap where another line crosses.
const CROSSED: f64 = 1.2;

/// Does this line cross the wall between these two places, and go on at both sides? The floor of a blind hole ends at the wall.
fn crosses(l: &Drawn, from: Point, way: Point, [low, high]: [f64; 2], cap: f64) -> bool {
    let ends = l.ends.map(|p| minus(p, from));
    let off = ends.map(|p| cross(way, p));
    let past = off[0].min(off[1]) < -PAST * cap && off[0].max(off[1]) > PAST * cap;
    let at = ends.map(|p| dot(way, p));
    let on = at[0] + (at[1] - at[0]) * off[0] / (off[0] - off[1]);
    past && (low - OFF * cap..high + OFF * cap).contains(&on)
}

/// Pieces of one dashed line that stand in one row with a gap as between its dashes are one, and with a larger one when another line
/// crosses it there: so much ink was taken for the other one. Not across a floor: two blind holes on one axis with a thin web
/// between them are two.
pub fn joined(lines: &mut Vec<Drawn>, cap: f64) {
    let mut k = 0;
    while k < lines.len() {
        let l = lines[k];
        let long = distance(l.ends[0], l.ends[1]);
        let way = minus(l.ends[1], l.ends[0]).map(|v| v / long.max(1e-9));
        let next = lines.iter().enumerate().find_map(|(i, o)| {
            // The center lines of two holes in one row are two.
            let is_wall = |l: &Drawn| l.dash == "dash";
            let can_be = is_wall(&l) && o.dash != "none" || is_wall(o) && l.dash != "none";
            if i == k || !can_be || o.width != l.width {
                return None;
            }
            let ends = o.ends.map(|p| minus(p, l.ends[0]));
            if ends.iter().any(|p| cross(way, *p).abs() > OFF * cap) {
                return None;
            }
            let at = ends.map(|p| dot(way, p));
            let (low, high) = (at[0].min(at[1]), at[0].max(at[1]));
            let gap = if low > 0.5 * long {
                [long, low]
            } else {
                [high, 0.0]
            };
            let wide = gap[1] - gap[0];
            let crossed = || lines.iter().any(|c| crosses(c, l.ends[0], way, gap, cap));
            let web = [gap[0] - OFF * cap, gap[1] + OFF * cap];
            let floor = || {
                lines
                    .iter()
                    .any(|c| is_floor(c, l.width, l.ends[0], way, web, cap))
            };
            let near = wide < GAP * cap && !floor() || wide < CROSSED * cap && crossed();
            (near && wide > -GAP * cap).then_some((i, low.min(0.0), high.max(long)))
        });
        let Some((i, low, high)) = next else {
            k += 1;
            continue;
        };
        let chain = l.dash == "chain" || lines[i].dash == "chain";
        lines[k] = Drawn {
            ends: [low, high].map(|s| [0, 1].map(|j| l.ends[0][j] + way[j] * s)),
            width: l.width,
            dash: if chain { "chain" } else { "dash" },
        };
        lines.remove(i);
        k = 0;
    }
}
