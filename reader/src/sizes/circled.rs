//! The letters in a circle behind a tolerance or a datum (#111): the M of "at maximum material" is no datum M.
//! Provenance: port of `web/page/read-circled.js`, of this repository; the form of a frame: ASME Y14.5 and ISO 1101.

use super::areas::Why;
use super::boxes::{frame, ring_of};
use super::geometry::around;
use super::ground::{Ground, Shape};
use super::run::Run;
use super::sign::Stroke;
use crate::shapes::{Point, distance};
use std::collections::HashSet;

/// Strokes at one letter.
const MOST: usize = 400;
/// The radius of a circle, by the size of its letter.
const MOST_WIDE: f64 = 1.4;
/// At maximum material Ⓜ, at least material Ⓛ, free state Ⓕ ...
const CIRCLED: [(char, char); 8] = [
    ('E', 'Ⓔ'),
    ('F', 'Ⓕ'),
    ('L', 'Ⓛ'),
    ('M', 'Ⓜ'),
    ('P', 'Ⓟ'),
    ('S', 'Ⓢ'),
    ('T', 'Ⓣ'),
    ('U', 'Ⓤ'),
];

struct Ring {
    centre: Point,
    radius: f64,
    own: Vec<Shape>,
}

/// The circle around a letter at this place, whole or as many strokes.
fn ring_at(ground: &Ground, spot: Point, em: f64) -> Option<Ring> {
    let (mut strokes, mut of): (Vec<Stroke>, Vec<Shape>) = (Vec::new(), Vec::new());
    let is_here = |centre: Point| distance(centre, spot) < 0.35 * em;
    for shape in ground.near.within(around(spot, MOST_WIDE * em)) {
        match shape {
            Shape::Line(i) => {
                strokes.push(ground.lines[i].ends);
                of.push(shape);
            }
            Shape::Arc(i) => {
                let a = &ground.arcs[i];
                let is_small = a.radius < MOST_WIDE * em;
                if is_small && a.sweep > 5.5 && a.radius > 0.4 * em && is_here(a.centre) {
                    return Some(Ring {
                        centre: a.centre,
                        radius: a.radius,
                        own: vec![shape],
                    });
                }
                if is_small {
                    let points = a.points(8);
                    strokes.extend(points.windows(2).map(|p| [p[0], p[1]]));
                    of.resize(strokes.len(), shape);
                }
            }
        }
    }
    let found = (strokes.len() < MOST).then(|| ring_of(&strokes, 2.0 * em))??;
    (found.radius > 0.4 * em && is_here(found.centre)).then(|| Ring {
        centre: found.centre,
        radius: found.radius,
        own: found.own.into_iter().map(|i| of[i]).collect(),
    })
}

/// The run with its last letter as a sign, when that stands in a circle and in a tolerance frame.
fn as_sign(ground: &Ground, r: &Run) -> Option<(Run, Vec<Shape>)> {
    let letter = r.text.chars().last().filter(char::is_ascii_uppercase)?;
    let before = &r.text[..r.text.len() - 1];
    if !(before.is_empty() || before.ends_with(|c: char| c == ' ' || c.is_ascii_digit())) {
        return None;
    }
    let ring = ring_at(
        ground,
        r.corner(r.x1 - 0.4 * r.size, r.y + 0.35 * r.size),
        r.size,
    )?;
    let mut whole = r.clone();
    if before.is_empty() {
        // A letter by itself is often smaller than the text of its frame. The circle is as high as that text, and stands for it.
        whole.size = 2.0 * ring.radius;
        whole.y = r.local(ring.centre)[1] - 0.7 * ring.radius;
    }
    whole.frame = Some(frame(ground, &whole).filter(|f| f.cells() > 1)?);
    let sign = CIRCLED.iter().find(|c| c.0 == letter);
    whole.text = match sign {
        Some((_, sign)) => format!("{before}{sign}"),
        None => format!("{before}{letter}?"),
    };
    Some((whole, ring.own))
}

/// The texts in tolerance frames, and the circles around letters there: these are no signs of their own.
pub fn framed(ground: &Ground, runs: &[Run], others: &[Option<Why>]) -> (Vec<Run>, HashSet<Shape>) {
    let mut aside = ground.aside.clone();
    let mut out = Vec::new();
    for (r, why) in runs.iter().zip(others) {
        if !matches!(why, Some(Why::Frame | Why::Letter)) {
            continue;
        }
        if let Some((sign, own)) = as_sign(ground, r) {
            aside.extend(own);
            out.push(sign);
        } else if *why == Some(Why::Frame) {
            out.push(r.clone());
        }
    }
    (out, aside)
}
