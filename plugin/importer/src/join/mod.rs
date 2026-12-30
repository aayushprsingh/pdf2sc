//! The new way from a page to a part (#301), beside the old one: the page, its texts and its statements as the reader has them,
//! the views as the builder finds them, then the new ties (slices 6 to 8), the new outline (9), the new features and depths (10,
//! 10b), the steps for the builder as it is, and the check that `main` has. One setting chooses: `old` (as before, and what a
//! person gets), `new`, or `both`, where the two are compared (both.rs). Each doubt of each slice reaches the report, and the
//! way says at which slice it stopped.
//! Provenance: original code. Decision: docs/decisions/301-join.md.

pub mod both;
mod doubt;
mod made;
mod outer;
mod script;
mod seen;
#[cfg(test)]
mod tests;
mod tied;
pub mod told;

use crate::sizes::{Read, Source, read};
use crate::texts::asks_for_more;
use crate::tried::{Doubt as OnDoubt, Tried};
use crate::unit::Choice;
use doubt::{Doubt, Own, named, said};
use pdf2sc_depth::depths;
use pdf2sc_features::{Sheet, features};
use pdf2sc_reader::Page;
use pdf2sc_reader::sizes::{Aside, Sizes, texts_of};
use pdf2sc_sheet::{Claim, Projection, Raised, Reason, Slice, What, open};
use std::collections::HashSet;

/// Which way a drawing goes. `old` is what a person gets: the other two are for the measurement, until the owner decides.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Way {
    #[default]
    Old,
    New,
    Both,
}

impl Way {
    pub fn new(word: Option<&str>) -> Self {
        match word {
            Some("new") => Way::New,
            Some("both") => Way::Both,
            _ => Way::Old,
        }
    }
}

/// So many lines and rounds a page may have for the new way: a page with more is no drawing of one part, and each slice would
/// take longer than one click has.
pub const MOST_LINES: usize = 60_000;

/// Where the new way ends without a part, and why: the slice that could not go on.
#[derive(Clone, Debug, PartialEq)]
pub struct Stop {
    pub slice: Slice,
    pub why: String,
}

pub fn stop(slice: Slice, why: &str) -> Stop {
    Stop {
        slice,
        why: why.to_string(),
    }
}

/// What the new way gives.
pub struct New {
    pub part: Result<Tried, Stop>,
    /// The outer size in mm by slice 9, when it has all three lengths: also when no part follows.
    pub outer: Option<[f64; 3]>,
    /// The open doubts of the part by their short names, for a count.
    pub doubts: Vec<String>,
    /// What the check closed: a sentence each.
    pub closed: Vec<String>,
    /// How many sizes, places and views the way had, for the count of where it loses them.
    pub counts: Vec<(&'static str, usize)>,
}

impl New {
    fn stopped(stop: Stop, outer: Option<[f64; 3]>) -> Self {
        New {
            part: Err(stop),
            outer,
            doubts: Vec::new(),
            closed: Vec::new(),
            counts: Vec::new(),
        }
    }
}

/// All that slices 1 to 9 hand on, for the slices of the part.
struct Before<'a> {
    read: &'a Read,
    seen: &'a seen::Seen,
    tied: &'a tied::Tied,
    outer: &'a outer::Outer,
    drawn: &'a pdf2sc_features::Drawn,
    spans: &'a [Claim<pdf2sc_sheet::Span, Doubt>],
    asides: &'a [Aside],
}

/// One reading of the sheet, in this projection: the part, with each open doubt, or where it stops.
fn one(before: &Before, which: Projection) -> Result<(Tried, Vec<Raised<Doubt>>), Stop> {
    let mut settled = outer::settled(before.read, before.tied, which);
    if outer::named(&before.read.file).is_none() {
        settled.projection = Claim::only(which);
        settled
            .projection
            .doubt(Slice::Settle, Doubt::Join(Own::Projection));
    }
    let sheet = Sheet {
        drawn: before.drawn,
        views: &before.seen.claims,
        readings: &before.tied.readings,
        spans: before.spans,
        ties: &before.tied.solved.ties,
        settled: &settled,
        body: &before.outer.body,
    };
    let found = features(&sheet);
    let Some(frame) = &found.frame else {
        return Err(stop(Slice::Features, "no view can be laid on the body"));
    };
    if !found.rest.value().unread.is_empty() {
        let why = "a view in line with the others that cannot be laid on the body";
        return Err(stop(Slice::Features, why));
    }
    let deep = depths(&sheet, &found);
    // A mouth without a depth is left out of the part and named there (script.rs): the hole under it is built.
    let is_asked = |d: &&Claim<pdf2sc_depth::Reach, Doubt>| {
        let role = found.features.get(d.value().depth.feature);
        d.value().depth.deep.is_none() && !role.is_some_and(|f| script::is_mouth(f.value()))
    };
    if let Some(open) = deep.depths.iter().find(is_asked) {
        // The slice says why: a question for the person, and no part without the answer.
        let own = open.doubts().iter().filter(|d| d.by == Slice::Depth);
        let names: Vec<String> = own.map(named).collect();
        let why = format!("a depth that is open ({})", names.join(", "));
        return Err(stop(Slice::Depth, &why));
    }
    let all: Vec<_> = found.features.iter().map(Claim::value).collect();
    let reaches: Vec<_> = deep.depths.iter().map(Claim::value).collect();
    let script = script::script(frame, &all, &reaches)?;
    let mut doubts: Vec<Raised<Doubt>> = Vec::new();
    for doubt in open(&found).into_iter().chain(open(&deep)) {
        if !doubts.contains(doubt) {
            doubts.push(doubt.clone());
        }
    }
    let sentences = sentences(&doubts);
    let mut part = made::made(before.read, before.seen, frame, script, sentences)?;
    // A text of the sheet that asks for a shape which is not in the part is said, as the old way says it.
    part.guesses.lacks = asks_for_more(before.asides, &part.built.texts, None);
    Ok((part, doubts))
}

