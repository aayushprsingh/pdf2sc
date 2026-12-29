//! What goes out beside the features: the doubts that each feature takes over from what it was made of, the rest (the lines
//! that nothing explains and the sizes that nothing used), and the patterns.
//! Provenance: original code.

use crate::Sheet;
use crate::doubt::Doubt;
use crate::draft::Draft;
use crate::explain::{Page, left};
use crate::feature::{Left, Pattern, Rest};
use crate::frame::NEAR;
use crate::nodes::Coords;
use crate::sizes::Ties;
use pdf2sc_sheet::Claim;

/// The doubts of what a feature was made of are its doubts too: its views and their scales, the body, and its sizes.
pub(crate) fn inherit<D: Clone, T>(
    sheet: &Sheet<D>,
    mut claim: Claim<T, D>,
    draft: &Draft,
    from: &[usize],
) -> Claim<T, D> {
    let mut views: Vec<usize> = draft
        .seen
        .iter()
        .map(|s| s.view)
        .chain([draft.view])
        .collect();
    views.sort_unstable();
    views.dedup();
    for view in views {
        let scale = sheet
            .settled
            .scales
            .get(view)
            .into_iter()
            .flat_map(|c| c.doubts());
        let own = sheet
            .views
            .views
            .get(view)
            .into_iter()
            .flat_map(|c| c.doubts());
        claim.inherit(own.chain(scale).cloned());
    }
    let whole = sheet
        .settled
        .unit
        .doubts()
        .iter()
        .chain(sheet.body.form.doubts());
    claim.inherit(
        whole
            .chain(sheet.body.long.iter().flat_map(|c| c.doubts()))
            .cloned(),
    );
    if !draft.seen.is_empty() {
        claim.inherit(sheet.settled.projection.doubts().iter().cloned());
    }
    for tie in sheet
        .ties
        .iter()
        .filter(|t| from.contains(&t.value().reading))
    {
        let reading = sheet
            .readings
            .get(tie.value().reading)
            .into_iter()
            .flat_map(|c| c.doubts());
        let span = tie
            .value()
            .span
            .and_then(|s| sheet.spans.get(s))
            .into_iter()
            .flat_map(|c| c.doubts());
        claim.inherit(tie.doubts().iter().chain(reading).chain(span).cloned());
    }
    claim
}

/// What is left over: the lines that nothing explains, the readings that nothing used, and the doubts about them.
pub(crate) fn rest<D>(
    sheet: &Sheet<D>,
    page: &Page,
    ties: &Ties,
    coords: &Coords,
    sources: &[Vec<usize>],
    doubts: &mut Vec<Doubt>,
) -> Rest {
    let over = left(page, &ties.circles, coords);
    for look in page.frame.looks.iter().flatten() {
        let of_view = |l: &&Left| matches!(l, Left::Line { view, .. } | Left::Round { view, .. } if *view == look.view);
        let count = over.iter().filter(of_view).count();
        if count > 0 {
            doubts.push(Doubt::LinesLeft {
                view: look.view,
                count,
            });
        }
    }
    doubts.extend(ties.doubts.iter().cloned());
    let mut readings = ties.unused.clone();
    // A size between two places that no feature and no face of the body has: it placed nothing. So did a size with a value
    // that came without a tie: a number of the sheet that is not in the part is never passed over in silence.
    for n in 0..sheet.readings.len() {
        let tied = sheet.ties.iter().any(|t| t.value().reading == n);
        if !tied && sheet.readings[n].value().value.is_none() {
            continue;
        }
        let quiet = sheet.readings.get(n).is_none_or(|r| {
            let r = r.value();
            r.reference
                || matches!(
                    r.sort,
                    pdf2sc_sheet::Sort::General | pdf2sc_sheet::Sort::Nothing
                )
        });
        let used = coords.used().contains(&n) || sources.iter().any(|s| s.contains(&n));
        if !quiet
            && !used
            && !readings.contains(&n)
            && !ties.each.contains(&n)
            && !ties.body.contains(&n)
        {
            readings.push(n);
            doubts.push(Doubt::NotUsed { reading: n });
        }
    }
    let unread = doubts.iter().filter_map(|d| match d {
        Doubt::ViewAndBody { view } => Some(*view),
        _ => None,
    });
    Rest {
        lines: over,
        readings,
        unread: unread.collect(),
    }
}

/// The groups that one note with a count names, with the circle that they stand on.
pub(crate) fn patterns<D>(
    sheet: &Sheet<D>,
    all: &[Draft],
    ties: &Ties,
    coords: &Coords,
) -> Vec<Pattern> {
    let on = |members: &[usize]| {
        ties.circles.iter().find(|c| {
            let ring = &sheet.drawn.arcs[c.arc];
            members.iter().all(|m| {
                let p = all[*m].on_page.0;
                all[*m].view == c.view
                    && ((p[0] - ring.centre[0]).hypot(p[1] - ring.centre[1]) - ring.radius).abs()
                        <= NEAR
            })
        })
    };
    let pattern = |(members, reading): &(Vec<usize>, usize)| Pattern {
        members: members.clone(),
        circle: on(members).map(|c| ([coords.mm(c.centre[0]), coords.mm(c.centre[1])], c.diameter)),
        reading: Some(*reading),
    };
    ties.groups.iter().map(pattern).collect()
}
