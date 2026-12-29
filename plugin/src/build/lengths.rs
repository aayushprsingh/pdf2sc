//! Plain names for the lengths of a part, from what each one measures there (#154): `height_at_bottom`, `hole_2_from_left`,
//! `depth_at_front`. A name says only what the views show for certain: the direction, and at which side of the part or at which
//! hole the length ends. A length between two edges inside has the direction alone.
//! Provenance: original code.

use super::net::{Net, Tie};
use super::page::{P, View, near};
use super::places::{AGREE, Round, Solver};
use super::sides::runs;
use super::{Draft, Given};
use crate::file::Kind;
use std::collections::BTreeMap;

/// What a length along x, y and z of the design is called, and the lowest and the highest side there (sides.rs).
const WAYS: [(&str, [&str; 2]); 3] = [
    ("width", ["left", "right"]),
    ("depth", ["front", "back"]),
    ("height", ["bottom", "top"]),
];
/// Points of the page, as places.rs has it for the end of a length at an edge.
const SAME: f64 = 0.4;

/// What stands at one end of a length.
#[derive(PartialEq)]
enum End {
    /// The lowest (0) or the highest (1) side of the part.
    Side(usize),
    /// The middle of a hole or a boss, by its name, or of several holes.
    Round(String),
    /// An edge inside, or something that has no name.
    Inside,
}

impl Solver<'_> {
    /// Names the lengths that have no name yet; the holes have theirs already. `turned`: all lengths run along the part.
    pub fn name_lengths(&self, draft: &mut Draft, turned: bool) {
        for s in self.sizes.iter().filter(|s| s.kind == Kind::Length) {
            if let Some((way, ends)) = self.ends_of(s, &draft.roles) {
                let what = if turned { "length" } else { WAYS[way].0 };
                let name = name(what, WAYS[way].1, ends);
                draft.roles.entry(s.size).or_insert(name);
            }
        }
    }

    fn ends_of(&self, s: &Given, roles: &Roles) -> Option<(usize, [End; 2])> {
        let &[p, q] = s.points.as_slice() else {
            return None;
        };
        // A length that lies aslant has stopped the part already.
        let k = usize::from(!near(p[1], q[1], 0.3));
        let view = self.view_of(p, q, k)?;
        let way = runs(self.views[view].role)[k].0;
        Some((way, [p[k], q[k]].map(|at| self.end(view, k, at, roles))))
    }

    fn end(&self, view: usize, k: usize, at: f64, roles: &Roles) -> End {
        let v = &self.views[view];
        let long = [v.x1 - v.x0, v.y1 - v.y0][k];
        let along = self.on(view, k, at).1;
        if near(along, 0.0, SAME) || near(along, long, SAME) {
            return End::Side(usize::from(along > long / 2.0));
        }
        if has_edge(v, k, at) {
            return End::Inside;
        }
        // The circle itself, or the walls of the hole in a view that looks across it: its circle is in another view.
        let axis = runs(v.role)[k].0;
        let wall = |off: f64| has_edge(v, k, at - off) && has_edge(v, k, at + off);
        let across = |(j, r): &(usize, Round)| {
            let same = |n: &usize| runs(self.views[*j].role)[*n].0 == axis;
            let place = |n: usize| self.on(*j, n, r.arc.centre[n]).1;
            wall(r.arc.radius) && (0..2).filter(same).any(|n| near(place(n), along, SAME))
        };
        let here = |r: &&(usize, Round)| {
            (r.0 == view && near(r.1.arc.centre[k], at, SAME)) || (r.0 != view && across(r))
        };
        let mut rounds: Vec<&Round> = self.radii.iter().filter(here).map(|r| &r.1).collect();
        // Of a hole with a wide end the hole itself gives the name.
        rounds.sort_by(|a, b| a.radius.value.total_cmp(&b.radius.value));
        let inner = |i: &usize| {
            let around = |r: &&Round| {
                let (a, b): (P, P) = (r.arc.centre, rounds[*i].arc.centre);
                near(a[0], b[0], SAME) && near(a[1], b[1], SAME)
            };
            !rounds[..*i].iter().any(around)
        };
        let inner = (0..rounds.len()).filter(inner);
        at_rounds(inner.map(|i| self.sizes[rounds[i].given].size), roles)
    }
}

type Roles = BTreeMap<usize, String>;

/// Whether an edge runs across the length here: then it can belong to that as well as to a hole.
fn has_edge(v: &View, k: usize, at: f64) -> bool {
    let mut all = v.lines.iter().chain(&v.dashed);
    all.any(|(a, b)| near(a[k], b[k], 0.05) && near(a[k], at, SAME))
}

/// The one name of all rounds with their middle here, from the names of their sizes. A corner has none.
fn at_rounds(sizes: impl Iterator<Item = usize>, roles: &Roles) -> End {
    let names = sizes.map(|size| {
        let role = roles.get(&size)?;
        let cut = |end: &&str| role.strip_suffix(*end);
        ["_diameter", "_radius", "_drill"].iter().find_map(cut)
    });
    let names = names.collect::<Option<Vec<_>>>().unwrap_or_default();
    match names.as_slice() {
        [] => End::Inside,
        [first, rest @ ..] if rest.iter().all(|n| n == first) => End::Round((*first).into()),
        all if all.iter().any(|n| n.starts_with("boss")) => End::Inside,
        _ => End::Round("holes".into()),
    }
}

fn name(what: &str, sides: [&str; 2], ends: [End; 2]) -> String {
    match ends {
        [End::Side(a), End::Side(b)] if a != b => format!("total_{what}"),
        [End::Side(s), End::Round(r)] | [End::Round(r), End::Side(s)] => {
            format!("{r}_from_{}", sides[s])
        }
        [End::Side(s), _] | [_, End::Side(s)] => format!("{what}_at_{}", sides[s]),
        [End::Round(a), End::Round(b)] if a == b => format!("{a}_{what}_apart"),
        [End::Round(a), End::Round(b)] => format!("{}_to_{}", (&a).min(&b), (&a).max(&b)),
        _ => format!("{what}_inside"),
    }
}

/// The same for a flat part. `truth`: its corners and then the middles of its holes. `holes`: the size of each of these.
pub fn name_flat<'a>(
    (net, truth): (&Net, &[P]),
    lengths: impl Iterator<Item = (usize, &'a Tie)>,
    holes: &BTreeMap<usize, usize>,
    draft: &mut Draft,
) {
    for (size, tie) in lengths {
        let Tie::Level(k, from, to) = *tie else {
            continue;
        };
        let most = truth.iter().map(|p| p[k]).fold(0.0, f64::max);
        let ends = [from, to].map(|level| {
            let at = truth[net.corner_on(k, level)][k];
            let on: Vec<usize> = (0..truth.len())
                .filter(|i| near(truth[*i][k], at, AGREE))
                .collect();
            if near(at, 0.0, AGREE) || near(at, most, AGREE) {
                return End::Side(usize::from(at > most / 2.0));
            }
            if on.iter().any(|i| *i < net.sides) {
                return End::Inside;
            }
            at_rounds(
                on.iter().filter_map(|i| holes.get(i).copied()),
                &draft.roles,
            )
        });
        let (what, sides) = WAYS[[0, 2][k]];
        draft.roles.entry(size).or_insert(name(what, sides, ends));
    }
}
