//! Signs before a number that are filled shapes and no text (#301): Ø ⌴ ⌵ ↧ R □. The first four are known as in sign_shape.rs.
//! Provenance: original code; what the signs look like is common practice on drawings. Such a sign counts only by its shape, so its
//! size asks when nothing on the sheet confirms it, as one from a font without names does (#188).

use super::geometry::{Area, box_of, cross, minus};
use super::ground::Ground;
use super::run::{Run, posts};
use crate::shapes::Point;
use crate::sign_shape::{MOST_WORK, painted_sign};
use hayro_interpret::kurbo::BezPath;

/// More pieces are no sign.
const MOST: usize = 40;
/// In heights of the letters: how far a sign ends from its number, and how large it is.
const AWAY: f64 = 0.75;
const HIGH: [f64; 2] = [0.3, 1.3];
const WIDE: f64 = 1.9;

/// The corners of a shape without those on a straight way: its rounds have eight steps for each curve.
fn plain(points: &[Point], slip: f64) -> Vec<Point> {
    let mut out: Vec<Point> = points.first().copied().into_iter().collect();
    let mut from = 0;
    for i in 2..points.len() {
        let way = minus(points[i], points[from]);
        let most = slip * way[0].hypot(way[1]);
        let is_off = |p: &Point| cross(way, minus(*p, points[from])).abs() > most;
        if points[from + 1..i].iter().any(is_off) {
            from = i - 1;
            out.push(points[from]);
        }
    }
    out.extend(points.last());
    out
}

/// The sign that these filled shapes are together, in the axes of a text.
pub fn name(ground: &Ground, shapes: &[&[Point]], em: f64) -> Option<char> {
    // One of too many corners has none here: its form is not known.
    let is_known = shapes.iter().all(|s| s.len() > 2);
    if !is_known || shapes.len() > MOST || ground.painted.get() >= MOST_WORK {
        return None;
    }
    let mut path = BezPath::new();
    for shape in shapes {
        for (i, [x, y]) in plain(shape, 0.008 * em).into_iter().enumerate() {
            if i == 0 {
                path.move_to((x, y));
            } else {
                path.line_to((x, y));
            }
        }
        path.close_path();
    }
    painted_sign(&path, &ground.painted)
}

/// The filled shapes at a place, in the axes of the run, with their boxes. A triangle can be an arrow, and is not asked for.
fn shapes_in(ground: &Ground, r: &Run, u0: f64, u1: f64) -> Vec<(Area, Vec<Point>)> {
    let em = r.size;
    let (low, high) = (r.y - 0.35 * em, r.y + 1.15 * em);
    let zone = r.area(u0, u1, low, high);
    let fills = ground.shapes.within(zone).into_iter();
    let fills = fills
        .map(|i| ground.fills[i].as_slice())
        .filter(|f| f.len() > 3);
    let blots = ground.blots.within(zone).into_iter();
    let blots: Vec<&[Point]> = blots.map(|i| ground.blot_shape(i)).collect();
    if blots.iter().any(|b| b.is_empty()) {
        return Vec::new();
    }
    let all = fills.chain(blots).map(|f| -> Vec<Point> {
        let on = f.iter().map(|p| r.local(*p));
        on.collect()
    });
    let is_in = |a: &Area| a[0] >= u0 && a[2] <= u1 && a[1] >= low && a[3] <= high;
    all.map(|f| (box_of(&f), f))
        .filter(|(area, _)| is_in(area))
        .collect()
}

/// The sign that is painted right before this run, and where it begins.
fn sign_before(ground: &Ground, r: &Run) -> Option<(char, f64)> {
    let em = r.size;
    let mut all = shapes_in(ground, r, r.x0 - (AWAY + WIDE) * em, r.x0 + 0.1 * em);
    if all.is_empty() || all.len() > 4 * MOST {
        return None;
    }
    // From the number on: all that stands above each other is one sign, and the next one is not.
    all.sort_by(|a, b| b.0[2].total_cmp(&a.0[2]));
    let mut area = all[0].0;
    let mut own: Vec<&[Point]> = Vec::new();
    for (a, f) in &all {
        if a[2] < area[0] {
            break;
        }
        area = [
            area[0].min(a[0]),
            area[1].min(a[1]),
            area[2].max(a[2]),
            area[3].max(a[3]),
        ];
        own.push(f);
    }
    let high = (area[3] - area[1]) / em;
    if r.x0 - area[2] > AWAY * em
        || area[2] - area[0] > WIDE * em
        || !(HIGH[0]..=HIGH[1]).contains(&high)
        || !posts(ground, r, area[2], r.x0).is_empty()
    {
        return None;
    }
    Some((name(ground, &own, em)?, area[0]))
}

/// Puts the painted signs before a number into its text. Gives those that it found. `others`: where the other texts of the line
/// end, so that none of their signs is taken.
pub fn before(ground: &Ground, r: &mut Run, others: impl Fn(&Run, f64) -> bool) -> Vec<char> {
    let mut out = Vec::new();
    for _ in 0..2 {
        let is_bare = r
            .text
            .starts_with(|c: char| c.is_ascii_digit() || matches!(c, '.' | ','));
        if !is_bare && !r.text.starts_with('Ø') {
            break;
        }
        let Some((sign, from)) = sign_before(ground, r) else {
            break;
        };
        if others(r, from) || (!is_bare && !matches!(sign, '⌴' | '⌵')) {
            break;
        }
        r.text.insert(0, sign);
        r.x0 = from;
        out.push(sign);
    }
    out
}
