//! Sizes of dimension lines that run close beside each other stand side by side, 6.25 and 3.75, as close as the words of one text,
//! and many files give them as one. The lines show that they are two (#301).
//! Provenance: original code; that a number stands in the gap of its dimension line is common practice.

use super::ground::Ground;
use super::level::wide;
use super::pattern::patterns;
use super::run::{Run, posts};
use crate::shapes::Point;

const NUMBER: &str = r"(?:\d+[.,]\d+|[.,]\d+|\d+)";

patterns! {
    /// A whole size, with its count, its tolerance and its second unit.
    ONE = new(r"(?<=^| )(?:\d{{1,3}} ?[X×] ?)?(?:S?[ØR] ?)?{NUMBER}(?: ?± ?{NUMBER})?(?: ?[(\[]{NUMBER}[)\]])?(?: THRU)?(?=$| )");
    /// Without a sign or a point it can be a part of something else: 1 1/2, 4 HOLES.
    ALONE = new(r"^(?:\d{{1,3}} ?[X×] ?)?(?:S?[ØR] ?{NUMBER}|\d*[.,]\d+)(?: ?± ?{NUMBER})?(?: ?[(\[]{NUMBER}[)\]])?(?: THRU)?$");
}

/// Letters: a longer text is no row of sizes.
const LONG: usize = 60;

/// Is it a whole size, and nothing that only belongs to another one?
pub fn is_size(text: &str) -> bool {
    ALONE.is(text)
}

/// Does an upright line end above this number, and does it go on below it?
fn in_gap(ground: &Ground, r: &Run, u0: f64, u1: f64) -> bool {
    let em = r.size;
    let (middle, slip) = ((u0 + u1) / 2.0, 0.35 * (u1 - u0));
    let area = r.area(middle - slip, middle + slip, r.y - 1.2 * em, r.y + 2.0 * em);
    let upright: Vec<[Point; 2]> = r
        .lines(ground, area)
        .into_iter()
        .map(|(_, [a, b])| if a[1] < b[1] { [a, b] } else { [b, a] })
        .filter(|[a, b]| (a[0] - b[0]).abs() < 0.05 * em && b[1] - a[1] > 0.8 * em)
        .filter(|[a, _]| (a[0] - middle).abs() < slip)
        .collect();
    let above = |[a, _]: &&[Point; 2]| a[1] > r.y + 0.6 * em;
    let below = |[_, b]: &&[Point; 2]| b[1] < r.y + 0.1 * em;
    let through = |[a, b]: &[Point; 2]| a[1] < r.y && b[1] > r.y + 0.7 * em;
    !upright.iter().any(through)
        && upright.iter().filter(above).any(|a| {
            let same = |b: &[Point; 2]| (a[0][0] - b[0][0]).abs() < 0.1 * em;
            upright.iter().filter(below).any(same)
        })
}

/// Are these two neighbours on one row two sizes, each in the gap of its own line?
pub fn are_two(ground: &Ground, a: &Run, b: &Run) -> bool {
    let whole = |r: &Run| {
        let found = ONE.find(&r.text);
        found.is_some_and(|f| f.all() == r.text) && in_gap(ground, r, r.x0, r.x1)
    };
    whole(a) && whole(b)
}

/// The sizes of one text, each as a run of its own; the text as it is when nothing shows that they are two.
pub fn apart(ground: &Ground, r: Run) -> Vec<Run> {
    let letters: Vec<char> = r.text.chars().collect();
    if letters.len() > LONG || !r.pieces.is_empty() || !letters.contains(&' ') {
        return vec![r];
    }
    let found = ONE.all(&r.text);
    let covered: usize = found.iter().map(|f| f.end() - f.start()).sum();
    if found.len() < 2 || covered + found.len() - 1 != letters.len() {
        return vec![r];
    }
    // The blank between them can be wider than one in the font.
    let each = ((r.x1 - r.x0) / wide(&letters)).min(r.size);
    let blanks = (found.len() - 1) as f64;
    let more = ((r.x1 - r.x0) - each * wide(&letters)) / blanks;
    let spots: Vec<[f64; 2]> = found
        .iter()
        .enumerate()
        .map(|(i, f)| {
            let at = |k: usize| r.x0 + each * wide(&letters[..k]) + more * i as f64;
            [at(f.start()), at(f.end())]
        })
        .collect();
    let own = spots.iter().all(|[a, b]| in_gap(ground, &r, *a, *b));
    let parted = || {
        let between = |s: &[[f64; 2]]| !posts(ground, &r, s[0][1], s[1][0]).is_empty();
        spots.windows(2).all(between)
    };
    if !own && !parted() {
        return vec![r];
    }
    let parts = found.iter().zip(&spots).map(|(f, [x0, x1])| Run {
        text: f.all(),
        x0: *x0,
        x1: *x1,
        ..r.clone()
    });
    parts.collect()
}
