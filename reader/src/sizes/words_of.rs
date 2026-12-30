//! What the words of a sheet with two units say about them: a note, the title block, the general tolerance. And the table beside a
//! drawing that turns inches into mm: it is for the person, and says nothing about the drawing.
//! Provenance: original code (#301). The names of the units and where they stand are those of unit.rs.

use super::Unit;
use super::areas::Why;
use super::convert::{Two, Written};
use super::letters::{tidy, upper};
use super::main_unit::other;
use super::pattern::patterns;
use super::run::{Run, over};
use super::unit::units_of;
use super::unit_signs::{INCH_LIMIT, MM_LIMIT};
use std::collections::HashSet;

/// Rows of a table of conversions.
const ROWS: usize = 2;

patterns! {
    /// METRIC FOR REFERENCE ONLY, or DIMENSIONS IN [ ] ARE MM: the drawing is in the other one.
    ONLY_HELPS = new(r"\b(?:(?<mm>MM|MILLIMET(?:ER|RE)S?|METRIC)|INCH(?:ES)?)\b[^,;.]* FOR (?:REF\b|REFERENCE)");
    INSIDE = new(r"(?:\bIN (?:BRACKETS|PARENTHES[EI]S)|\bBRACKETED\b[^,;.]*|\[ ?\]|\( ?\)) ?(?:ARE|IS|=|:)?(?: IN)? (?:(?<mm>MM|MILLIMET(?:ER|RE)S?|METRIC)|INCH(?:ES)?)\b");
    /// The whole text is a unit, as in the cell of a title block.
    LONE = new(r"^(?:(?:UNITS?|DIM(?:ENSION)?S?\.?) ?[:=]? ?)?\(?(?:MM|MILLIMET(?:ER|RE)S?|INCH(?:ES)?|IN\.?)\)?$");
    HEAD = new(r"^\(?(?:(?<mm>MM|MILLIMET(?:ER|RE)S?|METRIC)|INCH(?:ES)?|IN\.?)\)?$");
}

#[derive(Default)]
pub struct Words {
    pub notes: Vec<Unit>,
    pub title: Vec<Unit>,
    pub general: Vec<Unit>,
}

fn add(list: &mut Vec<Unit>, units: impl IntoIterator<Item = Unit>) {
    for unit in units {
        if !list.contains(&unit) {
            list.push(unit);
        }
    }
}

/// `ids`: the runs that are no numbers of a size.
pub fn words_of(runs: &[Run], others: &[Option<Why>], ids: impl Iterator<Item = usize>) -> Words {
    let mut out = Words::default();
    for i in ids {
        let text = upper(&tidy(&runs[i].text));
        if text.starts_with('[') {
            continue;
        }
        let helps = ONLY_HELPS.find(&text).or_else(|| INSIDE.find(&text));
        if let Some(found) = helps {
            let its = found.named("mm").map_or(Unit::Inch, |_| Unit::Mm);
            add(&mut out.notes, [other(its)]);
            continue;
        }
        let in_title = others[i] == Some(Why::Title) || LONE.is(&text);
        let list = match in_title {
            true => &mut out.title,
            false => &mut out.notes,
        };
        add(list, units_of(std::slice::from_ref(&text)));
        // Of a size nobody knows here whether its tolerance is the general one.
        if others[i].is_some() {
            match (MM_LIMIT.is(&text), INCH_LIMIT.is(&text)) {
                (true, false) => add(&mut out.general, [Unit::Mm]),
                (false, true) => add(&mut out.general, [Unit::Inch]),
                _ => {}
            }
        }
    }
    out
}

/// The runs of the tables of conversions: INCH and MM side by side, and below them rows of numbers that are the same in both.
pub fn conversions(runs: &[Run]) -> HashSet<usize> {
    let head = |r: &Run| {
        let found = HEAD.find(&upper(&tidy(&r.text)))?;
        Some(found.named("mm").map_or(Unit::Inch, |_| Unit::Mm))
    };
    let heads: Vec<(usize, Unit)> = (0..runs.len())
        .filter_map(|i| Some((i, head(&runs[i])?)))
        .collect();
    let mut out = HashSet::new();
    for (i, own) in &heads {
        for (k, its) in &heads {
            let (a, b) = (&runs[*i], &runs[*k]);
            let side = a.same_way(b) && (a.y - b.y).abs() < 0.3 * a.size && a.x0 < b.x0;
            if own == its || !side || b.x0 - a.x1 > 15.0 * a.size {
                continue;
            }
            let rows = rows_below(runs, a, *own, b);
            if rows.len() >= ROWS {
                out.extend(rows.into_iter().flatten());
                out.extend([*i, *k]);
            }
        }
    }
    out
}

