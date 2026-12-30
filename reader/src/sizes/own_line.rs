//! Is a heap of strokes beside a number an arrow with its line, and no sign (#301)? For guard.rs. The line can turn to its number, or
//! be broken by it.
//! Provenance: original code; plane geometry; how leaders and broken dimension lines look is common practice.

use super::bits::Bit;
use super::geometry::{cross, minus, unit};
use super::run::Run;
use crate::shapes::{Point, distance};

/// In heights of the letters: how far two ends that meet can be apart, and how far a stroke that goes on is off its line.
const MEET: f64 = 0.08;
const IN_LINE: f64 = 0.03;
/// The level piece of a leader, from its corner to its number, is longer than the level stroke of a sign with an arrow.
const SHELF: f64 = 1.2;

/// An arrow near the number, in its axes: its tip, and the way that it points.
pub type Tip = (Point, Point);

fn ends(bit: &Bit) -> [Point; 2] {
    [bit.points[0], bit.points[bit.points.len() - 1]]
}

fn is_along(w: &[Point], way: Point) -> bool {
    cross(way, unit(minus(w[1], w[0]))).abs() < 0.15
}

fn is_head(bit: &Bit, tip: Point, em: f64) -> bool {
    let at_tip = bit.points.iter().any(|p| distance(*p, tip) < MEET * em);
    bit.filled && at_tip && bit.points.len() <= 5
}

/// Is it an arrow, with a short piece of its line? The level line of a ↧ is more than that.
pub fn is_arrow(heap: &[usize], bits: &[Bit], tips: &[Tip], em: f64) -> bool {
    tips.iter().any(|(tip, way)| {
        heap.iter().map(|i| &bits[*i]).all(|bit| {
            let at_tip = bit.points.iter().any(|p| distance(*p, *tip) < MEET * em);
            is_head(bit, *tip, em)
                || (!bit.filled && (at_tip || bit.points.windows(2).all(|w| is_along(w, *way))))
        })
    })
}

/// Is it a filled arrow whose line turns once and then goes level to the middle of this number? Nothing else may be in the heap.
pub fn is_leader(heap: &[usize], bits: &[Bit], tips: &[Tip], r: &Run) -> bool {
    let em = r.size;
    let near = |p: Point, q: Point| distance(p, q) < MEET * em;
    tips.iter().any(|(tip, way)| {
        let of = || heap.iter().map(|i| &bits[*i]);
        let Some(head) = of().find(|b| is_head(b, *tip, em)) else {
            return false;
        };
        // The outline of the head is drawn too by some programs.
        let is_of_head = |b: &&Bit| {
            let on = |e: &Point| head.points.iter().any(|p| near(*p, *e));
            is_head(b, *tip, em) || (!b.filled && b.points.len() == 2 && ends(b).iter().all(on))
        };
        let rest: Vec<&Bit> = of().filter(|b| !is_of_head(b)).collect();
        let [a, b] = rest[..] else {
            return false;
        };
        let is_way = |b: &Bit| b.points.len() == 2 && is_along(&b.points, *way);
        let (line, shelf) = if is_way(a) { (a, b) } else { (b, a) };
        if !is_way(line) || shelf.filled || shelf.points.len() != 2 {
            return false;
        }
        let [p, q] = ends(line);
        let foot = if distance(p, *tip) > distance(q, *tip) {
            p
        } else {
            q
        };
        let away = |p: &Point| (r.x0 - p[0]).max(p[0] - r.x1);
        let [mut corner, mut end] = ends(shelf);
        if away(&corner) < away(&end) {
            (corner, end) = (end, corner);
        }
        near(corner, foot)
            && away(&corner) - away(&end) > SHELF * em
            && (corner[1] - end[1]).abs() < 0.05 * em
            && (r.y + 0.15 * em..r.y + 0.65 * em).contains(&end[1])
    })
}

/// Does another stroke, outside of the heap, lie in line with this one?
pub fn goes_on(i: usize, heap: &[usize], bits: &[Bit], em: f64) -> bool {
    in_line(i, heap, bits, em).next().is_some()
}

fn in_line<'a>(
    i: usize,
    heap: &'a [usize],
    bits: &'a [Bit],
    em: f64,
) -> impl Iterator<Item = &'a Bit> {
    let [a, b] = ends(&bits[i]);
    let way = unit(minus(b, a));
    let is_on = move |p: &Point| cross(way, minus(*p, a)).abs() < IN_LINE * em;
    let others = bits.iter().enumerate();
    others
        .filter(move |(k, o)| !heap.contains(k) && !o.filled && o.points.iter().all(is_on))
        .map(|(_, o)| o)
}

/// Is it a piece of a slanted dimension line that its number breaks, with the arrow on the other side of the number? All else in
/// the heap must go on in a line too, as the dashes of a centre line do. A level piece could be a stroke of a sign: it is none here.
pub fn is_broken(heap: &[usize], bits: &[Bit], tips: &[Tip], r: &Run) -> bool {
    let em = r.size;
    let is_piece = |i: usize| {
        let bit = &bits[i];
        let [a, b] = ends(bit);
        let way = unit(minus(b, a));
        if bit.points.len() != 2 || way[0].abs().min(way[1].abs()) < 0.2 {
            return false;
        }
        let is_left = bit.area[2] < r.x0;
        in_line(i, heap, bits, em).any(|o| {
            let is_over = if is_left {
                o.area[0] > r.x1
            } else {
                bit.area[0] > r.x1 && o.area[2] < r.x0
            };
            let at_tip = |(tip, to): &Tip| {
                ends(o).iter().any(|p| distance(*p, *tip) < MEET * em)
                    && cross(way, unit(*to)).abs() < 0.15
            };
            is_over && tips.iter().any(at_tip)
        })
    };
    let is_straight = |i: &usize| !bits[*i].filled && bits[*i].points.len() == 2;
    heap.iter().all(is_straight)
        && heap.iter().any(|i| is_piece(*i))
        && heap
            .iter()
            .all(|i| is_piece(*i) || goes_on(*i, heap, bits, em))
}
