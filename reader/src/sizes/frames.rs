//! The words of a tolerance frame, cell by cell (#6, #111). The first cell is one of the 14 symbols or a "?": what is not known there
//! is never left out and never shown as another sign. Nothing here goes into a size.
//! Provenance: port of `web/page/read-frames.js`, of this repository; the form of a frame: ASME Y14.5 and ISO 1101.

use super::areas::Why;
use super::beside::at_frames;
use super::boxes::Frame;
use super::circled::framed;
use super::frame_signs::{Strokes, symbol_like, symbol_of};
use super::geometry::{Area, box_of, round};
use super::ground::{Ground, Shape};
use super::join::Item;
use super::run::Run;
use super::sign::{Sign, sign_in};
use crate::shapes::{Point, distance};
use std::collections::HashSet;

/// Strokes in one cell.
const MOST: usize = 400;
/// A symbol, a tolerance and three datums.
const CELLS: usize = 5;

/// A tolerance frame: its cells with a line between them, and its box.
#[derive(Clone, Debug, PartialEq)]
pub struct InFrame {
    pub text: String,
    pub corners: [Point; 4],
    /// The middles of the sizes that it stands at. What it says is not read into them.
    pub sizes: Vec<Point>,
}

fn is_unknown(text: &str) -> bool {
    text.contains(['?', '\u{fffd}'])
}

/// A cell in the axes of a run: from u0 to u1, from low to high.
#[derive(Clone, Copy)]
struct Cell {
    u0: f64,
    u1: f64,
    low: f64,
    high: f64,
}

impl Cell {
    fn of(f: &Frame, i: usize) -> Self {
        Self {
            u0: f.posts[i],
            u1: f.posts[i + 1],
            low: f.low,
            high: f.high,
        }
    }

    fn tall(self) -> f64 {
        self.high - self.low
    }

    fn holds(self, [x, y]: Point) -> bool {
        let e = 0.03 * self.tall();
        x > self.u0 + e && x < self.u1 - e && y > self.low + e && y < self.high - e
    }

    fn area(self, r: &Run) -> Area {
        r.area(self.u0, self.u1, self.low, self.high)
    }
}

fn arc_points(ground: &Ground, i: usize, r: &Run) -> Vec<Point> {
    let arc = &ground.arcs[i];
    let n = (arc.sweep / 0.15).ceil().max(6.0) as usize;
    arc.points(n).into_iter().map(|p| r.local(p)).collect()
}

fn fills(ground: &Ground, r: &Run, cell: Cell) -> Vec<Vec<Point>> {
    let all = ground.shapes.within(cell.area(r)).into_iter();
    all.map(|i| ground.fills[i].iter().map(|p| r.local(*p)).collect())
        .collect()
}

/// The strokes of a cell. None: something runs through it and can hide what stands there, or they are too many.
fn strokes(ground: &Ground, r: &Run, cell: Cell) -> Option<Strokes> {
    let mut out = Strokes::new();
    for shape in ground.near.within(cell.area(r)) {
        match shape {
            Shape::Line(i) => {
                let [a, b] = ground.lines[i].ends.map(|p| r.local(p));
                if cell.holds(a) && cell.holds(b) {
                    out.push(vec![a, b]);
                    continue;
                }
                let at = |k: i32| {
                    let t = f64::from(k) / 40.0;
                    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]
                };
                let inside = (0..=40).filter(|k| cell.holds(at(*k))).count() as f64;
                if inside * distance(a, b) > 40.0 * 0.12 * cell.tall() {
                    return None;
                }
            }
            Shape::Arc(i) => {
                let points = arc_points(ground, i, r);
                match points.iter().filter(|p| cell.holds(**p)).count() {
                    n if n == points.len() => out.push(points),
                    0 => {}
                    _ => return None,
                }
            }
        }
        if out.len() > MOST {
            return None;
        }
    }
    for mut points in fills(ground, r, cell) {
        if points.iter().all(|p| cell.holds(*p)) {
            points.extend(points.first().copied());
            out.push(points);
        }
    }
    (out.len() <= MOST).then_some(out)
}

