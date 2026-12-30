//! All that is drawn at a place, strokes and filled shapes alike, as rows of points in the axes of a text (#301), for guard.rs.
//! Provenance: original code; plane geometry.

use super::geometry::{Area, box_of, cross, minus, to_segment};
use super::ground::{Ground, Shape};
use super::near::Work;
use super::run::Run;
use crate::shapes::{Point, distance};

/// A place with more is hatching or a picture. A sign has fewer, also when its rounds come as short strokes.
const MOST: usize = 300;

pub struct Bit {
    /// Along the letters and up. A filled shape ends where it begins; one of many corners is only its box.
    pub points: Vec<Point>,
    pub area: Area,
    pub filled: bool,
    /// Larger than any sign.
    pub long: bool,
    pub own: Option<Shape>,
    /// All corners of a filled shape.
    pub shape: Option<Vec<Point>>,
}

/// None: too much is drawn there. `most`: how long a stroke of a sign can be.
pub fn bits_in(ground: &Ground, r: &Run, zone: Area, most: f64) -> Option<Vec<Bit>> {
    let mut out: Vec<Bit> = Vec::new();
    let mut put =
        |points: Vec<Point>, filled: bool, own: Option<Shape>, shape: Option<Vec<Point>>| {
            let area = box_of(&points);
            let long = area[2] - area[0] > most || area[3] - area[1] > most;
            out.push(Bit {
                points,
                area,
                filled,
                long,
                own,
                shape,
            });
        };
    let shapes = ground.near.within(zone);
    let fills = ground.shapes.within(zone);
    let blots = ground.blots.within(zone);
    if shapes.len() + fills.len() + blots.len() > MOST {
        return None;
    }
    for shape in shapes {
        let points: Vec<Point> = match shape {
            Shape::Line(i) => ground.lines[i].ends.to_vec(),
            Shape::Arc(i) => {
                let arc = &ground.arcs[i];
                arc.points(((arc.sweep / 0.4).ceil() as usize).clamp(2, 16))
            }
        };
        put(
            points.into_iter().map(|p| r.local(p)).collect(),
            false,
            Some(shape),
            None,
        );
    }
    for i in fills {
        let f = &ground.fills[i];
        let around = f.iter().chain(f.first());
        let points: Vec<Point> = around.map(|p| r.local(*p)).collect();
        put(points.clone(), true, None, Some(points));
    }
    for i in blots {
        let [x0, y0, x1, y1] = ground.blot(i);
        let around = [[x0, y0], [x1, y0], [x1, y1], [x0, y1], [x0, y0]];
        let corners = ground.blot_shape(i).iter().map(|p| r.local(*p));
        let points = around.map(|p| r.local(p)).to_vec();
        put(points, true, None, Some(corners.collect()));
    }
    ground.work.add(out.len());
    Some(out)
}

fn meet([a, b]: [Point; 2], [p, q]: [Point; 2], slip: f64) -> bool {
    let side = |a: Point, b: Point, p: Point| cross(minus(b, a), minus(p, a));
    let crossed = side(a, b, p) * side(a, b, q) < 0.0 && side(p, q, a) * side(p, q, b) < 0.0;
    crossed
        || to_segment(a, p, q).min(to_segment(b, p, q)) < slip
        || to_segment(p, a, b).min(to_segment(q, a, b)) < slip
}

/// Do two of them touch? A line that goes on over a filled shape does not belong to it, one that ends there does.
pub fn touch(a: &Bit, b: &Bit, slip: f64, work: &Work) -> bool {
    let apart = |k: usize| a.area[k] - b.area[k + 2] > slip || b.area[k] - a.area[k + 2] > slip;
    if apart(0) || apart(1) {
        return false;
    }
    // Each step of one is held against each of the other: a hostile page can have thousands of them on one place.
    work.add(a.points.len() * b.points.len());
    if a.filled != b.filled {
        let (fill, line) = if a.filled { (a, b) } else { (b, a) };
        let ends = [line.points[0], line.points[line.points.len() - 1]];
        return ends.iter().any(|e| is_in(*e, fill, slip));
    }
    let steps = |bit: &Bit| -> Vec<[Point; 2]> {
        let all = bit.points.windows(2);
        all.map(|w| [w[0], w[1]]).collect()
    };
    let other = steps(b);
    steps(a)
        .iter()
        .any(|s| other.iter().any(|t| meet(*s, *t, slip)))
}

/// Does the point lie in a filled shape, or on its edge?
fn is_in(p: Point, fill: &Bit, slip: f64) -> bool {
    let mut inside = false;
    for w in fill.points.windows(2) {
        let [a, b] = [w[0], w[1]];
        if distance(a, b) > 0.0 && to_segment(p, a, b) < slip {
            return true;
        }
        if (a[1] > p[1]) != (b[1] > p[1])
            && p[0] < a[0] + (p[1] - a[1]) / (b[1] - a[1]) * (b[0] - a[0])
        {
            inside = !inside;
        }
    }
    inside
}
