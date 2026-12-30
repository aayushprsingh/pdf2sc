//! Two larger steps of reading a page, which `read.rs` calls: the places at which a size can stand, and which text stands at which
//! place. They were in read.rs and are unchanged. The third one, the unit that a drawing names, is in named.rs.
//! Provenance: port of `readPage` in `web/page/read.js`, of this repository.

use super::angles::fans_of;
use super::areas::{Sheet, Why};
use super::arrows::Arrows;
use super::assign::{Done, assign, key};
use super::depth::depths_at_lines;
use super::geometry::middle;
use super::ground::Ground;
use super::join::{Candidate, Candidates, Drawn, Item, Leader, candidates};
use super::leaders::{circle_at, circles_of, leaders_of};
use super::pairs::pairs_of;
use super::places::at_lines;
use super::run::Run;
use super::scale::{Lines, lengths_say};
use super::twin::twins;
use super::{Unit, none};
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
