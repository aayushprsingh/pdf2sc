//! A straight side that a file draws in pieces, some of them very short, as programs do that draw what they see of a round (#78).
//! Such a piece is no small edge of the part. The pieces are one side again where nothing else meets them.
//! Provenance: original code; plane geometry.

use super::page::{Line, P, TOUCH, dist};

/// Points: one piece ends where the next one begins.
const MEET: f64 = 0.05;
/// Points: so far beside a straight line its joints may be, as in `outer_loop`.
const OFF: f64 = 0.1;

fn beside(p: P, (a, b): &Line) -> f64 {
    let way = [b[0] - a[0], b[1] - a[1]];
    let square = (way[0] * way[0] + way[1] * way[1]).max(1e-12);
    let t = ((p[0] - a[0]) * way[0] + (p[1] - a[1]) * way[1]) / square;
    let t = t.clamp(0.0, 1.0);
    dist(p, [a[0] + way[0] * t, a[1] + way[1] * t])
}

/// Whether the joints go on straight to this place, and not back.
fn goes_on(joints: &[P], to: P) -> bool {
    let [.., before, last] = joints else {
        return false;
    };
    let ahead =
        (last[0] - before[0]) * (to[0] - last[0]) + (last[1] - before[1]) * (to[1] - last[1]);
    ahead > 0.0 && joints.iter().all(|p| beside(*p, &(joints[0], to)) < OFF)
}

/// The lines, with the pieces of a side as one line when one of them is hardly longer than two places that are one.
pub fn whole_sides(lines: &[Line]) -> Vec<Line> {
    let long = |i: &usize| dist(lines[*i].0, lines[*i].1);
    let mut taken = vec![false; lines.len()];
    let mut out: Vec<Option<Line>> = lines.iter().copied().map(Some).collect();
    for first in 0..lines.len() {
        if taken[first] || !(MEET..2.0 * TOUCH).contains(&long(&first)) {
            continue;
        }
        taken[first] = true;
        let mut joints = vec![lines[first].0, lines[first].1];
        // From this piece on to the one side, then to the other.
        for _ in 0..2 {
            let mut last = first;
            while let Some(&end) = joints.last() {
                let at =
                    |i: &usize| *i != last && long(i) >= MEET && beside(end, &lines[*i]) < MEET;
                let mut there = (0..lines.len()).filter(at);
                let (Some(next), None) = (there.next(), there.next()) else {
                    break;
                };
                let (a, b) = lines[next];
                let to = if dist(a, end) < dist(b, end) { b } else { a };
                let is_end = dist(a, end).min(dist(b, end)) < MEET;
                if taken[next] || !is_end || !goes_on(&joints, to) {
                    break;
                }
                (taken[next], out[next]) = (true, None);
                joints.push(to);
                last = next;
            }
            joints.reverse();
        }
        out[first] = Some((joints[0], joints[joints.len() - 1]));
    }
    out.into_iter().flatten().collect()
}
