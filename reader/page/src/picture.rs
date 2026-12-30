//! Has the page to be read as a picture too? Its drawing can be a picture among real words, as in a book (#50, #134), or the letters
//! of its sizes are drawn as lines (#111).
//! Provenance: port of `isPicture` and `besideLine` in `web/page/read-drawn.js`, of this repository.

use crate::sheet::PICTURE;
use pdf2sc_reader::Page;
use pdf2sc_reader::sizes::{NoSizes, Size, Sizes};

type Point = [f64; 2];
type Ends = [Point; 2];

/// In points: so near to the end of a line is what meets it.
const MEETS: f64 = 0.5;
/// More lines or numbers are not compared: then the sheet is none among the words of a book.
const MOST: usize = 2_000_000;

fn long([a, b]: Ends) -> f64 {
    (b[0] - a[0]).hypot(b[1] - a[1])
}

fn box_of(points: &[Point]) -> [f64; 4] {
    let begin = [
        f64::INFINITY,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::NEG_INFINITY,
    ];
    points.iter().fold(begin, |b, p| {
        [
            b[0].min(p[0]),
            b[1].min(p[1]),
            b[2].max(p[0]),
            b[3].max(p[1]),
        ]
    })
}

fn grown(b: [f64; 4], by: f64) -> [f64; 4] {
    [b[0] - by, b[1] - by, b[2] + by, b[3] + by]
}

/// Does a line run through a box? By the part of it that lies between each two sides (Liang and Barsky).
fn runs_through(b: [f64; 4], [p, q]: Ends) -> bool {
    let (mut from, mut to) = (0.0_f64, 1.0_f64);
    for i in [0, 1] {
        let d = q[i] - p[i];
        if d == 0.0 {
            if p[i] < b[i] || p[i] > b[i + 2] {
                return false;
            }
            continue;
        }
        let (s, t) = ((b[i] - p[i]) / d, (b[i + 2] - p[i]) / d);
        from = from.max(s.min(t));
        to = to.min(s.max(t));
    }
    from < to
}

fn is_across(a: Ends, b: Ends) -> bool {
    let [u, v] = [a, b].map(|[p, q]| [q[0] - p[0], q[1] - p[1]]);
    (u[0] * v[1] - u[1] * v[0]).abs() > 0.1 * long(a) * long(b)
}

/// Does a line of the drawing run close to this size, and does something meet it at an end: an arrow, or the line that it measures
/// from? At the rule over the number of a page nothing does.
fn beside_line(s: &Size, page: &Page) -> bool {
    let high = long([s.corners[0], s.corners[3]]);
    let around = grown(box_of(&s.corners), high);
    let close = page.lines.iter().map(|l| l.0);
    let mut close = close.filter(|l| runs_through(around, *l));
    close.any(|line| {
        line.iter().any(|end| {
            let at = grown([end[0], end[1], end[0], end[1]], MEETS);
            let [x0, y0, x1, y1] = at;
            let is_filled = page.fills.iter().any(|f| {
                let b = box_of(f);
                b[0] <= x1 && b[2] >= x0 && b[1] <= y1 && b[3] >= y0
            });
            let mut lines = page.lines.iter().map(|l| l.0);
            is_filled || lines.any(|o| is_across(line, o) && runs_through(at, o))
        })
    })
}

pub fn is_picture(page: &Page, sizes: &Sizes) -> bool {
    if page.pictured <= PICTURE {
        return false;
    }
    if sizes.sizes.is_empty() && sizes.notes.is_empty() {
        return true;
    }
    let is_placed = sizes.sizes.iter().any(|s| !s.points.is_empty());
    if is_placed || !sizes.bare.is_empty() || sizes.sizes.len() * page.lines.len() > MOST {
        return false;
    }
    !sizes.sizes.iter().any(|s| beside_line(s, page))
}

/// Its numbers are strokes or filled shapes, or no text of it was joined to a line while other letters are.
pub fn is_drawn(page: &Page, sizes: &Sizes) -> bool {
    let is_placed = sizes.sizes.iter().any(|s| !s.points.is_empty());
    let drawn = Some(NoSizes::Drawn);
    !is_placed && {
        let why = page.no_sizes(sizes);
        why == drawn || matches!(why, Some(NoSizes::NotJoined { .. }))
    }
}