/// The symbol that is drawn in a cell; "?" for something else, and for nothing.
fn symbol_in(ground: &Ground, r: &Run, cell: Cell) -> String {
    let found = strokes(ground, r, cell).and_then(|all| Some((symbol_like(&all)?, all)));
    let Some((sign, all)) = found else {
        return "?".into();
    };
    // One level line is a symbol only in the middle of its cell and as long as one: else it can be a dash or a rest.
    let [x0, _, x1, _] = box_of(&all.concat());
    let y = all[0][0][1];
    let is_whole =
        x1 - x0 > 0.4 * cell.tall() && (y - (cell.low + cell.high) / 2.0).abs() < 0.2 * cell.tall();
    if sign == '⏤' && !is_whole {
        return "?".into();
    }
    sign.into()
}

/// Does something stand beside the texts of a cell that is in none of them, as a letter in a circle that is drawn as lines?
fn has_more(ground: &Ground, aside: &HashSet<Shape>, r: &Run, own: &[&Run], cell: Cell) -> bool {
    let e = 0.03 * cell.tall();
    // Corners of short strokes: many of them can be a circle.
    let mut small: Vec<Point> = Vec::new();
    let mut loose = |points: &[Point]| {
        let [a, b, c, d] = box_of(points);
        let mid = (a + c) / 2.0;
        let inside = a > cell.u0 + e && c < cell.u1 - e && b > cell.low + e && d < cell.high - e;
        let of = |o: &&Run| mid > o.x0 - 0.1 * r.size && mid < o.x1 + 0.1 * r.size;
        if !inside || own.iter().any(of) {
            return false;
        }
        small.extend([[a, b], [c, d]]);
        (c - a).max(d - b) > 0.2 * r.size
    };
    for shape in ground.near.within(cell.area(r)) {
        if aside.contains(&shape) {
            continue;
        }
        let points = match shape {
            Shape::Line(i) => ground.lines[i].ends.map(|p| r.local(p)).to_vec(),
            Shape::Arc(i) => arc_points(ground, i, r),
        };
        if loose(&points) {
            return true;
        }
    }
    if fills(ground, r, cell).iter().any(|f| loose(f)) {
        return true;
    }
    let [a, b, c, d] = box_of(&small);
    (c - a).max(d - b) > 0.4 * r.size
}

/// The higher cell on the left that two or more rows of a frame share.
fn shared(ground: &Ground, r: &Run, f: &Frame) -> Option<Cell> {
    let (x, h) = (f.x0(), f.high - f.low);
    let area = r.area(x - 3.5 * h, x + 0.3 * h, f.low - 3.0 * h, f.high + 3.0 * h);
    let lines: Vec<[Point; 2]> = r.lines(ground, area).into_iter().map(|l| l.1).collect();
    let is_flat = |y: f64, u0: f64| {
        lines.iter().any(|[a, b]| {
            (a[1] - y).abs() < 0.3
                && (b[1] - y).abs() < 0.3
                && a[0].min(b[0]) < u0 + 1.0
                && a[0].max(b[0]) > x - 1.0
        })
    };
    let steep = lines.iter().filter(|[a, b]| (a[0] - b[0]).abs() < 0.3);
    let cells = steep.map(|[a, b]| Cell {
        u0: a[0],
        u1: x,
        low: a[1].min(b[1]),
        high: a[1].max(b[1]),
    });
    let left = cells.filter(|c| {
        c.u0 < x - 0.6 * h
            && c.low < f.low + 0.6
            && c.high > f.high - 0.6
            && c.tall() > 1.7 * h
            && is_flat(c.low, c.u0)
            && is_flat(c.high, c.u0)
    });
    left.max_by(|a, b| a.u0.total_cmp(&b.u0))
}

