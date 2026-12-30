//! Finds the sizes of a page in five steps, each a function of its own (#301): its texts and the sheet around the part, what
//! each text says and the unit, the places at the lines, which number stands at which place, and the sizes with their doubts.
//! `read_page` is the five one after the other. What one step hands to the next is in seams.rs.
//! Provenance: port of `readPage` in `web/page/read.js`, of this repository.

use super::areas::{Why, sheet_of, way_of};
use super::arrows::arrows_of;
use super::assembly::signs_of;
use super::bare::bare_lines;
use super::beside::{Texts as Beside, beside};
use super::budget::Budget;
use super::callouts::{callouts, is_harmless};
use super::doubt::Doubt;
use super::drawn_words::drawn_beside;
use super::finish::{Round, Whole, count_circles, doubt_file, finish, is_stray};
use super::frames::{frames, joined};
use super::general::general_of;
use super::geometry::round;
use super::ground::Ground;
use super::guard::{Unknown, unknown_beside};
use super::join::Item;
use super::letters::strange;
use super::lost::{missed, only_words};
use super::notes::in_lists;
use super::order::order;
use super::own::of_sheet;
use super::pairs::pairs_of;
use super::pictured::{by_words, from_picture, is_aside};
use super::places::{Placed, in_views, place};
use super::read_steps::{Joined, Named, drawn_of, join, named};
use super::reading::{Reading, Sort};
use super::rings;
use super::run::{Run, runs_of};
use super::scale::weigh;
use super::seams::{Places, Seen, Statements, Texts, Ties};
use super::second::second_units;
use super::times::Counts;
use super::title::title_of;
use super::unsaid::text_of;
use super::words::read_drawn;
use super::{Left, Note, Sizes, Unit, none};
use crate::{Page, Refusal};
use std::collections::HashSet;

pub fn item(runs: &[Run], id: usize, unit: Option<Unit>) -> Option<Item> {
    Item::of(id, runs[id].clone(), read_drawn(&runs[id], unit))
}

/// What the free texts say when the drawing has this unit.
pub fn take(runs: &[Run], others: &[Option<Why>], unit: Option<Unit>) -> Vec<Item> {
    let free = (0..runs.len()).filter(|i| others[*i].is_none() && !runs[*i].nil);
    free.filter_map(|i| item(runs, i, unit)).collect()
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

/// Step 1 (slice 3): the texts of a page as a person sees them, and which of them belong to the sheet and not to the part.
/// `known`: the texts of the page that something else has read. One page at a time in a thread: the limit on work is one counter
/// for each thread, and only `sizes_of` says that it was reached, so what the steps show before that can be incomplete.
pub fn texts_of<'a>(page: &'a Page, known: &HashSet<usize>) -> Texts<'a> {
    let budget = Budget::begin();
    let mut ground = Ground::without(page, known);
    let runs = runs_of(&mut ground);
    let arrows = arrows_of(&ground);
    let unknown = unknown_beside(&ground, &arrows, &runs);
    let tips: Vec<_> = arrows.all.iter().map(|a| a.tip).collect();
    let mut sheet = sheet_of(&ground, &runs, &tips);
    let boxed = |why: &Option<Why>| matches!(why, Some(Why::Table | Why::Zone));
    if sheet.others.iter().any(boxed) {
        none::keep_balloons(&mut sheet, &tips, &runs);
        none::no_cells(&pairs_of(&ground, &arrows, &runs).pairs, &mut sheet);
    }
    let seen = Seen {
        page,
        budget,
        ground,
        runs,
        sheet,
        unknown,
    };
    Texts { seen, arrows }
}

