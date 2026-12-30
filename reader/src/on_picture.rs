//! A shaded picture of the part, seen aslant, with its edges drawn over it as lines (#188). They are no view, and are left out.
//! Provenance: original code; plane geometry.

use crate::Page;
use crate::shapes::{Arc, Point, distance};
use crate::sizes::Sizes;
use std::collections::{BTreeMap, HashMap};

/// Points: a smaller picture is a logo.
const LARGE: f64 = 40.0;
/// Of the page: what covers more is a sheet that was scanned, or the ground of all of it.
const MOST: f64 = 0.35;
/// So much of a piece lies on the picture: its edges go a little out of it at some places.
const ON: f64 = 0.9;
/// Of the length of its lines, so much runs neither level nor upright. A shaded view has nearly all of them level or upright.
const ASLANT: f64 = 0.4;
/// Of the page, both ways: the frame goes around everything, and holds no piece as a view does.
const FRAME: f64 = 0.8;
/// Points: ends that are so near to each other are one corner.
const CORNER: f64 = 0.3;
/// Points: how far a line that leads from a mark to the edges goes on behind the mark, and how far from the edges it begins.
const REACH: f64 = 10.0;

type Area = [f64; 4];

const NOWHERE: Area = [f64::MAX, f64::MAX, f64::MIN, f64::MIN];

fn is_in(b: &Area, p: &Point) -> bool {
    (0..2).all(|k| b[k] - 1.0 < p[k] && p[k] < b[k + 2] + 1.0)
}

fn grown(b: Area, p: &Point) -> Area {
    [
        b[0].min(p[0]),
        b[1].min(p[1]),
        b[2].max(p[0]),
        b[3].max(p[1]),
    ]
}

fn along(arc: &Arc) -> Vec<Point> {
    let at = |i: i32| {
        let (up, right) = (arc.from + arc.sweep * f64::from(i) / 16.0).sin_cos();
        [
            arc.centre[0] + arc.radius * right,
            arc.centre[1] + arc.radius * up,
        ]
    };
    (0..=16).map(at).collect()
}

/// How far a place is from a box; 0 inside of it.
fn from_box(b: &Area, p: &Point) -> f64 {
    let [x, y] = [0, 1].map(|k| (b[k] - p[k]).max(p[k] - b[k + 2]).max(0.0));
    x.hypot(y)
}

