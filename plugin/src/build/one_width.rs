//! A sheet that draws everything in one width of line (#109): the width does not say what an edge is, but the edges
//! of a view close a shape. An extension line, a leader or a dimension line with its arrows ends at nothing (closed.rs).
//! Provenance: original code; plane geometry.

use super::closed::closed_shapes;
use super::frame::without_frame;
use super::heads;
use super::heaps::{Heap, heaps, line_up};
use super::over::{drawn_for, goes_on};
use super::page::{Arc, Bounds, Group, Line, MOST, P, TOO_MANY, bounds, near};
use super::places::NO_SIZE;
use super::twice::apart;
use super::views::{Chosen, NO_LINE_UP, SMALL_SHAPE};
use super::{Given, Stop};
use crate::file::Kind;

/// The width of the lines that were taken out: narrower than any line of a sheet. So the builder treats them as the thin lines
/// of another sheet. What is inside of a view and belongs to no size is named, and a view among them is a question.
pub const LOOSE: f64 = -1.0;

/// A double frame has so many lines.
const FRAME: usize = 8;

impl Chosen {
    /// A refusal with what the sheet itself has to do with it.
    pub fn question(&self, why: Stop) -> Stop {
        let why = self.with_views(why);
        if self.one_width { told(why) } else { why }
    }
}

/// A refusal because of the views, or of an edge that nothing explains, says what makes them hard to find on such a sheet.
fn told(why: Stop) -> Stop {
    let of_edges = [
        NO_LINE_UP,
        SMALL_SHAPE,
        TOO_MANY,
        "two views on the same side",
        "a shape as wide as the page",
        "a view without a closed outline",
        "lines inside a view that form no closed window",
        "lines inside a view: a pocket, a rib or a step that no outline shows",
        "a round without a size",
        "a corner without a size",
        NO_SIZE,
    ];
    if !of_edges.contains(&why.rule.as_str()) {
        return why;
    }
    // Two thoughts, and the report of the importer has a row for each.
    let equal =
        "all lines of this sheet are equally wide; a line of a size can be taken for an edge";
    let about = if why.about.is_empty() {
        equal.into()
    } else {
        format!("{equal}; {}", why.about)
    };
    Stop { about, ..why }
}

/// Whether all whole lines are equally wide and some of them belong to the sizes. The round line of a marked angle is taken out of
/// them first: it runs from edge to edge. When a line of a size closes no shape, all that closes none is taken out too, and the
/// dashed lines count as thinner than the edges.
pub fn split(groups: &mut Vec<Group>, sizes: &[Given], page: Bounds) -> bool {
    let aside = |g: &Group| is_frame(g, page) || is_far(g, sizes);
    let mut whole = (0..groups.len()).filter(|i| !groups[*i].dash && !aside(&groups[*i]));
    let (Some(edges), None) = (whole.next(), whole.next()) else {
        return false;
    };
    let width = groups[edges].width;
    let of_a_size = |l: &Line| {
        let mut lengths = sizes.iter().filter(|s| s.kind == Kind::Length);
        lengths.any(|s| drawn_for(s, *l))
    };
    let all = &groups[edges];
    let few = all.lines.len() <= MOST && all.arcs.len() <= MOST / 4;
    let of_an_angle =
        |c: &Arc| !c.whole() && sizes.iter().any(|s| s.kind == Kind::Angle && goes_on(s, c));
    let (angles, arcs): (Vec<Arc>, _) = all.arcs.iter().copied().partition(of_an_angle);
    let mut rest = Group {
        lines: all.lines.clone(),
        arcs,
        ..*all
    };
    let heads = heads::take(&mut rest);
    rest.lines = apart(&rest.lines);
    // Too many of them, or too many close to each other.
    let Some(found) = few.then(|| closed_shapes(&[&rest])).flatten() else {
        return all.lines.iter().any(of_a_size);
    };
    let mut taken = found.others;
    if angles.is_empty() && heads.is_empty() && !taken.lines.iter().any(of_a_size) {
        return found.edges.lines.iter().any(of_a_size);
    }
    taken.lines.extend(heads);
    let marks = small_ones(&without_frame(&found.edges, groups, sizes, page).0);
    let (lines, arcs) = (found.edges.lines.into_iter(), found.edges.arcs.into_iter());
    // Each in its order, which gives the holes their numbers.
    let (small_lines, lines): (Vec<Line>, _) = lines.partition(|l| marks.lines.contains(l));
    let (small_arcs, arcs): (Vec<Arc>, _) = arcs.partition(|c| marks.arcs.contains(c));
    taken.lines.extend(small_lines);
    taken.arcs.extend(small_arcs.into_iter().chain(angles));
    taken.width = LOOSE;
    groups[edges].lines = lines;
    groups[edges].arcs = arcs;
    for group in groups.iter_mut().filter(|g| g.dash && g.width == width) {
        group.width = LOOSE;
    }
    groups.push(taken);
    for group in groups {
        for (id, arc) in group.arcs.iter_mut().enumerate() {
            arc.id = id;
        }
    }
    true
}

/// Whether a kind of line draws nothing but the frame of the sheet: a few lines, each along more than half of the page. Programs give the
/// frame a width of its own, also when all else has one.
fn is_frame(group: &Group, page: Bounds) -> bool {
    let long = |(a, b): &Line| {
        (0..2).any(|k| {
            (a[k] - b[k]).abs() > 0.5 * (page[k + 2] - page[k]) && near(a[1 - k], b[1 - k], 0.05)
        })
    };
    let few = (1..=FRAME).contains(&group.lines.len());
    few && group.arcs.is_empty() && group.lines.iter().all(long)
}

/// Whether a kind of line stands beside all that has a size, as a title block does. A view without a size would be no view that the
/// builder can use.
fn is_far(group: &Group, sizes: &[Given]) -> bool {
    let spots: Vec<P> = sizes.iter().flat_map(|s| s.points.clone()).collect();
    if spots.is_empty() || group.lines.is_empty() || !group.arcs.is_empty() {
        return false;
    }
    let all = bounds(&spots);
    let beside =
        |(a, b): &Line| (0..2).any(|k| a[k].max(b[k]) < all[k] || all[k + 2] < a[k].min(b[k]));
    group.lines.iter().all(beside)
}

/// The small closed shapes that are in line with nothing larger, such as the sign of the projection or a letter. They are
/// counted and named.
fn small_ones(part: &Group) -> Group {
    let (large, small): (Vec<Heap>, Vec<Heap>) = heaps(part).into_iter().partition(Heap::is_large);
    let in_line = |h: &Heap| large.iter().any(|l| line_up(&l.bounds, &h.bounds));
    let mut out = Group::default();
    for mut h in small {
        if !large.is_empty() && !in_line(&h) {
            out.lines.append(&mut h.lines);
            out.arcs.append(&mut h.arcs);
        }
    }
    out
}
