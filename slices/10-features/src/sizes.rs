//! The ties of slice 7 at their features: a size between two places becomes a link between two coordinates, a size at a round
//! becomes its diameter, and a note keeps its rows. A count holds for the rounds that are drawn alike and have no size of their
//! own; it has to be their number.
//! Provenance: original code. One size at one of several like holes without a count is given to each and marked: rule 21 of
//! docs/standards/RULES.md (branch issue-301-rules); that a count is checked against the drawn shapes: its rules 63 and 162.

use crate::Sheet;
use crate::doubt::Doubt;
use crate::draft::{Draft, Kind};
use crate::drawn::Drawn;
use crate::frame::{Frame, Look, NEAR};
use crate::nodes::{Coords, Id, Link};
use crate::sort::Sorted;
use crate::words::rows;
use pdf2sc_sheet::{Holds, Point, Reading, Shows, Sort, Unit};

/// A circle of dashes of two lengths with a size: holes stand on it.
#[derive(Clone, Copy, Debug)]
pub(crate) struct HoleCircle {
    pub view: usize,
    pub arc: usize,
    pub centre: [Id; 2],
    /// In mm: by its number, or as it is drawn.
    pub diameter: f64,
}

#[derive(Clone, Debug, Default)]
pub(crate) struct Ties {
    /// The readings that nothing uses.
    pub unused: Vec<usize>,
    pub doubts: Vec<Doubt>,
    pub circles: Vec<HoleCircle>,
    /// The readings that hold for each hole of the sheet.
    pub each: Vec<usize>,
    /// Groups of rounds that one note with a count names: the drafts, and the reading.
    pub groups: Vec<(Vec<usize>, usize)>,
    /// The readings that are the size of the body itself.
    pub body: Vec<usize>,
}

fn mm_of(unit: Unit) -> f64 {
    match unit {
        Unit::Mm => 1.0,
        Unit::Inch => 25.4,
    }
}

fn pair(look: &Look, coords: &mut Coords, dim: usize, p: [f64; 2], q: [f64; 2]) -> (Id, Id) {
    let axis = if dim == 0 { look.across.0 } else { look.up.0 };
    (
        coords.node(axis, p[dim], look.near()),
        coords.node(axis, q[dim], look.near()),
    )
}

/// A size between two places: along which way of the page does it measure? The way in which its number is as long as its line.
fn length(
    look: &Look,
    coords: &mut Coords,
    n: usize,
    value: f64,
    ends: [Point; 2],
    out: &mut Ties,
) {
    let (p, q) = (look.mm(ends[0]), look.mm(ends[1]));
    let far = [(p[0] - q[0]).abs(), (p[1] - q[1]).abs()];
    let fits = |dim: usize| (far[dim] - value).abs() <= 2.0 * look.near() + 0.01 * value;
    let link = |coords: &mut Coords, dim: usize| {
        let (a, b) = pair(look, coords, dim, p, q);
        Link {
            a,
            b,
            value,
            reading: n,
        }
    };
    let near = look.near();
    match (far[0] <= near, far[1] <= near, fits(0), fits(1)) {
        (true, true, ..) => out.doubts.push(Doubt::WhichWay { reading: n }),
        (_, true, ..) | (false, false, true, false) => {
            let one = link(coords, 0);
            coords.link(one);
        }
        (true, ..) | (false, false, false, true) => {
            let one = link(coords, 1);
            coords.link(one);
        }
        (false, false, true, true) => {
            let both = vec![link(coords, 0), link(coords, 1)];
            coords.choice(both);
        }
        (false, false, false, false) => {
            out.doubts.push(Doubt::WhichWay { reading: n });
            out.unused.push(n);
        }
    }
}

/// A circle on which holes stand: its diameter is a size across its middle, along each way of the page. Gives the middle.
fn across_round(
    look: &Look,
    coords: &mut Coords,
    c: Point,
    r: f64,
    value: f64,
    n: usize,
) -> [Id; 2] {
    let m = look.mm(c);
    let centre = pair(look, coords, 0, m, m).0;
    let other = pair(look, coords, 1, m, m).0;
    for (dim, far) in [[r, 0.0], [0.0, r]].into_iter().enumerate() {
        let (p, q) = (
            look.mm([c[0] - far[0], c[1] - far[1]]),
            look.mm([c[0] + far[0], c[1] + far[1]]),
        );
        let (a, b) = pair(look, coords, dim, p, q);
        coords.across(a, b, if dim == 0 { centre } else { other });
        coords.link(Link {
            a,
            b,
            value,
            reading: n,
        });
    }
    if look.across.0 < look.up.0 {
        [centre, other]
    } else {
        [other, centre]
    }
}

