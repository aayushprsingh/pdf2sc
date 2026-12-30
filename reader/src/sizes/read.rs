//! Finds the sizes of a page, step by step: its texts, the sheet around the part, the unit, the lines, and which number stands at
//! which line.
//! Provenance: port of `readPage` in `web/page/read.js`, of this repository.

use super::angles::fans_of;
use super::areas::{Sheet, Why, sheet_of, way_of};
use super::arrows::{Arrows, arrows_of};
use super::assembly::signs_of;
use super::assign::{Done, assign, key};
use super::bare::bare_lines;
use super::beside::{Texts, beside};
use super::budget::Budget;
use super::callouts::{callouts, is_harmless};
use super::depth::depths_at_lines;
use super::doubt::Doubt;
use super::drawn_words::drawn_beside;
use super::finish::{Round, Whole, count_circles, doubt_file, finish, is_stray};
use super::frames::{frames, joined};
use super::general::general_of;
use super::geometry::{middle, round};
use super::ground::Ground;
use super::guard::{Unknown, unknown_beside};
use super::join::{Candidate, Candidates, Drawn, Item, Leader, candidates};
use super::leaders::{circle_at, circles_of, leaders_of};
use super::letters::{strange, tidy, upper};
use super::lost::{missed, only_words};
use super::notes::in_lists;
use super::order::order;
use super::own::of_sheet;
use super::pairs::pairs_of;
use super::pictured::{by_words, from_picture, is_aside};
use super::places::{Placed, at_lines, in_views, place};
use super::reading::{Reading, Sort};
use super::rings;
use super::run::{Run, runs_of};
use super::scale::{Lines, lengths_say, weigh};
use super::second::second_units;
use super::times::Counts;
use super::title::title_of;
use super::twin::twins;
use super::unsaid::text_of;
use super::words::read_drawn;
use super::{Both, Left, Note, Sizes, Unit, none, unit};
use crate::shapes::distance;
use crate::{Page, Refusal};
use std::collections::HashSet;

pub fn item(runs: &[Run], id: usize, unit: Option<Unit>) -> Option<Item> {
    Item::of(id, runs[id].clone(), read_drawn(&runs[id], unit))
}

/// What the free texts say when the drawing has this unit.
fn take(runs: &[Run], others: &[Option<Why>], unit: Option<Unit>) -> Vec<Item> {
    let free = (0..runs.len()).filter(|i| others[*i].is_none() && !runs[*i].nil);
    free.filter_map(|i| item(runs, i, unit)).collect()
}