/// Which way c lies from the line a to b, and how far.
fn aside(a: Point, b: Point, c: Point) -> f64 {
    let area = (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
    area / distance(a, b).max(1e-9)
}

/// Whether this line leads from the mark to the box, as an extension line does.
fn leads([p, q]: [Point; 2], mark: Point, b: &Area) -> bool {
    let is_first = distance(p, mark) < distance(q, mark);
    let (near, far) = if is_first { (p, q) } else { (q, p) };
    aside(near, far, mark).abs() < 1.0
        && distance(near, mark) < REACH
        && from_box(b, &far) < REACH.min(from_box(b, &mark) - 1.0)
}

/// The corners of the shape that a string around all of these places has, in their order.
fn around(mut all: Vec<Point>) -> Vec<Point> {
    all.sort_by(|a, b| a[0].total_cmp(&b[0]).then(a[1].total_cmp(&b[1])));
    all.dedup();
    let half = |places: &mut dyn Iterator<Item = &Point>| {
        let mut out: Vec<Point> = Vec::new();
        for p in places {
            while out.len() > 1 && aside(out[out.len() - 2], out[out.len() - 1], *p) <= 0.0 {
                out.pop();
            }
            out.push(*p);
        }
        out.pop();
        out
    };
    let mut out = half(&mut all.iter());
    out.extend(half(&mut all.iter().rev()));
    out
}

fn is_within(string: &[Point], p: &Point) -> bool {
    let next = string.iter().cycle().skip(1);
    let mut sides = string.iter().zip(next);
    string.len() > 2 && sides.all(|(a, b)| aside(*a, *b, *p) > -CORNER)
}

/// Edges that go on in each other at their ends.
struct Piece {
    /// The numbers of its strokes: the lines of the page, and behind them its arcs.
    all: Vec<usize>,
    area: Area,
}

impl Piece {
    fn is_inside_of(&self, views: &[&Piece]) -> bool {
        let corners = [[self.area[0], self.area[1]], [self.area[2], self.area[3]]];
        let holds = |v: &&Piece| corners.iter().all(|c| is_in(&v.area, c));
        views.iter().any(holds)
    }
}

struct Strokes(Vec<Vec<Point>>);

impl Strokes {
    /// How long a stroke is, and how much of it lies in the box.
    fn long(&self, i: usize, b: &Area) -> [f64; 2] {
        let steps = self.0[i].windows(2).flat_map(|w| {
            let long = distance(w[0], w[1]);
            let n = (long / 3.0).ceil().clamp(1.0, 1000.0);
            (0..n as usize).map(move |k| {
                let t = (k as f64 + 0.5) / n;
                (long / n, [0, 1].map(|j| w[0][j] + (w[1][j] - w[0][j]) * t))
            })
        });
        steps.fold([0.0, 0.0], |[all, on], (long, p)| {
            [all + long, on + if is_in(b, &p) { long } else { 0.0 }]
        })
    }

    /// Those of `edges` that meet at their ends, together.
    fn pieces(&self, edges: &[usize]) -> Vec<Piece> {
        let mut root: Vec<usize> = (0..edges.len()).collect();
        fn top(root: &mut [usize], mut i: usize) -> usize {
            while root[i] != i {
                root[i] = root[root[i]];
                i = root[i];
            }
            i
        }
        let mut corners: HashMap<(i64, i64), Vec<(Point, usize)>> = HashMap::new();
        for (n, i) in edges.iter().enumerate() {
            let stroke = &self.0[*i];
            for p in stroke.first().into_iter().chain(stroke.last()) {
                let cell = p.map(|v| (v / CORNER).floor() as i64);
                for (x, y) in (-1..=1).flat_map(|x| (-1..=1).map(move |y| (x, y))) {
                    let here = corners.get(&(cell[0] + x, cell[1] + y));
                    // One of a cell is enough: the others of it are joined with that one.
                    let other = here.and_then(|h| h.iter().find(|q| distance(q.0, *p) < CORNER));
                    if let Some((_, other)) = other {
                        let (a, b) = (top(&mut root, n), top(&mut root, *other));
                        root[a] = b;
                    }
                }
                let here = corners.entry((cell[0], cell[1])).or_default();
                if here.len() < 4 {
                    here.push((*p, n));
                }
            }
        }
        let mut out: BTreeMap<usize, Piece> = BTreeMap::new();
        for (n, i) in edges.iter().enumerate() {
            let piece = out.entry(top(&mut root, n)).or_insert(Piece {
                all: Vec::new(),
                area: NOWHERE,
            });
            piece.all.push(*i);
            piece.area = self.0[*i].iter().fold(piece.area, grown);
        }
        out.into_values().collect()
    }

    fn places<'a>(&'a self, p: &'a Piece) -> impl Iterator<Item = &'a Point> {
        p.all.iter().flat_map(|i| &self.0[*i])
    }

    /// Those of the pieces on a picture that show the part aslant, with what lies between their edges. Another piece that runs
    /// level and upright is a view on an empty corner of the picture. It stays, and what is inside of it too.
    fn seen_aslant<'a>(&self, on: Vec<&'a Piece>) -> Vec<&'a Piece> {
        let is_slanted = |p: &&Piece| self.aslant(&p.all) > ASLANT;
        let (slanted, level): (Vec<&Piece>, Vec<&Piece>) = on.into_iter().partition(is_slanted);
        let string = around(
            slanted
                .iter()
                .flat_map(|p| self.places(p))
                .copied()
                .collect(),
        );
        let is_between = |p: &&Piece| self.places(p).all(|c| is_within(&string, c));
        let (mut out, views): (Vec<&Piece>, Vec<&Piece>) = level.into_iter().partition(is_between);
        out.extend(slanted.into_iter().filter(|p| !p.is_inside_of(&views)));
        out
    }

    /// Of the straight strokes: how much of their length runs neither level nor upright.
    fn aslant(&self, all: &[usize]) -> f64 {
        let (mut whole, mut aslant) = (0.0, 0.0);
        for [p, q] in all
            .iter()
            .filter_map(|i| <[Point; 2]>::try_from(self.0[*i].as_slice()).ok())
        {
            let long = distance(p, q);
            whole += long;
            if (p[0] - q[0]).abs().min((p[1] - q[1]).abs()) > 0.05 * long {
                aslant += long;
            }
        }
        if whole > 0.0 { aslant / whole } else { 0.0 }
    }
}

