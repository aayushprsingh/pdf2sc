//! A table of holes (#201): each row has a name, X, Y and a diameter, counted from a mark that says (0,0). Its numbers are taken off
//! the sheet before the sizes are read, and come back as sizes at the circles that they fit. What fits none is named.
//! Provenance: original code; plane geometry. The rules are docs/decisions/201-hole-table.md.

use super::callouts::is_harmless;
use super::hole_cells::{heads_more, is_no_name, others, says_more};
use super::letters::{tidy, upper};
use crate::shapes::{Arc, Point, distance};
use crate::{Page, Text};
use std::collections::HashSet;

/// Of the 6.28 of a full circle.
const WHOLE: f64 = 6.2;
const ACROSS: [&str; 7] = ["Ø", "DIA", "DIA.", "DIAM", "DIAMETER", "SIZE", "HOLE SIZE"];

/// What a table of holes was taken for.
#[derive(Clone, Debug, PartialEq)]
pub struct Holes {
    /// The circle that marks the origin, and its radius. It is no hole. A radius of 0: no circle there is only a mark.
    pub origin: Point,
    pub radius: f64,
    /// What stands at it.
    pub said: String,
    /// The rows that fit no circle.
    pub off: Vec<Off>,
}

/// A row of the table that fits no circle.
#[derive(Clone, Debug, PartialEq)]
pub struct Off {
    pub name: String,
    /// All of it, as it stands there.
    pub text: String,
    pub corners: [Point; 4],
}

pub struct Row {
    pub name: String,
    /// X, Y and the diameter as they are written.
    pub said: [String; 3],
    pub value: [f64; 3],
    pub at: Point,
    /// What else stands in it.
    pub more: Vec<String>,
    /// How high its letters are.
    pub high: f64,
}

pub struct Table {
    pub rows: Vec<Row>,
    /// The texts of the page that are explained by it.
    pub texts: HashSet<usize>,
    /// The one at the origin.
    pub mark: usize,
    /// From where to where its cells go.
    pub wide: Point,
    pub holes: Holes,
}

pub fn number(text: &str) -> Option<f64> {
    let text = tidy(text).replace(',', ".");
    let bare = text.strip_prefix(['+', '-']).unwrap_or(&text);
    let plain = bare.starts_with(|c: char| c.is_ascii_digit() || c == '.')
        && bare.chars().all(|c| c.is_ascii_digit() || c == '.');
    text.parse().ok().filter(|_| plain)
}

fn across(text: &str) -> Option<f64> {
    let text = tidy(text);
    number(text.strip_prefix('Ø').unwrap_or(&text).trim()).filter(|d| *d > 0.0)
}

fn is_name(text: &str) -> bool {
    let long = text.chars().count();
    (1..=4).contains(&long) && text.chars().all(|c| c.is_ascii_alphanumeric())
}

fn is_level(t: &Text) -> bool {
    t.along[0] > 0.999
}

pub fn beside(a: &Text, b: &Text) -> bool {
    (a.at[1] - b.at[1]).abs() < 0.3 * a.height.max(b.height)
}

/// Whether a cell stands below this head: at its left end, its right end or its middle.
pub fn below(t: &Text, head: &Text) -> bool {
    let [a, b] = [t, head].map(|t| [t.at[0], t.at[0] + t.width / 2.0, t.at[0] + t.width]);
    (0..3).any(|i| (a[i] - b[i]).abs() < t.height)
}

pub fn whole(page: &Page) -> impl Iterator<Item = &Arc> {
    let all = page.arcs.iter().filter(|(_, pen)| pen.dash == "none");
    all.map(|a| &a.0).filter(|a| a.sweep > WHOLE)
}

/// The one small circle at the one text that says (0,0).
fn origin_of(page: &Page) -> Option<(usize, Holes)> {
    let is = |t: &str| {
        let t: String = tidy(t).chars().filter(|c| *c != ' ').collect();
        let own = t.trim_start_matches(|c: char| c.is_ascii_alphabetic());
        matches!(own, "(0,0)" | "(0;0)" | "(0.0,0.0)") && t.len() - own.len() <= 6
    };
    let mut all = page.texts.iter().enumerate().filter(|t| is(&t.1.text));
    let (i, t) = all.next().filter(|_| all.next().is_none())?;
    let near = |c: &&Arc| {
        let x = c.centre[0].clamp(t.at[0], t.at[0] + t.width);
        let y = c.centre[1].clamp(t.at[1] - t.height, t.at[1]);
        c.radius < t.height && distance([x, y], c.centre) < 2.0 * t.height
    };
    let mut marks = whole(page).filter(near);
    let c = marks.next()?;
    marks.all(|o| distance(o.centre, c.centre) < 0.1).then(|| {
        let holes = Holes {
            origin: c.centre,
            radius: c.radius,
            said: tidy(&t.text),
            off: Vec::new(),
        };
        (i, holes)
    })
}