fn round(
    (drawn, sorted, body): (&Drawn, &[Sorted], &[usize]),
    look: &Look,
    (n, reading, unit): (usize, &Reading, f64),
    (middle, radius): (Point, f64),
    drafts: &mut [Draft],
    coords: &mut Coords,
    out: &mut Ties,
) {
    let same = |arc: usize| {
        let a = &drawn.arcs[arc];
        (a.centre[0] - middle[0]).hypot(a.centre[1] - middle[1]) <= 2.0 * NEAR
            && (a.radius - radius).abs() <= 2.0 * NEAR
    };
    let value = reading.value.map(|v| v * unit);
    let diameter = match reading.sort {
        Sort::Diameter => value,
        Sort::Radius => value.map(|v| 2.0 * v),
        _ => None,
    };
    let in_view = |d: &&mut Draft| d.view == look.view || d.kind == Kind::Ring || d.arcs.len() > 1;
    let Some(draft) = drafts
        .iter_mut()
        .filter(in_view)
        .find(|d| d.arcs.iter().any(|a| same(*a)))
    else {
        if body.iter().any(|a| same(*a)) {
            out.body.push(n);
        } else if let Some(&arc) = sorted[look.view].middle_rounds.iter().find(|a| same(**a)) {
            let c = drawn.arcs[arc].centre;
            let by_number = diameter.filter(|_| reading.sort == Sort::Diameter);
            let centre = match by_number {
                Some(d) => across_round(look, coords, c, drawn.arcs[arc].radius, d, n),
                None => {
                    out.doubts.push(Doubt::NoValue { reading: n });
                    let m = look.mm(c);
                    let (a, b) = (pair(look, coords, 0, m, m).0, pair(look, coords, 1, m, m).0);
                    if look.across.0 < look.up.0 {
                        [a, b]
                    } else {
                        [b, a]
                    }
                }
            };
            let diameter = by_number.unwrap_or(2.0 * drawn.arcs[arc].radius * look.k);
            out.circles.push(HoleCircle {
                view: look.view,
                arc,
                centre,
                diameter,
            });
        } else {
            out.unused.push(n);
            out.doubts.push(Doubt::NotUsed { reading: n });
        }
        return;
    };
    draft.said.push(n);
    match (draft.kind, diameter, draft.sides) {
        (Kind::Round { .. }, ..) => {
            let said = rows(&reading.text);
            let threaded = said.first().is_some_and(|r| r.thread.is_some());
            if let (Some(d), false, None) = (diameter, threaded, draft.size) {
                draft.size = Some((d, n));
            }
            draft.rows.extend(said.into_iter().map(|r| (r, unit, n)));
        }
        // The width of a slot or the diameter of a ring: between the two sides, across the middle.
        (Kind::Slot, Some(d), Some(sides)) => {
            let narrow = (0..2).min_by(|a, b| {
                let wide =
                    |i: &usize| (coords.drawn(sides[*i][1]) - coords.drawn(sides[*i][0])).abs();
                wide(a).total_cmp(&wide(b))
            });
            let i = narrow.unwrap_or(0);
            coords.link(Link {
                a: sides[i][0],
                b: sides[i][1],
                value: d,
                reading: n,
            });
        }
        (Kind::Ring, Some(d), Some(sides)) => {
            let i = usize::from(draft.plane[1] != draft.axis);
            coords.link(Link {
                a: sides[i][0],
                b: sides[i][1],
                value: d,
                reading: n,
            });
        }
        _ => draft.doubts.push(Doubt::NoValue { reading: n }),
    }
}