impl Page {
    /// The strokes that are drawn as wide as the edges.
    fn edges(&self) -> Vec<usize> {
        let lines = self.lines.iter().map(|(_, pen)| pen.as_ref());
        let pens: Vec<_> = lines
            .chain(self.arcs.iter().map(|(_, pen)| Some(pen)))
            .collect();
        let whole = pens.iter().flatten().filter(|p| p.dash == "none");
        let widest = whole.map(|p| p.width).fold(0.0, f64::max);
        let is_edge = |i: &usize| pens[*i].is_some_and(|p| p.dash == "none" && p.width == widest);
        (0..pens.len()).filter(is_edge).collect()
    }

    /// Leaves out the edges that are drawn over shaded pictures of the part, when no size has a mark at them.
    pub fn without_pictures(&mut self, sizes: &Sizes) {
        let [wide, high] = [self.width, self.height];
        let size = |b: &Area| [b[2] - b[0], b[3] - b[1]];
        let fits = |b: &&Area| {
            let [w, h] = size(b);
            w.min(h) > LARGE && w * h < MOST * wide * high
        };
        let boxes: Vec<Area> = self.picture_boxes.0.iter().filter(fits).copied().collect();
        if boxes.is_empty() {
            return;
        }
        let lines = self.lines.iter().map(|(l, _)| l.to_vec());
        let strokes = Strokes(
            lines
                .chain(self.arcs.iter().map(|(a, _)| along(a)))
                .collect(),
        );
        let pieces = strokes.pieces(&self.edges());
        let mut gone = vec![false; strokes.0.len()];
        for b in &boxes {
            let on = |p: &&Piece| {
                let long = p.all.iter().map(|i| strokes.long(*i, b));
                let [all, on] = long.fold([0.0; 2], |s, l| [s[0] + l[0], s[1] + l[1]]);
                on > ON * all
            };
            let (on, off): (Vec<&Piece>, Vec<&Piece>) = pieces.iter().partition(on);
            let is_frame = |p: &&Piece| {
                let [w, h] = size(&p.area);
                w > FRAME * wide && h > FRAME * high
            };
            let views: Vec<&Piece> = off.into_iter().filter(|p| !is_frame(p)).collect();
            let on: Vec<&Piece> = on.into_iter().filter(|p| !p.is_inside_of(&views)).collect();
            let whole: Vec<usize> = on.iter().flat_map(|p| p.all.clone()).collect();
            let its = strokes.seen_aslant(on);
            let all: Vec<usize> = its.iter().flat_map(|p| p.all.clone()).collect();
            let area = its.iter().fold(NOWHERE, |a, p| {
                grown(grown(a, &[p.area[0], p.area[1]]), &[p.area[2], p.area[3]])
            });
            // A mark stands on the edges, or a line that is none of them leads from it to them.
            let is_at = |p: &Point| {
                let mut lines = self.lines.iter().enumerate();
                is_in(&area, p) || lines.any(|(i, l)| leads(l.0, *p, &area) && !all.contains(&i))
            };
            // One mark is enough: the size, or a line that it touches, would lose these edges. A line without a number is one of a size.
            let its_marks = sizes
                .sizes
                .iter()
                .flat_map(|s| s.points.iter().chain(&s.alike));
            let is_sized = its_marks.chain(sizes.bare.iter().flatten()).any(is_at);
            if !is_sized && strokes.aslant(&whole) > ASLANT {
                // Two pictures can lie over each other.
                self.drawn_over += usize::from(all.iter().any(|i| !gone[*i]));
                all.iter().for_each(|i| gone[*i] = true);
            }
        }
        let mut gone = gone.into_iter();
        self.lines.retain(|_| !gone.next().unwrap_or(false));
        self.arcs.retain(|_| !gone.next().unwrap_or(false));
    }
}