/// Step 2 (slice 4): what each free text says. `chosen`: the unit that a person chose. The numbers are read in it, whatever the
/// drawing names.
pub fn statements_of(texts: Texts<'_>, chosen: Option<Unit>) -> Statements<'_> {
    let Texts { mut seen, arrows } = texts;
    let named = named(&seen.runs, &seen.sheet.others, &seen.ground);
    let unit = chosen.or(named.unit.map(|n| n.0));
    let crowded = in_views(&seen.runs, &mut seen.sheet, unit, &arrows);
    callouts(&mut seen.runs, &mut seen.sheet.others, &seen.ground, unit);
    // The texts of the sheet come first, then those without a size, then loose numbers: in a crowd, the first ones find room in
    // the name of a size.
    let is_of_sheet: Vec<bool> = seen.sheet.others.iter().map(Option::is_some).collect();
    let mut items = take(&seen.runs, &seen.sheet.others, unit);
    for item in items.iter_mut().filter(|i| crowded.contains(&i.id)) {
        item.main
            .doubt(Doubt::Where("among many lines, as in a table"));
    }
    let taken: HashSet<usize> = items.iter().map(|i| i.id).collect();
    for (i, r) in seen.runs.iter().enumerate() {
        if seen.sheet.others[i].is_none() && !taken.contains(&i) {
            let odd = strange(&r.text);
            seen.sheet.others[i] = Some(if odd { Why::Strange } else { Why::Note });
        }
    }
    let is_text: Vec<bool> = seen.sheet.others.iter().map(Option::is_some).collect();
    for s in second_units(&mut items, unit, &seen.ground) {
        let why = if s.may_count {
            Why::Joined
        } else {
            Why::Second
        };
        seen.sheet.others[s.id] = Some(why);
        seen.unknown.is_second(&seen.runs[s.id]);
    }
    Statements {
        seen,
        arrows,
        named,
        unit,
        crowded,
        is_of_sheet,
        is_text,
        items,
    }
}

/// Step 3 (slice 6): the places at which a size can stand, from the arrows and the lines.
pub fn places_of(said: Statements<'_>) -> Places<'_> {
    let Statements {
        seen,
        arrows,
        named,
        unit,
        crowded,
        is_of_sheet,
        is_text,
        items,
    } = said;
    let drawn = drawn_of(&seen.ground, arrows, &seen.runs, &seen.sheet);
    Places {
        seen,
        named,
        unit,
        crowded,
        is_of_sheet,
        is_text,
        items,
        drawn,
    }
}

/// Step 4 (slice 7): which text stands at which place, and which texts beside a size belong to it.
pub fn ties_of(places: Places<'_>) -> Ties<'_> {
    let Places {
        mut seen,
        named,
        unit,
        crowded,
        is_of_sheet,
        is_text,
        mut items,
        drawn,
    } = places;
    // The numbers of a list of notes, and those in it, are no sizes; what has a line of its own stays one.
    let listed = in_lists(&items, &seen.runs, &seen.ground, &drawn);
    items.retain(|i| !listed.contains(&i.id));
    for i in listed {
        seen.sheet.others[i] = Some(Why::Note);
    }
    let Joined {
        items,
        done,
        head,
        lines,
    } = join(
        items,
        &crowded,
        &seen.runs,
        &mut seen.sheet,
        &drawn,
        &seen.ground,
        unit,
    );
    let bare = bare_lines(&seen.runs, &items, &drawn, &seen.ground, &done);
    let per_point = lines.as_ref().map(|l| l.per_point);
    let Placed { mut items, mut got } = place(items, &done, &head, &mut seen.sheet);
    // The lines say a scale: then each size is compared with it in the last step (finish.rs).
    let times = per_point.is_none().then(|| {
        let by_words = by_words(seen.page, seen.sheet.scale.as_ref(), unit);
        rings::share(&mut items, &mut got, &drawn, by_words)
    });
    // Only now, with each size at its line, it is known which texts are left: none of them near a size is passed over.
    let stray = items.iter().zip(&got).map(|(i, got)| {
        i.main.is_size() && is_stray(&i.main, got.as_ref().map(|g| &g.place), &drawn, per_point)
    });
    let stray: Vec<bool> = stray.collect();
    let mut order_of: Vec<usize> = (0..seen.runs.len()).collect();
    order_of.sort_by_key(|i| (!is_of_sheet[*i], !is_text[*i]));
    let (own, plan) = of_sheet(&seen.runs, &seen.sheet.others, &seen.ground);
    let assembly = signs_of(&seen.runs, &seen.sheet, &seen.ground, &drawn.pairs);
    let texts = Beside {
        runs: &seen.runs,
        order: &order_of,
        comments: &seen.page.comments,
        ground: &seen.ground,
        unit,
        own: &own,
    };
    beside(&mut items, &stray, &mut seen.sheet.others, &texts);
    // A line through a fraction makes all that its text says doubtful, a thread too.
    for item in items.iter_mut().filter(|i| i.run.crossed) {
        let reads = std::iter::once(&mut item.main).chain(&mut item.more);
        reads.for_each(|read| read.doubt(Doubt::CrossedBar));
    }
    let strokes = drawn_beside(seen.page, &mut items);
    Ties {
        seen,
        named,
        unit,
        items,
        got,
        times,
        drawn,
        lines,
        bare,
        plan,
        assembly,
        strokes,
    }
}

/// Step 5: the sizes with their points and their doubts, the notes, the scale, and what was left out. It refuses a page whose
/// reading took too much work.
pub fn sizes_of(ties: Ties<'_>) -> Result<Sizes, Refusal> {
    let Ties {
        seen,
        named,
        unit,
        items,
        got,
        times,
        drawn,
        lines,
        bare,
        plan,
        assembly,
        strokes,
    } = ties;
    let Seen {
        page,
        budget,
        ground,
        runs,
        mut sheet,
        unknown,
    } = seen;
    let Named {
        unit: by,
        units,
        marks,
        foreign,
        both,
    } = named;
    let per_point = lines.as_ref().map(|l| l.per_point);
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

/// `chosen`: the unit that a person chose. The numbers are read in it, whatever the drawing names. `known`: the texts of the page
/// that something else has read.
pub fn read_page(
    page: &Page,
    chosen: Option<Unit>,
    known: &HashSet<usize>,
) -> Result<Sizes, Refusal> {
    let said = statements_of(texts_of(page, known), chosen);
    sizes_of(ties_of(places_of(said)))
}
