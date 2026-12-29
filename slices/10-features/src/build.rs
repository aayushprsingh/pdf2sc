//! The road through the slice: the frame, the shapes of each view, their coordinates, their walls in the other views, the ties,
//! the numbers carried as far as they go, and then each feature as a claim with its own doubts and those of what it was made of.
//! Provenance: original code.

use crate::Sheet;
use crate::doubt::Doubt;
use crate::draft::{Draft, Kind, Saw, drafts};
use crate::explain::Page;
use crate::feature::{Feature, Features, Rest, Role, Seen, Shape};
use crate::frame::{Frame, NEAR, frame};
use crate::nodes::{By, Coords, Id, Odd};
use crate::rest::{inherit, patterns, rest};
use crate::roles::{mouths, roles};
use crate::shapes::{Shapes, shapes};
use crate::sizes::{counts, tie};
use crate::sort::sorted;
use crate::walls::walls;
use pdf2sc_sheet::{Area, Claim, Slice};

fn with<T, D: From<Doubt>>(mut claim: Claim<T, D>, doubts: Vec<Doubt>) -> Claim<T, D> {
    doubts
        .into_iter()
        .for_each(|d| claim.doubt(Slice::Features, D::from(d)));
    claim
}

pub(crate) fn build<D: Clone + PartialEq + From<Doubt>>(sheet: &Sheet<D>) -> Features<D> {
    let nothing = |doubts: Vec<Doubt>| Features {
        frame: None,
        features: Vec::new(),
        patterns: Vec::new(),
        rest: with(Claim::only(Rest::default()), doubts),
    };
    if !sheet.drawn.is_sound() {
        return nothing(vec![Doubt::PageNotRead]);
    }
    let (found, mut doubts) = frame(sheet.views, sheet.settled, sheet.body);
    let Some(frame) = found else {
        return nothing(doubts);
    };
    // A view that is not looked at gets a box that holds nothing.
    let no_box = Area::of([0.0, 0.0, -1.0, -1.0]);
    let areas: Vec<Area> = frame
        .looks
        .iter()
        .map(|l| l.map_or(no_box, |l| l.area))
        .collect();
    let lines = sorted(sheet.drawn, &areas);
    let found: Vec<Shapes> = areas
        .iter()
        .zip(&lines)
        .map(|(a, s)| shapes(sheet.drawn, a, s))
        .collect();
    let open = frame.looks.iter().flatten().filter(|l| found[l.view].open);
    doubts.extend(open.map(|l| Doubt::Outline { view: l.view }));
    let near = frame
        .looks
        .iter()
        .flatten()
        .map(|l| l.near())
        .fold(f64::INFINITY, f64::min);
    let mut coords = Coords::default();
    for axis in 0..3 {
        coords.known(axis, 0.0, near);
        coords.known(axis, frame.long[axis], near);
        if frame.turned.is_some_and(|t| t != axis) {
            coords.known(axis, frame.long[axis] / 2.0, near);
        }
    }
    let (mut all, body, more) = drafts(&frame, &found, &mut coords);
    doubts.extend(more);
    for draft in all.iter_mut().filter(|d| d.kind != Kind::Ring) {
        for look in frame
            .looks
            .iter()
            .flatten()
            .filter(|l| l.view != draft.view)
        {
            let Some(across) = look.other(draft.axis).filter(|a| draft.plane.contains(a)) else {
                continue;
            };
            let reach = draft.reach(&coords, across, frame.long[across]);
            let long = [frame.long[across], frame.long[draft.axis]];
            let shown = walls(
                sheet.drawn,
                look,
                &lines[look.view],
                draft.axis,
                across,
                reach,
                long,
            );
            let longest = shown
                .pieces
                .iter()
                .max_by(|a, b| (a.0[1] - a.0[0]).total_cmp(&(b.0[1] - b.0[0])));
            match longest {
                Some((far, closed)) => {
                    if shown.pieces.len() > 1 {
                        draft.doubts.push(Doubt::WallsDiffer { view: look.view });
                    }
                    let ends = [
                        coords.node(draft.axis, far[0], look.near()),
                        coords.node(draft.axis, far[1], look.near()),
                    ];
                    draft.seen.push(Saw {
                        view: look.view,
                        ends,
                        closed: *closed,
                    });
                }
                None if shown.can_show && !lines[look.view].hidden.is_empty() => {
                    draft.doubts.push(Doubt::NoWalls { view: look.view });
                }
                None => {}
            }
        }
    }
    let mut ties = tie(sheet, &frame, &lines, &body, &mut all, &mut coords);
    mouths(&mut all);
    counts(sheet, &mut all, &mut ties);
    coords.solve();
    let kinds = roles(&mut all);
    let mut sources: Vec<Vec<usize>> = Vec::new();
    let mut features: Vec<Feature> = Vec::new();
    for (draft, role) in all.iter_mut().zip(kinds) {
        let (feature, from) = feature(draft, role, &coords, &frame);
        features.push(feature);
        sources.push(from);
    }
    // What is odd about a size goes to the features that were placed by it; else to the rest.
    for odd in coords.odd.clone() {
        let (reading, doubt) = match odd {
            Odd::NumberAndLine(reading) => (reading, Doubt::NumberAndLine { reading }),
            Odd::TwoNumbers(reading) => (reading, Doubt::TwoNumbers { reading }),
        };
        let hit: Vec<usize> = (0..all.len())
            .filter(|i| sources[*i].contains(&reading))
            .collect();
        hit.iter().for_each(|i| all[*i].doubts.push(doubt.clone()));
        if hit.is_empty() {
            doubts.push(doubt);
        }
    }
    let page = Page {
        drawn: sheet.drawn,
        frame: &frame,
        sorted: &lines,
        shapes: &found,
        drafts: &all,
        body: &body,
    };
    let rest = rest(sheet, &page, &ties, &coords, &sources, &mut doubts);
    let patterns = patterns(sheet, &all, &ties, &coords);
    for (n, pattern) in patterns.iter().enumerate() {
        pattern
            .members
            .iter()
            .for_each(|m| features[*m].pattern = Some(n));
    }
    let claims = features.into_iter().zip(&all).zip(&sources);
    let claims = claims.map(|((f, draft), from)| {
        inherit(
            sheet,
            with(Claim::only(f), draft.doubts.clone()),
            draft,
            from,
        )
    });
    Features {
        frame: Some(frame),
        features: claims.collect(),
        patterns,
        rest: with(Claim::only(rest), doubts),
    }
}