/// The one table of the page whose rows can all be read. One that is read only in part is none.
pub fn table_of(page: &Page) -> Option<Table> {
    let level = || {
        let all = page.texts.iter().enumerate();
        all.filter(|(_, t)| is_level(t) && !t.unsure)
    };
    let says = |t: &Text, word: &str| upper(&tidy(&t.text)) == word;
    let mut heads = level().filter(|(_, t)| says(t, "X")).filter_map(|x| {
        let right = || level().filter(|(_, t)| beside(t, x.1) && t.at[0] > x.1.at[0]);
        let y = right().find(|(_, t)| says(t, "Y"))?;
        let size = right().find(|(_, t)| ACROSS.iter().any(|w| says(t, w)))?;
        Some([x, y, size])
    });
    let heads = heads.next().filter(|_| heads.next().is_none())?;
    let [x, ..] = heads.map(|h| h.1);
    let mut texts: HashSet<usize> = heads.iter().map(|h| h.0).collect();
    let mut column: Vec<_> = level()
        .filter(|(_, t)| below(t, x) && t.at[1] > x.at[1] + 0.5 * x.height)
        .collect();
    column.sort_by(|a, b| a.1.at[1].total_cmp(&b.1.at[1]));
    let (mut rows, mut last, mut step) = (Vec::new(), x.at[1], 4.0 * x.height);
    let (mut names, mut firsts) = (Vec::new(), vec![x]);
    for (_, first) in column {
        let far = first.at[1] - last;
        let on_row = || level().filter(|(_, t)| beside(t, first));
        let cells = heads.map(|h| on_row().find(|(_, t)| below(t, h.1)));
        if far > 1.6 * step || cells[1].is_none() && cells[2].is_none() {
            break;
        }
        let [Some(a), Some(b), Some(c)] = cells else {
            return None;
        };
        // The nearest one to the left.
        let name = on_row().filter(|(_, t)| t.at[0] + t.width < a.1.at[0]);
        let name = name.max_by(|a, b| a.1.at[0].total_cmp(&b.1.at[0]))?;
        let own = tidy(&name.1.text);
        if !is_name(&own) || is_no_name(name.1) {
            return None;
        }
        names.push(name.1);
        firsts.push(first);
        texts.extend([name.0, a.0, b.0, c.0]);
        rows.push(Row {
            name: own,
            value: [number(&a.1.text)?, number(&b.1.text)?, across(&c.1.text)?],
            said: [a, b, c].map(|t| tidy(&t.1.text)),
            at: a.1.at,
            more: Vec::new(),
            high: a.1.height,
        });
        step = if rows.len() > 1 { far } else { step };
        last = first.at[1];
    }
    if rows.len() < 2 || !are_names(&rows) {
        return None;
    }
    let columns = heads.iter().map(|h| h.1).chain(names.iter().copied());
    let wide = columns.fold([f64::INFINITY, f64::NEG_INFINITY], |[a, b], t| {
        [a.min(t.at[0]), b.max(t.at[0] + t.width)]
    });
    let (cells, wide) = others(page, &texts, &firsts, wide)?;
    for t in cells {
        let own = tidy(&t.text);
        let off = |i: &usize| (names[*i].at[1] - t.at[1]).abs();
        let row = (0..names.len()).min_by(|a, b| off(a).total_cmp(&off(b)))?;
        let before = t.at[0] + t.width / 2.0 < names[row].at[0];
        if t.unsure || !is_level(t) || before || heads.iter().any(|h| below(t, h.1)) {
            return None;
        }
        if beside(t, x) {
            if heads_more(&own) {
                return None;
            }
        } else if !own.chars().all(|c| "-./".contains(c)) && !is_harmless(&own) {
            if says_more(t) {
                return None;
            }
            rows[row].more.push(own);
        }
    }
    let (mark, holes) = origin_of(page)?;
    texts.insert(mark);
    Some(Table {
        rows,
        texts,
        mark,
        wide,
        holes,
    })
}

/// Whether each row has its own one, and numbers count on. Else they can be depths, or how many holes there are.
fn are_names(rows: &[Row]) -> bool {
    let mut names: Vec<&String> = rows.iter().map(|r| &r.name).collect();
    names.sort_unstable();
    names.dedup();
    let numbers = rows.iter().map(|r| r.name.parse::<u32>().ok());
    let numbers: Option<Vec<u32>> = numbers.collect();
    let count_on = |n: Vec<u32>| n.windows(2).all(|w| w[1] == w[0] + 1);
    names.len() == rows.len() && numbers.is_none_or(count_on)
}