/// Puts each tie at its feature. `body`: the rounds that are the body itself.
pub(crate) fn tie<D>(
    sheet: &Sheet<D>,
    frame: &Frame,
    sorted: &[Sorted],
    body: &[usize],
    drafts: &mut [Draft],
    coords: &mut Coords,
) -> Ties {
    let mut out = Ties::default();
    let sheet_unit = mm_of(*sheet.settled.unit.value());
    for tie in sheet.ties {
        let tied = tie.value();
        let n = tied.reading;
        let Some(reading) = sheet.readings.get(n).map(|r| r.value()) else {
            continue;
        };
        if matches!(reading.sort, Sort::General | Sort::Nothing) {
            continue;
        }
        let unit = reading.unit.map_or(sheet_unit, mm_of);
        let span = tied
            .span
            .and_then(|s| sheet.spans.get(s))
            .map(|s| s.value());
        let look = span
            .and_then(|s| s.view)
            .and_then(|v| frame.looks.get(v).copied().flatten());
        let (Some(span), Some(look)) = (span, look) else {
            if span.is_none() && matches!(reading.holds, Holds::Each { .. }) {
                out.each.push(n);
            } else {
                out.unused.push(n);
                out.doubts.push(Doubt::NotUsed { reading: n });
            }
            continue;
        };
        match span.shows {
            Shows::Length if reading.reference => {}
            Shows::Length => match reading.value {
                Some(value) if reading.count <= 1 => {
                    length(
                        &look,
                        coords,
                        n,
                        value * unit,
                        [span.from, span.to],
                        &mut out,
                    );
                }
                Some(_) => {
                    out.unused.push(n);
                    out.doubts.push(Doubt::NotUsed { reading: n });
                }
                None => {
                    out.unused.push(n);
                    out.doubts.push(Doubt::NoValue { reading: n });
                }
            },
            Shows::Round { middle, radius } => {
                let at = (middle, radius);
                round(
                    (sheet.drawn, sorted, body),
                    &look,
                    (n, reading, unit),
                    at,
                    drafts,
                    coords,
                    &mut out,
                );
            }
            Shows::Angle { .. } => {
                out.unused.push(n);
                out.doubts.push(Doubt::NotUsed { reading: n });
            }
        }
    }
    out
}

/// A size with a count holds for the rounds that are drawn alike and have none.
pub(crate) fn counts<D>(sheet: &Sheet<D>, drafts: &mut [Draft], out: &mut Ties) {
    for i in 0..drafts.len() {
        // The note of a round is its first reading; a tapped hole has one and no size by a number.
        let (Some(&n), true, None) = (
            drafts[i].said.first(),
            drafts[i].is_round(),
            drafts[i].pattern,
        ) else {
            continue;
        };
        let size = drafts[i].size;
        let said = sheet.readings.get(n).map_or(1, |r| r.value().count.max(1));
        let (kind, view, radius) = (drafts[i].kind, drafts[i].view, drafts[i].radius);
        let near = NEAR * radius / drafts[i].on_page.1.max(1e-9);
        let alike: Vec<usize> = (0..drafts.len())
            .filter(|&j| {
                let d = &drafts[j];
                j != i
                    && d.kind == kind
                    && d.view == view
                    && d.said.is_empty()
                    && (d.radius - radius).abs() <= near
            })
            .collect();
        let drawn = 1 + alike.len() as u32;
        let (rows, told) = (drafts[i].rows.clone(), drafts[i].said.clone());
        for &j in &alike {
            drafts[j].size = size;
            drafts[j].rows = rows.clone();
            drafts[j].said = told.clone();
            if said == 1 {
                drafts[j].doubts.push(Doubt::NoCount { reading: n });
            }
        }
        if said != drawn && said != 1 {
            for &j in alike.iter().chain([&i]) {
                drafts[j].doubts.push(Doubt::Count {
                    reading: n,
                    said,
                    drawn,
                });
            }
        }
        if drawn > 1 {
            let group = out.groups.len();
            let mut members = alike;
            members.push(i);
            members.sort_unstable();
            members
                .iter()
                .for_each(|&j| drafts[j].pattern = Some(group));
            out.groups.push((members, n));
        }
    }
    for draft in drafts
        .iter_mut()
        .filter(|d| d.is_round() && d.size.is_none())
    {
        draft.doubts.push(Doubt::SizeFromDrawing);
    }
}
