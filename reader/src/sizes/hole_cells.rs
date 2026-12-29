//! What else stands in the rows of a table of holes (#201), beside the name, X, Y and the diameter: a thread or a depth there would
//! get lost, so none of it is passed over.
//! Provenance: original code; plane geometry. The rules are docs/decisions/201-hole-table.md.

use super::hole_table::{below, beside};
use super::letters::{tidy, upper};
use super::run::run;
use super::threads::threads;
use super::words::{Mark, mark_of, read_run};
use crate::shapes::Point;
use crate::{Page, Text};
use std::collections::HashSet;

/// Of a hole, more than its place and its diameter.
const MORE: [&str; 17] = [
    "DEPTH", "DEEP", "THREAD", "TAP", "REAM", "CSK", "SINK", "BLIND", "QTY", "PCS", "TIEFE",
    "GEWIND", "深", "螺", "攻", "沉", "盲",
];
/// Heights of the letters: what is no farther from the table is a cell of it.
pub const GAP: f64 = 4.0;
/// So many texts beside a table, and so many steps from cell to cell, are looked at.
const MOST: usize = 400;
/// Letters of a cell that are read.
const LONG: usize = 60;

/// The texts in the rows that are not known. `rows`: one text of the head and of each row, from top to bottom; `span`: from where to
/// where the known ones go; it comes back as wide as all of the table. A cell is near the table, between its lines, or in a column with a text of another row. None: too many.
pub fn others<'a>(
    page: &'a Page,
    known: &HashSet<usize>,
    rows: &[&Text],
    mut span: Point,
) -> Option<(Vec<&'a Text>, Point)> {
    let (first, last) = (rows.first()?, rows.last()?);
    let high = |y: f64, more: f64| {
        y > first.at[1] - more * first.height && y < last.at[1] + more * last.height
    };
    let all = page.texts.iter().enumerate();
    let mut free: Vec<&Text> = all
        .filter(|(i, t)| !known.contains(i) && high(t.at[1], 0.5))
        .map(|(_, t)| t)
        .collect();
    if free.len() > MOST {
        return None;
    }
    let row = |t: &Text| rows.iter().position(|r| beside(t, r));
    let in_column = |t: &&Text| {
        let own = row(t);
        let other = |o: &&Text| row(o).is_some_and(|r| Some(r) != own) && below(t, o);
        own.is_some() && free.iter().any(other)
    };
    let mut found: Vec<&Text> = free.iter().filter(|t| in_column(t)).copied().collect();
    let level = page.lines.iter().map(|l| l.0);
    let level = level.filter(|[a, b]| (a[1] - b[1]).abs() < 0.1 && high(a[1], 2.5));
    let rules: Vec<Point> = level
        .map(|[a, b]| [a[0].min(b[0]), a[0].max(b[0])])
        .collect();
    free.retain(|t| !found.iter().any(|f| std::ptr::eq(*f, *t)));
    for t in &found {
        span = [span[0].min(t.at[0]), span[1].max(t.at[0] + t.width)];
    }
    for _ in 0..MOST {
        let before = span;
        for [a, b] in &rules {
            if *a < span[1] + 1.0 && *b > span[0] - 1.0 {
                span = [span[0].min(*a), span[1].max(*b)];
            }
        }
        let [from, to] = span;
        let is_near =
            |t: &&Text| t.at[0] < to + GAP * t.height && t.at[0] + t.width > from - GAP * t.height;
        let (near, far): (Vec<_>, Vec<_>) = free.into_iter().partition(is_near);
        free = far;
        for t in &near {
            span = [span[0].min(t.at[0]), span[1].max(t.at[0] + t.width)];
        }
        found.extend(near);
        if span == before {
            return Some((found, span));
        }
    }
    None
}

/// Whether the head of a column names something of a hole that is not read here.
pub fn heads_more(text: &str) -> bool {
    let up = upper(text);
    MORE.iter().any(|w| up.contains(w))
}

/// Whether a cell says more of a hole, by a number, a sign or a word that is known: M6, 12, 4X, H7, TAPPED.
pub fn says_more(t: &Text) -> bool {
    let own = tidy(&t.text);
    if own.chars().count() > LONG || heads_more(&own) || mark_of(&own).is_some() {
        return true;
    }
    let thread = |w: &str| threads(w).is_some();
    upper(&own).split(' ').any(thread) || is_read(t)
}

fn is_read(t: &Text) -> bool {
    read_run(&run(t, 0), None).iter().any(|r| !r.is_unread())
}

/// Whether what stands where the name should be is a thread, a count or a size: then it is another column. H1 and 1 are names.
pub fn is_no_name(t: &Text) -> bool {
    let own = tidy(&t.text);
    let number = own.chars().all(|c| c.is_ascii_digit());
    let count = matches!(mark_of(&own), Some(Mark::Count(_)));
    count || threads(&upper(&own)).is_some() || !number && is_read(t)
}