/// The first cell holds letters that are no symbol. Rows of one frame can share the symbol before them; else it is not known.
fn first(ground: &Ground, r: &Run, f: &Frame, own: &str) -> String {
    let sign = shared(ground, r, f).map_or("?".into(), |c| symbol_in(ground, r, c));
    match own {
        "?" | "\u{fffd}" => sign,
        _ => format!("{sign} | {own}"),
    }
}

fn words(ground: &Ground, aside: &HashSet<Shape>, f: &Frame, list: &[&Run]) -> String {
    let r = list[0];
    let mut cells = Vec::new();
    for i in 0..f.cells() {
        let cell = Cell::of(f, i);
        let at = |o: &Run| r.local(o.middle())[0];
        let mut said: Vec<&Run> = list.to_vec();
        said.retain(|o| at(o) > cell.u0 && at(o) < cell.u1);
        said.sort_by(|a, b| at(a).total_cmp(&at(b)));
        let own: Vec<&str> = said.iter().map(|o| o.text.as_str()).collect();
        let own = own.join(" ");
        cells.push(match (own.is_empty(), i) {
            (false, 0) => symbol_of(&own).map_or_else(|| first(ground, r, f, &own), String::from),
            (false, _) if has_more(ground, aside, r, &said, cell) => format!("{own} ?"),
            (false, _) => own,
            (true, 0) => symbol_in(ground, r, cell),
            (true, _) => match sign_in(ground, r, cell.u0 + 0.5, cell.u1 - 0.5) {
                Sign::Known(c) => c.into(),
                _ => "?".into(),
            },
        });
    }
    // With the symbol that two rows share. No frame is sure that has no number for its tolerance, or too many cells.
    let text = cells.join(" | ");
    let all: Vec<&str> = text.split(" | ").collect();
    let has_number = |c: &&str| c.contains(|c: char| c.is_ascii_digit());
    let odd = !all.get(1).is_some_and(has_number) || all.len() > CELLS;
    let text = match odd && !is_unknown(&text) {
        true => format!("{text} | ?"),
        false => text,
    };
    match is_unknown(&text) {
        true => format!("{text} (tolerance, not read)"),
        false => text,
    }
}

/// The frames of the page. "?" stands for each sign that is not known.
pub fn frames(
    ground: &Ground,
    runs: &[Run],
    others: &[Option<Why>],
    items: &[Item],
) -> Vec<InFrame> {
    let (all, aside) = framed(ground, runs, others);
    let stands_at = at_frames(items, runs, others);
    let mut groups: Vec<([i64; 4], &Frame, Vec<&Run>)> = Vec::new();
    for r in &all {
        let Some(f) = &r.frame else { continue };
        let ends = [r.corner(f.x0(), f.low), r.corner(f.x1(), f.low)];
        let [[a, b], [c, d]] = ends.map(|p| p.map(|v| (v / 2.0).round() as i64));
        let key = [a, b, c, d];
        match groups.iter_mut().find(|g| g.0 == key) {
            Some(g) => g.2.push(r),
            None => groups.push((key, f, vec![r])),
        }
    }
    let of = |(_, f, list): ([i64; 4], &Frame, Vec<&Run>)| {
        let r = list[0];
        let corners = [
            r.corner(f.x0(), f.low),
            r.corner(f.x1(), f.low),
            r.corner(f.x1(), f.high),
            r.corner(f.x0(), f.high),
        ];
        let at = corners[0];
        let near = stands_at.iter().filter(|n| distance(n.0, at) < 1.5);
        InFrame {
            text: words(ground, &aside, f, &list),
            sizes: near.map(|n| n.1).collect(),
            corners: corners.map(round),
        }
    };
    groups.into_iter().map(of).collect()
}

/// Where the texts stand that a size has taken.
pub fn joined(runs: &[Run], others: &[Option<Why>]) -> Vec<[Point; 4]> {
    let taken = runs.iter().zip(others);
    let taken = taken.filter(|(_, why)| **why == Some(Why::Joined));
    taken.map(|(r, _)| r.corners(0.0).map(round)).collect()
}