/// One feature from its draft, with the readings that its places and its size come from.
fn feature(draft: &mut Draft, role: Role, coords: &Coords, frame: &Frame) -> (Feature, Vec<usize>) {
    let mut ids: Vec<Id> = draft.sides.map_or(draft.centre.to_vec(), |s| s.concat());
    let placed = ids.iter().all(|id| coords.by(*id) != By::Drawing);
    if !placed {
        draft.doubts.push(Doubt::PlaceFromDrawing);
    }
    let middle = |s: [Id; 2]| (coords.mm(s[0]) + coords.mm(s[1])) / 2.0;
    let far = |s: [Id; 2]| (coords.mm(s[1]) - coords.mm(s[0])).abs();
    let mut at = [coords.mm(draft.centre[0]), coords.mm(draft.centre[1])];
    let shape = match (draft.kind, draft.sides) {
        (Kind::Slot, Some(s)) => {
            at = [middle(s[0]), middle(s[1])];
            let i = usize::from(far(s[1]) > far(s[0]));
            Shape::Slot {
                long: far(s[i]),
                wide: far(s[1 - i]),
                along: draft.plane[i],
            }
        }
        (Kind::Step, Some(s)) => {
            at = [middle(s[0]), middle(s[1])];
            let low = [
                coords.mm(s[0][0]).min(coords.mm(s[0][1])),
                coords.mm(s[1][0]).min(coords.mm(s[1][1])),
            ];
            Shape::Step {
                low,
                high: [low[0] + far(s[0]), low[1] + far(s[1])],
            }
        }
        (Kind::Ring, Some(s)) => {
            let i = usize::from(draft.plane[1] == draft.axis);
            let ends = [coords.mm(s[i][0]), coords.mm(s[i][1])];
            let other: Vec<usize> = (0..3).filter(|a| *a != draft.axis).collect();
            at = [frame.long[other[0]] / 2.0, frame.long[other[1]] / 2.0];
            draft.plane = [other[0], other[1]];
            Shape::Ring {
                diameter: far(s[1 - i]),
                from: ends[0].min(ends[1]),
                to: ends[0].max(ends[1]),
            }
        }
        _ => {
            let drawn = 2.0 * draft.radius;
            if let Some((said, reading)) = draft.size
                && (said - drawn).abs()
                    > 2.0 * NEAR * draft.radius / draft.on_page.1.max(1e-9) + 0.01 * said
            {
                draft.doubts.push(Doubt::NumberAndLine { reading });
            }
            Shape::Round {
                diameter: draft.size.map_or(drawn, |s| s.0),
            }
        }
    };
    let seen = draft.seen.iter().map(|s| {
        let (a, b) = (coords.mm(s.ends[0]), coords.mm(s.ends[1]));
        let numbered = [
            coords.by(s.ends[0]) != By::Drawing,
            coords.by(s.ends[1]) != By::Drawing,
        ];
        let swap = a > b;
        Seen {
            view: s.view,
            from: a.min(b),
            to: a.max(b),
            numbered: if swap {
                [numbered[1], numbered[0]]
            } else {
                numbered
            },
            closed: if swap {
                [s.closed[1], s.closed[0]]
            } else {
                s.closed
            },
        }
    });
    let seen: Vec<Seen> = seen.collect();
    ids.extend(draft.seen.iter().flat_map(|s| s.ends));
    let mut from: Vec<usize> = ids
        .iter()
        .flat_map(|id| coords.from(*id).iter().copied())
        .collect();
    from.extend(draft.said.iter().copied());
    from.extend(draft.size.map(|s| s.1));
    from.sort_unstable();
    from.dedup();
    let feature = Feature {
        shape,
        role,
        axis: draft.axis,
        at,
        view: draft.view,
        said: draft.said.clone(),
        seen,
        pattern: None,
        far_side: draft.rows.iter().any(|r| r.0.far_side),
        hidden: matches!(draft.kind, Kind::Round { hidden: true, .. }),
    };
    (feature, from)
}