/// From the heads down, as long as the rows go on at the same distance.
fn rows_below(runs: &[Run], a: &Run, own: Unit, b: &Run) -> Vec<[usize; 2]> {
    let column = |head: &Run| -> Vec<usize> {
        let is = |i: &usize| {
            let r = &runs[*i];
            let near = over(r, head) > -2.0 * head.size;
            r.same_way(head) && r.y < head.y && near && Written::of(&r.text).is_some()
        };
        (0..runs.len()).filter(is).collect()
    };
    let (left, right) = (column(a), column(b));
    let mut rows: Vec<[usize; 2]> = Vec::new();
    for i in &left {
        let r = &runs[*i];
        let level = |k: &&usize| (runs[**k].y - r.y).abs() < 0.3 * r.size && runs[**k].x0 > r.x1;
        let Some(k) = right.iter().find(level) else {
            continue;
        };
        let both = Written::of(&r.text).zip(Written::of(&runs[*k].text));
        let two = both.map(|(x, y)| Two::new(x, own, y));
        if two.is_some_and(|t| t.agrees(Unit::Mm) || t.agrees(Unit::Inch)) {
            rows.push([*i, *k]);
        }
    }
    rows.sort_by(|x, y| runs[y[0]].y.total_cmp(&runs[x[0]].y));
    let mut last = a.y;
    let mut step = 4.0 * a.size;
    let goes_on = |row: &[usize; 2]| {
        let y = runs[row[0]].y;
        let is = last - y < step;
        step = 1.6 * (last - y);
        last = y;
        is
    };
    rows.into_iter().take_while(goes_on).collect()
}

#[cfg(test)]
mod tests {
    use super::{Run, Unit, Why, conversions, words_of};
    use Unit::{Inch, Mm};

    fn at(text: &str, x: f64, y: f64) -> Run {
        Run {
            x0: x,
            x1: x + 5.0 * text.len() as f64,
            y,
            low: y - 1.0,
            high: y + 8.0,
            size: 10.0,
            ..Run::plain(text)
        }
    }

    #[test]
    fn a_note_says_which_unit_only_helps() {
        for (text, unit) in [
            ("METRIC FOR REFERENCE ONLY", Inch),
            ("INCH FOR REFERENCE ONLY", Mm),
            ("DIMENSIONS IN [ ] ARE MM", Inch),
            ("DIMENSIONS IN BRACKETS ARE INCHES", Mm),
            ("ALL DIMENSIONS IN INCHES [MM]", Inch),
        ] {
            let words = words_of(&[at(text, 0.0, 0.0)], &[Some(Why::Note)], 0..1);
            assert_eq!((words.notes, words.title), (vec![unit], vec![]), "{text}");
        }
        let title = words_of(&[at("MM", 0.0, 0.0)], &[Some(Why::Letter)], 0..1);
        assert_eq!((title.notes, title.title), (vec![], vec![Mm]));
    }

    #[test]
    fn a_table_of_conversions_is_found_with_its_heads() {
        let mut runs = vec![at("INCH", 0.0, 100.0), at("MM", 60.0, 100.0)];
        for (i, (a, b)) in [(".125", "3.18"), (".250", "6.35"), ("1.000", "25.40")]
            .into_iter()
            .enumerate()
        {
            let y = 88.0 - 12.0 * i as f64;
            runs.extend([at(a, 0.0, y), at(b, 60.0, y)]);
        }
        assert_eq!(conversions(&runs).len(), 8);
        // A size of the drawing below it is no row.
        runs.extend([at("2.000", 0.0, -60.0), at("50.80", 60.0, -60.0)]);
        assert_eq!(conversions(&runs).len(), 8);
        // Two columns that say something else.
        runs[3].text = "7".into();
        runs[5].text = "9".into();
        assert!(conversions(&runs).is_empty());
    }
}
