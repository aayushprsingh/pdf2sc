//! Words and numbers that are drawn as lines on a sheet whose other texts were read (#50). A sheet with sizes has much that looks a
//! little like a row of letters: threads, the teeth of a gear, holes, hatching. So this asks for more than `letters_drawn`: letters of
//! one height that stand on one line, close together, with more than one stroke each, and not all of one form.
//! Provenance: original code.

use super::doubt::Doubt;
use super::drawn::{CROWD, Group, HIGH, LOW, groups_of};
use super::geometry::{Area, along, box_of, grown, holds, middle};
use super::join::Item;
use super::near::{Near, Work};
use crate::shapes::Point;
use crate::{Page, Text};
use std::collections::BTreeSet;

/// Letters: fewer are a sign, or the name of a view.
const WORD: usize = 3;
/// Of the height of the letters: so far apart are two of them at most, and so little higher or lower is one.
const GAP: f64 = 0.8;
const OFF: f64 = 0.12;
/// Of its height: so wide is a letter.
const WIDE: [f64; 2] = [0.2, 1.3];

/// From the foot of its first letter to the head of its last one, y down.
fn area_of(t: &Text) -> Area {
    let up = [t.along[1], -t.along[0]];
    let end = along(t.at, t.along, t.width);
    box_of(&[
        t.at,
        end,
        along(t.at, up, t.height),
        along(end, up, t.height),
    ])
}

/// The boxes of the drawn words that lie level or upright on the page, each once.
fn drawn_words(page: &Page) -> Vec<Area> {
    let texts: Vec<Area> = page.texts.iter().map(area_of).collect();
    let work = Work::default();
    let mut read: Near<usize> = Near::new(&work);
    for (i, b) in texts.iter().enumerate() {
        read.add(i, *b);
    }
    // The form of a letter that is there as a text too is no loss.
    let is_free = |g: &Group| {
        let [x0, y0, x1, y1] = g.area;
        let at = middle([x0, y0], [x1, y1]);
        let over = read.within([at[0], at[1], at[0], at[1]]);
        !over.into_iter().any(|i| holds(texts[i], at, 0.0))
    };
    let all: Vec<Group> = groups_of(page).into_iter().filter(is_free).collect();
    let mut near: Near<usize> = Near::new(&work);
    for (i, g) in all.iter().enumerate() {
        near.add(i, g.area);
    }
    let mut out: Vec<Area> = Vec::new();
    for along in [0, 1] {
        let mut seen = BTreeSet::new();
        for i in 0..all.len() {
            let word = row(&all, &near, along, i, &mut seen);
            if is_word(&word, along) {
                let corners = word
                    .iter()
                    .flat_map(|g| [[g.area[0], g.area[1]], [g.area[2], g.area[3]]]);
                out.push(box_of(&corners.collect::<Vec<_>>()));
            }
        }
    }
    out
}

/// The drawn words of the page. Each size and thread beside one asks for a look.
pub fn drawn_beside(page: &Page, items: &mut [Item]) -> Vec<Area> {
    let words = drawn_words(page);
    let is_at_one = |i: &&mut Item| is_beside(&words, &i.run.corners(0.0));
    for item in items.iter_mut().filter(is_at_one) {
        let reads = std::iter::once(&mut item.main).chain(&mut item.more);
        reads.for_each(|read| read.doubt(Doubt::DrawnText));
    }
    words
}

/// Whether one of these words stands in this row of a table of holes: it can be a thread or a depth of that hole (#201).
pub fn is_in_row(words: &[Area], row: &Area) -> bool {
    let on = |w: &Area| (0..2).all(|k| w[k] <= row[k + 2] && w[k + 2] >= row[k]);
    words.iter().any(on)
}

/// Does one of these words stand at a text with these corners, not farther away than its own letters are high? It can be the
/// tolerance or the count of that size, or a digit of it.
fn is_beside(words: &[Area], corners: &[Point; 4]) -> bool {
    let text = box_of(corners);
    words.iter().any(|w| {
        let high = (w[2] - w[0]).min(w[3] - w[1]);
        let w = grown(*w, high);
        (0..2).all(|k| w[k] <= text[k + 2] && w[k + 2] >= text[k])
    })
}

/// Across the row: how high the letter is.
fn high(b: &Area, along: usize) -> f64 {
    b[3 - along] - b[1 - along]
}

/// All that stands in one row with this one.
fn row<'a>(
    all: &'a [Group],
    near: &Near<usize>,
    along: usize,
    first: usize,
    seen: &mut BTreeSet<usize>,
) -> Vec<&'a Group> {
    let (mut out, mut next) = (Vec::new(), vec![first]);
    while let Some(i) = next.pop() {
        let b = all[i].area;
        let h = high(&b, along);
        if !(LOW..=HIGH).contains(&h) || !seen.insert(i) {
            continue;
        }
        out.push(&all[i]);
        let beside = near.within(grown(b, GAP * h));
        if beside.len() > CROWD {
            continue;
        }
        let is_level = |o: &Area| {
            let ends = [1 - along, 3 - along];
            ends.iter().all(|k| (o[*k] - b[*k]).abs() <= OFF * h)
        };
        next.extend(beside.into_iter().filter(|o| is_level(&all[*o].area)));
    }
    out
}

fn is_word(row: &[&Group], along: usize) -> bool {
    // A single line can be a 1 or an I. It makes no word.
    let form = |g: &&&Group| {
        let wide = (g.area[2 + along] - g.area[along]) / high(&g.area, along);
        let is_letter = g.strokes > 1 && (WIDE[0]..=WIDE[1]).contains(&wide);
        is_letter.then(|| (g.strokes, (10.0 * wide).round() as i64))
    };
    let forms: Vec<(usize, i64)> = row.iter().filter_map(|g| form(&g)).collect();
    forms.len() >= WORD && forms.iter().any(|f| *f != forms[0])
}
