//! Three larger steps of reading a page, which `read.rs` calls: the unit that a drawing names, the places at which a size can
//! stand, and which text stands at which place. They were in read.rs and are unchanged.
//! Provenance: port of `readPage` in `web/page/read.js`, of this repository.

use super::angles::fans_of;
use super::areas::{Sheet, Why};
use super::arrows::Arrows;
use super::assign::{Done, assign, key};
use super::callouts::callouts;
use super::depth::depths_at_lines;
use super::geometry::middle;
use super::ground::Ground;
use super::join::{Candidate, Candidates, Drawn, Item, Leader, candidates};
use super::leaders::{circle_at, circles_of, leaders_of};
use super::letters::{tidy, upper};
use super::pairs::pairs_of;
use super::places::at_lines;
use super::read::take;
use super::run::Run;
use super::scale::{Lines, lengths_say};
use super::second::second_units;
use super::twin::twins;
use super::{Both, Unit, none, unit};
use crate::shapes::distance;
use std::collections::HashSet;

pub fn drawn_of(ground: &Ground, arrows: Arrows, runs: &[Run], sheet: &Sheet) -> Drawn {
    let mut found = pairs_of(ground, &arrows, runs);
    none::no_places(&mut found, sheet);
    let circles = circles_of(ground, &HashSet::new());
    for d in &mut found.pairs {
        let centre = middle(d.p, d.q);
        d.circle = circles.iter().position(|c| {
            c.sweep > 1.0
                && (c.radius - d.long / 2.0).abs() < 0.4
                && distance(c.centre, centre) < 0.4
        });
    }
    let mut all = Vec::new();
    for arrow in found.left {
        let a = &arrows.all[arrow];
        if let Some(circle) = circle_at(ground, a, &circles) {
            let paths = leaders_of(ground, &arrows.ends, a).into_iter();
            all.extend(paths.map(|path| Leader {
                arrow,
                path,
                circle,
            }));
        }
    }
    Drawn {
        fans: fans_of(ground, &arrows),
        arrows,
        pairs: found.pairs,
        open: found.open,
        leaders: all,
        circles,
    }
}

/// Which text stands at which place, and what the lengths of the lines say.
pub struct Joined {
    pub items: Vec<Item>,
    pub done: Done,
    pub head: Vec<usize>,
    pub lines: Option<Lines>,
}

/// `crowded`: the sizes among the lines of a crowded view, by their text. The others find their lines and the scale first.
pub fn join(
    mut items: Vec<Item>,
    crowded: &HashSet<usize>,
    runs: &[Run],
    sheet: &mut Sheet,
    drawn: &Drawn,
    ground: &Ground,
    unit: Option<Unit>,
) -> Joined {
    let notes: Vec<&Run> = (0..runs.len())
        .filter(|i| sheet.others[*i] == Some(Why::Note))
        .map(|i| &runs[i])
        .collect();
    let Candidates { list, head } = candidates(&items, Some(&notes), drawn, ground);
    let is_late = |c: &Candidate| crowded.contains(&items[c.item].id);
    let (late, list): (Vec<_>, Vec<_>) = list.into_iter().partition(is_late);
    let mut done = assign(&items, &list, drawn, None, &[]);
    let mut lines = lengths_say(&items, &done, drawn);
    if let Some(first) = &lines {
        done = assign(&items, &list, drawn, Some(first.per_point), &[]);
        lines = lengths_say(&items, &done, drawn).or(lines);
    }
    let per_point = lines.as_ref().map(|l| l.per_point);
    let before: Vec<_> = done.values().map(|got| key(drawn, &got.place)).collect();
    done.extend(assign(&items, &late, drawn, per_point, &before));
    for (item, got) in at_lines(runs, sheet, unit, drawn, ground, &done, per_point) {
        sheet.others[item.id] = None;
        done.insert(items.len(), got);
        items.push(item);
    }
    depths_at_lines(&mut items, unit, drawn, ground, &mut done, per_point);
    if let Some(scale) = per_point {
        twins(&mut done, &items, drawn, scale);
    }
    Joined {
        items,
        done,
        head,
        lines,
    }
}

/// The unit that a drawing names, by its words and by its sizes.
pub struct Named {
    pub unit: Option<(Unit, unit::By)>,
    pub units: Vec<Unit>,
    pub marks: unit::Marks,
    pub foreign: Option<&'static str>,
    pub both: Option<Both>,
}

pub fn named(runs: &[Run], others: &[Option<Why>], ground: &Ground) -> Named {
    let sayings: Vec<String> = runs
        .iter()
        .filter(|r| !r.text.starts_with('['))
        .map(|r| upper(&tidy(&r.text)))
        .collect();
    // The sizes say their unit too. They are asked on a copy: the pieces of a callout are put together for good only when the
    // unit is known, because a size of the other one has no value.
    let in_words = unit::units_of(&sayings);
    let before = match in_words[..] {
        [one] => Some(one),
        _ => None,
    };
    let (mut copy, mut whys) = (runs.to_vec(), others.to_vec());
    callouts(&mut copy, &mut whys, ground, before);
    let mut asked = take(&copy, &whys, before);
    let both = second_units(&mut asked, before, ground).into_iter();
    let both = both.filter_map(|s| s.both);
    let both = both.max_by(|a, b| a.apart.total_cmp(&b.apart));
    let marks = unit::marks_of(&asked);
    let (unit, units) = unit::named(&in_words, marks);
    let foreign = if units.is_empty() {
        unit::foreign_of(&sayings, &asked)
    } else {
        None
    };
    Named {
        // Words that name one unit leave no choice.
        both: both.filter(|_| unit.is_some_and(|u| u.1 == unit::By::Sizes)),
        unit,
        units,
        marks,
        foreign,
    }
}
