//! From the shapes of the views to features in the making: each shape gets the coordinates of its middle and of its sides, so
//! that numbers can reach them. On a turned part two pieces that the outline lacks on both sides of the axis are one ring.
//! Provenance: original code.

use crate::doubt::Doubt;
use crate::frame::{Frame, Look};
use crate::nodes::{Coords, Id};
use crate::shapes::{Circle, Shapes};
use crate::words::Row;
use pdf2sc_sheet::{Area, Point};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Kind {
    /// `bite`: an arc on the edge of the view. `hidden`: drawn with dashes.
    Round {
        bite: bool,
        hidden: bool,
    },
    Slot,
    Step,
    Ring,
}

/// What another view shows of it: the two coordinates along its axis where its walls end, and whether a line closes it there.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Saw {
    pub view: usize,
    pub ends: [Id; 2],
    pub closed: [bool; 2],
}

#[derive(Clone, Debug)]
pub(crate) struct Draft {
    pub kind: Kind,
    pub view: usize,
    pub axis: usize,
    /// The two edges of the body in which its shape lies, the lower one first.
    pub plane: [usize; 2],
    /// Its middle on each of them.
    pub centre: [Id; 2],
    /// Its lowest and its highest coordinate on each of them. None for a round: its middle and its radius say it.
    pub sides: Option<[[Id; 2]; 2]>,
    /// Of a round: as it is drawn, in mm and on the page.
    pub radius: f64,
    pub on_page: (Point, f64),
    pub lines: Vec<usize>,
    pub arcs: Vec<usize>,
    pub seen: Vec<Saw>,
    /// The diameter that a number gives, in mm, and its reading.
    pub size: Option<(f64, usize)>,
    pub said: Vec<usize>,
    /// What its notes say, row by row, with the unit of each as mm for one.
    pub rows: Vec<(Row, f64, usize)>,
    pub doubts: Vec<Doubt>,
    pub pattern: Option<usize>,
}

impl Draft {
    fn new(kind: Kind, look: &Look, centre: [Id; 2]) -> Self {
        let mut plane = [look.across.0, look.up.0];
        plane.sort_unstable();
        Self {
            kind,
            view: look.view,
            axis: look.normal,
            plane,
            centre,
            sides: None,
            radius: 0.0,
            on_page: ([0.0, 0.0], 0.0),
            lines: Vec::new(),
            arcs: Vec::new(),
            seen: Vec::new(),
            size: None,
            said: Vec::new(),
            rows: Vec::new(),
            doubts: Vec::new(),
            pattern: None,
        }
    }

    /// From where to where it reaches along an edge of its plane, as it is drawn, in mm; a round only as far as the body goes.
    pub fn reach(&self, coords: &Coords, axis: usize, long: f64) -> [f64; 2] {
        let i = usize::from(self.plane[1] == axis);
        match self.sides {
            Some(sides) => [coords.drawn(sides[i][0]), coords.drawn(sides[i][1])],
            None => {
                let at = coords.drawn(self.centre[i]);
                [(at - self.radius).max(0.0), (at + self.radius).min(long)]
            }
        }
    }

    pub fn is_round(&self) -> bool {
        matches!(self.kind, Kind::Round { .. })
    }
}

/// The two coordinates of a place of a view, in the order of `plane`.
fn at(look: &Look, coords: &mut Coords, p: Point) -> [Id; 2] {
    let mm = look.mm(p);
    let a = coords.node(look.across.0, mm[0], look.near());
    let b = coords.node(look.up.0, mm[1], look.near());
    if look.across.0 < look.up.0 {
        [a, b]
    } else {
        [b, a]
    }
}