fn drawn_of(ground: &Ground, arrows: Arrows, runs: &[Run], sheet: &Sheet) -> Drawn {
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
struct Joined {
    items: Vec<Item>,
    done: Done,
    head: Vec<usize>,
    lines: Option<Lines>,
}

/// `crowded`: the sizes among the lines of a crowded view, by their text. The others find their lines and the scale first.
fn join(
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
struct Named {
    unit: Option<(Unit, unit::By)>,
    units: Vec<Unit>,
    marks: unit::Marks,
    foreign: Option<&'static str>,
    both: Option<Both>,
}

fn named(runs: &[Run], others: &[Option<Why>], ground: &Ground) -> Named {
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

/// Nothing in the drawing is compared with a note, so nothing confirms a sign in it that only its shape tells.
fn note(read: &Reading, r: &Run, ground: &Ground, unknown: &Unknown) -> Option<Note> {
    let Sort::Note(about) = read.sort else {
        return None;
    };
    let signs = r.by_shape(&read.text, ground).into_iter();
    let is_unknown = unknown.has(r);
    Some(Note {
        about,
        text: read.text.clone(),
        count: read.count,
        doubts: (read.doubts.iter().cloned())
            .chain(signs.map(Doubt::ByShape))
            .chain(is_unknown.then_some(Doubt::Beside))
            .collect(),
        corners: r.corners(0.0).map(round),
        at: round(r.middle()),
    })
}

/// `chosen`: the unit that a person chose. The numbers are read in it, whatever the drawing names. `known`: the texts of the page
/// that something else has read.
pub fn read_page(
    page: &Page,
    chosen: Option<Unit>,
    known: &HashSet<usize>,
) -> Result<Sizes, Refusal> {
    let budget = Budget::begin();
    let mut ground = Ground::without(page, known);
    let mut runs = runs_of(&mut ground);
    let ground = ground;
    let arrows = arrows_of(&ground);
    let mut unknown = unknown_beside(&ground, &arrows, &runs);
    let tips: Vec<_> = arrows.all.iter().map(|a| a.tip).collect();
    let mut sheet = sheet_of(&ground, &runs, &tips);
    let boxed = |why: &Option<Why>| matches!(why, Some(Why::Table | Why::Zone));
    if sheet.others.iter().any(boxed) {
        none::keep_balloons(&mut sheet, &tips, &runs);
        none::no_cells(&pairs_of(&ground, &arrows, &runs).pairs, &mut sheet);
    }
    let Named {
        unit: by,
        units,
        marks,
        foreign,
        both,
    } = named(&runs, &sheet.others, &ground);
    let unit = chosen.or(by.map(|n| n.0));
    let crowded = in_views(&runs, &mut sheet, unit, &arrows);
    callouts(&mut runs, &mut sheet.others, &ground, unit);
    let drawn = drawn_of(&ground, arrows, &runs, &sheet);
    // The texts of the sheet come first, then those without a size, then loose numbers: in a crowd, the first ones find room in
    // the name of a size.
    let is_of_sheet: Vec<bool> = sheet.others.iter().map(Option::is_some).collect();
    let mut items = take(&runs, &sheet.others, unit);
    for item in items.iter_mut().filter(|i| crowded.contains(&i.id)) {
        item.main
            .doubt(Doubt::Where("among many lines, as in a table"));
    }
    let taken: HashSet<usize> = items.iter().map(|i| i.id).collect();
    for (i, r) in runs.iter().enumerate() {
        if sheet.others[i].is_none() && !taken.contains(&i) {
            let odd = strange(&r.text);
            sheet.others[i] = Some(if odd { Why::Strange } else { Why::Note });
        }
    }
    let is_text: Vec<bool> = sheet.others.iter().map(Option::is_some).collect();
    for s in second_units(&mut items, unit, &ground) {
        let why = if s.may_count {
            Why::Joined
        } else {
            Why::Second
        };
        sheet.others[s.id] = Some(why);
        unknown.is_second(&runs[s.id]);
    }
    // The numbers of a list of notes, and those in it, are no sizes; what has a line of its own stays one.
    let listed = in_lists(&items, &runs, &ground, &drawn);
    items.retain(|i| !listed.contains(&i.id));
    for i in listed {
        sheet.others[i] = Some(Why::Note);
    }
    let Joined {
        items,
        done,
        head,
        lines,
    } = join(items, &crowded, &runs, &mut sheet, &drawn, &ground, unit);
    let bare = bare_lines(&runs, &items, &drawn, &ground, &done);
    let per_point = lines.as_ref().map(|l| l.per_point);
    let Placed { mut items, mut got } = place(items, &done, &head, &mut sheet);
    // The lines say a scale: then each size is compared with it below (finish.rs).
    let times = per_point.is_none().then(|| {
        let by_words = by_words(page, sheet.scale.as_ref(), unit);
        rings::share(&mut items, &mut got, &drawn, by_words)
    });
    // Only now, with each size at its line, it is known which texts are left: none of them near a size is passed over.
    let stray = items.iter().zip(&got).map(|(i, got)| {
        i.main.is_size() && is_stray(&i.main, got.as_ref().map(|g| &g.place), &drawn, per_point)
    });
    let stray: Vec<bool> = stray.collect();
    let mut order_of: Vec<usize> = (0..runs.len()).collect();
    order_of.sort_by_key(|i| (!is_of_sheet[*i], !is_text[*i]));
    let (own, plan) = of_sheet(&runs, &sheet.others, &ground);
    let assembly = signs_of(&runs, &sheet, &ground, &drawn.pairs);
    let texts = Texts {
        runs: &runs,
        order: &order_of,
        comments: &page.comments,
        ground: &ground,
        unit,
        own: &own,
    };
    beside(&mut items, &stray, &mut sheet.others, &texts);
    // A line through a fraction makes all that its text says doubtful, a thread too.
    for item in items.iter_mut().filter(|i| i.run.crossed) {
        let reads = std::iter::once(&mut item.main).chain(&mut item.more);
        reads.for_each(|read| read.doubt(Doubt::CrossedBar));
    }
    let strokes = drawn_beside(page, &mut items);
    let counts = Counts::new(
        &ground,
        &drawn.pairs,
        per_point,
        items.iter().map(|i| &i.main),
    );
    let whole = Whole {
        drawn: &drawn,
        ground: &ground,
        sheet: &sheet,
        per_point,
        counts,
        unknown: &unknown,
    };
    let (mut sizes, mut at, mut notes) = (Vec::new(), Vec::new(), Vec::new());
    let mut loose = Vec::new();
    for (i, (item, got)) in items.iter().zip(&got).enumerate() {
        let reads = [&item.main].into_iter().chain(&item.more);
        notes.extend(reads.filter_map(|read| note(read, &item.run, &ground, &unknown)));
        if !item.main.is_size() {
            continue;
        }
        let (mut size, round_at) = finish(item, got.as_ref(), &whole);
        doubt_file(page, &mut size);
        if is_aside(page, &mut size) {
            loose.push((item.id, size));
            continue;
        }
        let odd = |w: &&String| !is_harmless(w);
        if size.doubts.is_empty()
            && let Some(word) = size.words.iter().find(odd)
        {
            size.doubts.push(Doubt::Among(word.clone()));
        }
        sizes.push(size);
        let times = times.as_ref().map_or(item.main.count, |t| t[i]);
        at.push(round_at.map(|(centre, radius)| Round {
            centre,
            radius,
            times,
        }));
    }
    (loose.iter()).for_each(|l: &(usize, super::Size)| sheet.others[l.0] = Some(Why::Note));
    from_picture(&mut sizes, &mut notes, page);
    count_circles(&mut sizes, &at, &drawn.circles);
    order(&mut sizes);
    let general = general_of(&runs, &sheet.others, &units, &sizes, &notes);
    let title = title_of(&runs, &sheet, &ground);
    let used: HashSet<usize> = general.from.iter().chain(&title.from).copied().collect();
    let left = runs.iter().zip(&sheet.others).enumerate();
    let left = left.filter_map(|(i, (r, why))| {
        let why = why.filter(|w| *w != Why::Joined)?;
        let text = text_of(r);
        Some(Left {
            why,
            corners: r.corners(0.0).map(round),
            // What stands above or behind it was not looked at there.
            used: used.contains(&i) && text == r.text,
            text,
        })
    });
    let mut left: Vec<Left> = left.collect();
    left.extend(missed(&runs, &sheet.others, &items, &ground));
    left.extend(only_words(&items));
    if ground.work.is_too_much() || budget.is_spent() {
        return Err(Refusal::Crowded);
    }
    let scale = weigh(sheet.scale.as_ref(), sheet.unsure, unit, lines.as_ref());
    Ok(Sizes {
        unit: by.map(|n| n.0),
        by: by.map(|n| n.1),
        units,
        marks,
        foreign,
        both,
        scale: scale.seen_on(page, unit),
        sizes,
        loose: loose.into_iter().map(|l| l.1).collect(),
        notes,
        left,
        plan,
        assembly,
        general,
        title,
        bare: bare.into_iter().map(|l| l.map(round)).collect(),
        drawn: strokes,
        unseen: page.unseen + ground.far,
        way: way_of(&ground),
        frames: frames(&ground, &runs, &sheet.others, &items),
        joined: joined(&runs, &sheet.others),
        holes: None,
    })
}
