//! What kind of thing each round is: a hole, the mouth of the hole inside it (counterbore, countersink, spotface), a tapped
//! hole, a groove. The rows of one note are one hole: first the hole, then its mouths, each at the round of its size.
//! Provenance: original code. Rule 171 of docs/standards/RULES.md (branch issue-301-rules): the rows of one hole note are one
//! hole.

use crate::doubt::Doubt;
use crate::draft::{Draft, Kind};
use crate::feature::Role;
use crate::words::{Mouth, Row};

fn around_same(a: &Draft, b: &Draft) -> bool {
    a.is_round() && b.is_round() && a.view == b.view && a.centre == b.centre
}

/// The rows of a note that are about a mouth go to the round around the same middle that is as large as the row says, or that
/// has no note of its own.
pub(crate) fn mouths(drafts: &mut [Draft]) {
    for i in 0..drafts.len() {
        let moved: Vec<(Row, f64, usize)> = drafts[i]
            .rows
            .iter()
            .skip(1)
            .filter(|r| r.0.mouth.is_some())
            .cloned()
            .collect();
        if moved.is_empty() {
            continue;
        }
        drafts[i].rows.retain(|r| !moved.contains(r));
        for (row, unit, n) in moved {
            let fits = |d: &Draft| match row.diameter {
                Some(said) => (said * unit / 2.0 - d.radius).abs() <= 0.02 * d.radius + 0.05,
                None => d.rows.is_empty(),
            };
            let target = (0..drafts.len())
                .find(|&j| j != i && around_same(&drafts[i], &drafts[j]) && fits(&drafts[j]));
            match target {
                Some(j) => {
                    if let (Some(d), None) = (row.diameter, drafts[j].size) {
                        drafts[j].size = Some((d * unit, n));
                    }
                    drafts[j].said.push(n);
                    drafts[j].rows.insert(0, (row, unit, n));
                }
                None => drafts[i].doubts.push(Doubt::MouthNotDrawn { reading: n }),
            }
        }
    }
}

/// The role of each draft, with the doubts that its note leaves. `of` in a mouth is the number of the draft inside it.
pub(crate) fn roles(drafts: &mut [Draft]) -> Vec<Role> {
    let mut out = Vec::new();
    for i in 0..drafts.len() {
        let inner = (0..drafts.len())
            .filter(|&j| {
                j != i && around_same(&drafts[i], &drafts[j]) && drafts[j].radius < drafts[i].radius
            })
            .max_by(|a, b| drafts[*a].radius.total_cmp(&drafts[*b].radius));
        let draft = &mut drafts[i];
        let unknown: Vec<usize> = draft
            .rows
            .iter()
            .filter(|r| r.0.unknown || r.0.circle)
            .map(|r| r.2)
            .collect();
        draft.doubts.extend(
            unknown
                .into_iter()
                .map(|reading| Doubt::NotUnderstood { reading }),
        );
        let first = draft.rows.first().cloned();
        let role = match (draft.kind, first) {
            (Kind::Slot, _) => Role::Slot,
            (Kind::Step, _) => Role::Step,
            (Kind::Ring, _) => Role::Ring,
            (Kind::Round { bite: true, .. }, _) => Role::Groove,
            (
                Kind::Round { .. },
                Some((
                    Row {
                        mouth: Some(kind),
                        angle,
                        ..
                    },
                    ..,
                )),
            ) => Role::Mouth {
                kind,
                of: inner,
                angle,
            },
            (
                Kind::Round { .. },
                Some((
                    Row {
                        thread: Some(thread),
                        ..
                    },
                    unit,
                    _,
                )),
            ) => {
                let mut thread = thread;
                // A thread that is named M has its diameter and its pitch in mm, whatever the unit of the sheet is: a metric
                // thread may stand on an inch sheet (rule 48 of docs/standards/RULES.md, branch issue-301-rules).
                let own = if thread.name.starts_with('M') {
                    1.0
                } else {
                    unit
                };
                thread.nominal = thread.nominal.map(|n| n * own);
                thread.pitch = thread.pitch.map(|n| n * own);
                thread.deep = thread.deep.map(|n| n * unit);
                Role::Tapped(thread)
            }
            (Kind::Round { hidden: false, .. }, _) if inner.is_some() => {
                // Two rounds around one middle and no word: the wider one is taken as a counterbore, and says so.
                draft.doubts.push(Doubt::MouthAssumed);
                Role::Mouth {
                    kind: Mouth::Counterbore,
                    of: inner,
                    angle: None,
                }
            }
            (Kind::Round { .. }, _) => Role::Hole,
        };
        out.push(role);
    }
    out
}