/// Lowest and highest coordinate on each edge of the plane, for a box of the page.
fn sides(look: &Look, coords: &mut Coords, area: &Area) -> [[Id; 2]; 2] {
    let (p, q) = (
        look.mm([area.left, area.top]),
        look.mm([area.right, area.bottom]),
    );
    let mut pair = |axis: usize, one: f64, other: f64| {
        let (low, high) = (one.min(other), one.max(other));
        [
            coords.node(axis, low, look.near()),
            coords.node(axis, high, look.near()),
        ]
    };
    let (a, b) = (pair(look.across.0, p[0], q[0]), pair(look.up.0, p[1], q[1]));
    if look.across.0 < look.up.0 {
        [a, b]
    } else {
        [b, a]
    }
}

fn round(look: &Look, coords: &mut Coords, c: &Circle, bite: bool) -> Draft {
    let centre = at(look, coords, c.c);
    let mut draft = Draft::new(
        Kind::Round {
            bite,
            hidden: c.hidden,
        },
        look,
        centre,
    );
    draft.radius = c.r * look.k;
    draft.on_page = (c.c, c.r);
    draft.arcs.push(c.arc);
    draft
}

/// The drafts of all views, and the rounds that are the body itself.
pub(crate) fn drafts(
    frame: &Frame,
    shapes: &[Shapes],
    coords: &mut Coords,
) -> (Vec<Draft>, Vec<usize>, Vec<Doubt>) {
    let (mut out, mut body, mut axial, mut doubts) =
        (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    for look in frame.looks.iter().flatten() {
        let found = &shapes[look.view];
        let along_axis = frame.turned == Some(look.normal);
        body.extend(found.round_outline);
        for c in &found.circles {
            let mm = look.mm(c.c);
            let size = look.size();
            let on_axis = (mm[0] - size[0] / 2.0).abs() <= look.near()
                && (mm[1] - size[1] / 2.0).abs() <= look.near();
            if along_axis && on_axis {
                axial.push((*look, *c));
            } else {
                out.push(round(look, coords, c, false));
            }
        }
        out.extend(found.bites.iter().map(|c| round(look, coords, c, true)));
        for slot in &found.obrounds {
            let middle = [
                (slot.c[0][0] + slot.c[1][0]) / 2.0,
                (slot.c[0][1] + slot.c[1][1]) / 2.0,
            ];
            let centre = at(look, coords, middle);
            let area = Area::of([
                slot.c[0][0] - slot.r,
                slot.c[0][1] - slot.r,
                slot.c[1][0] + slot.r,
                slot.c[1][1] + slot.r,
            ]);
            let mut draft = Draft::new(Kind::Slot, look, centre);
            let around = sides(look, coords, &area);
            // The width and the length of a slot are sizes across its own middle.
            (0..2).for_each(|i| coords.across(around[i][0], around[i][1], centre[i]));
            draft.sides = Some(around);
            draft.on_page = (slot.c[0], slot.r);
            draft.radius = slot.r * look.k;
            draft.arcs.extend(slot.arcs);
            draft.lines.extend(slot.lines);
            out.push(draft);
        }
        match frame.turned {
            Some(axis) if look.normal != axis => rings(
                look,
                coords,
                axis,
                frame,
                &found.notches,
                &mut out,
                &mut doubts,
            ),
            Some(_) => {}
            None => {
                for notch in &found.notches {
                    let middle = [
                        (notch.left + notch.right) / 2.0,
                        (notch.top + notch.bottom) / 2.0,
                    ];
                    let mut draft = Draft::new(Kind::Step, look, at_plain(look, coords, middle));
                    draft.sides = Some(sides(look, coords, notch));
                    out.push(draft);
                }
            }
        }
    }
    // A circle around the axis of a turned part: the body, a ring that is seen from its end, or else a hole along the axis.
    for (look, c) in axial {
        let r = c.r * look.k;
        let radial = (0..3).find(|a| Some(*a) != frame.turned).unwrap_or(0);
        if (r - frame.long[radial] / 2.0).abs() <= look.near() {
            body.push(c.arc);
            continue;
        }
        let ring = out
            .iter_mut()
            .find(|d| d.kind == Kind::Ring && (d.radius - r).abs() <= look.near());
        match ring {
            Some(ring) => ring.arcs.push(c.arc),
            None => {
                let same = |d: &Draft| {
                    d.is_round() && d.axis == look.normal && (d.radius - r).abs() <= look.near()
                };
                match out
                    .iter_mut()
                    .find(|d| same(d) && d.plane.iter().all(|a| *a != look.normal))
                {
                    // The same hole seen from the other end.
                    Some(known) if known.view != look.view && on_axis_of(known, coords, frame) => {
                        known.arcs.push(c.arc)
                    }
                    _ => out.push(round(&look, coords, &c, false)),
                }
            }
        }
    }
    (out, body, doubts)
}

fn on_axis_of(draft: &Draft, coords: &Coords, frame: &Frame) -> bool {
    (0..2).all(|i| {
        (coords.drawn(draft.centre[i]) - frame.long[draft.plane[i]] / 2.0).abs()
            <= 1e-6 + 0.01 * frame.long[draft.plane[i]]
    })
}

/// The coordinates of a place that is no middle of anything round.
fn at_plain(look: &Look, coords: &mut Coords, p: Point) -> [Id; 2] {
    let mm = look.mm(p);
    // A middle of a box is nothing that a size points at: it gets coordinates of its own, which nothing else is joined to.
    let a = coords.node(look.across.0, mm[0], 0.0);
    let b = coords.node(look.up.0, mm[1], 0.0);
    if look.across.0 < look.up.0 {
        [a, b]
    } else {
        [b, a]
    }
}

/// Two pieces that the outline of a turned part lacks, one on each side of the axis, are one ring.
fn rings(
    look: &Look,
    coords: &mut Coords,
    axis: usize,
    frame: &Frame,
    notches: &[Area],
    out: &mut Vec<Draft>,
    doubts: &mut Vec<Doubt>,
) {
    let Some(radial) = look.other(axis) else {
        return;
    };
    let wide = frame.long[radial];
    // Of each piece: along the axis from..to, and across from..to, in mm.
    let spans: Vec<([f64; 2], [f64; 2])> = notches
        .iter()
        .map(|n| {
            let (p, q) = (look.mm([n.left, n.top]), look.mm([n.right, n.bottom]));
            let pair = |i: usize| [p[i].min(q[i]), p[i].max(q[i])];
            let i = usize::from(look.up.0 == axis);
            (pair(i), pair(1 - i))
        })
        .collect();
    let near = look.near();
    let same = |a: f64, b: f64| (a - b).abs() <= near;
    for (along, across) in &spans {
        if across[0] > wide / 2.0 {
            continue; // the upper one of a pair is found with its lower one
        }
        let twin = spans.iter().position(|(a, c)| {
            same(a[0], along[0])
                && same(a[1], along[1])
                && same(c[0], wide - across[1])
                && same(c[1], wide - across[0])
        });
        let known = |d: &Draft| {
            d.kind == Kind::Ring && d.view != look.view && same(d.radius, wide / 2.0 - across[1])
        };
        if twin.is_none() || out.iter().any(known) {
            if twin.is_none() {
                doubts.push(Doubt::Outline { view: look.view });
            }
            continue;
        }
        let centre = [
            coords.node(axis, (along[0] + along[1]) / 2.0, 0.0),
            coords.known(radial, wide / 2.0, near),
        ];
        let ends = [
            coords.node(axis, along[0], near),
            coords.node(axis, along[1], near),
        ];
        let inner = [
            coords.node(radial, across[1], near),
            coords.node(radial, wide - across[1], near),
        ];
        // Its diameter is a size across the axis of the part.
        coords.across(inner[0], inner[1], centre[1]);
        let mut draft = Draft::new(Kind::Ring, look, centre);
        draft.axis = axis;
        draft.plane = [axis.min(radial), axis.max(radial)];
        draft.centre = if axis < radial {
            centre
        } else {
            [centre[1], centre[0]]
        };
        draft.sides = Some(if axis < radial {
            [ends, inner]
        } else {
            [inner, ends]
        });
        draft.radius = wide / 2.0 - across[1];
        out.push(draft);
    }
}