/// Each doubt once, as its sentence, in the order in which the slices raised them.
fn sentences(doubts: &[Raised<Doubt>]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for doubt in doubts {
        let one = said(doubt);
        if !out.contains(&one) {
            out.push(one);
        }
    }
    out
}

fn is_projection(d: &Raised<Doubt>) -> bool {
    d.what == What::Doubt(Doubt::Join(Own::Projection))
}

/// The part with the doubt about the projection closed by the check: only one projection, or both alike, show the sheet.
fn closed(mut part: Tried, doubts: Vec<Raised<Doubt>>, by_what: &str) -> New {
    let mut claim = Claim::only(());
    claim.inherit(doubts);
    let mut gone = Vec::new();
    if let (Some(closer), Some(reason)) = (Slice::Check.closer(), Reason::new(by_what)) {
        claim.close(&closer, &reason, is_projection, &mut gone);
    }
    let (_, _, doubts) = claim.into_parts();
    part.guesses.join = made::with_left(&part.built.not, sentences(&doubts));
    New {
        part: Ok(part),
        outer: None,
        doubts: doubts.iter().map(named).collect(),
        closed: gone.iter().map(|c| c.by_what().to_string()).collect(),
        counts: Vec::new(),
    }
}

/// The new way through one page. `sizes`: what the reader read of it; `choice`, `on_doubt`: what the person chose.
pub fn new_way(
    page: &Page,
    sizes: &Sizes,
    source: &Source,
    choice: Option<&Choice>,
    on_doubt: OnDoubt,
    asides: &[Aside],
) -> New {
    let ends = |stop: Stop| New::stopped(stop, None);
    if page.lines.len() + page.arcs.len() > MOST_LINES {
        return ends(stop(Slice::Page, "more lines than this way takes"));
    }
    let old = match read(page, sizes, source, choice, on_doubt) {
        Ok(read) => read,
        Err(why) => return ends(stop(Slice::Statements, &why.rule)),
    };
    let seen = match seen::seen(&old.file) {
        Ok(seen) => seen,
        Err(stop) => return ends(stop),
    };
    let marks = texts_of(page, &HashSet::new()).end_marks();
    let tied = match tied::tied(sizes, &seen, &marks, &page.fills) {
        Ok(tied) => tied,
        Err(stop) => return ends(stop),
    };
    let placed = |all: &Sizes| all.sizes.iter().filter(|s| !s.points.is_empty()).count();
    let counts = vec![
        ("sizes", sizes.sizes.len()),
        ("at a place by the old ties", placed(sizes)),
        ("at a place by the new ties", placed(&tied.sizes)),
        ("places", tied.solved.places.len()),
        ("end marks", marks.len()),
        ("views", seen.views.len()),
    ];
    let read = read(page, &tied.sizes, source, choice, on_doubt);
    let mut out = match read {
        Ok(read) => parted(&read, &seen, &tied, asides),
        Err(why) => ends(stop(Slice::Ties, &why.rule)),
    };
    out.counts = counts;
    out
}

/// Slices 9 to 11: from the new ties to the part.
fn parted(read: &Read, seen: &seen::Seen, tied: &tied::Tied, asides: &[Aside]) -> New {
    let ends = |stop: Stop| New::stopped(stop, None);
    let outer = match outer::outline(read, tied) {
        Ok(outer) => outer,
        Err((stop, mm)) => return New::stopped(stop, mm),
    };
    let spans: Vec<_> = tied.solved.spans().into_iter().map(Claim::only).collect();
    let before = Before {
        read,
        seen,
        tied,
        outer: &outer,
        drawn: &seen::for_features(seen),
        spans: &spans,
        asides,
    };
    let mut out = match outer::named(&read.file) {
        Some(named) => match one(&before, named) {
            Ok((part, doubts)) => closed(part, doubts, "the sheet names its projection"),
            Err(stop) => ends(stop),
        },
        None => {
            let third = one(&before, Projection::Third);
            let first = one(&before, Projection::First);
            match (third, first) {
                (Ok((a, doubts)), Ok((b, _))) => {
                    if both::alike(&a.built.solid, &b.built.solid) {
                        closed(a, doubts, "both projections give the same part")
                    } else {
                        // Open: the part of the third angle, with its mark.
                        let mut part = closed(a, Vec::new(), "nothing");
                        part.doubts = doubts.iter().map(named).collect();
                        if let Ok(tried) = &mut part.part {
                            tried.guesses.join =
                                made::with_left(&tried.built.not, sentences(&doubts));
                        }
                        part
                    }
                }
                (Ok((part, doubts)), Err(_)) | (Err(_), Ok((part, doubts))) => {
                    let by = "drawn again, the part shows the sheet in one projection only";
                    closed(part, doubts, by)
                }
                (Err(stop), Err(_)) => ends(stop),
            }
        }
    };
    out.outer = outer.mm;
    out
}
