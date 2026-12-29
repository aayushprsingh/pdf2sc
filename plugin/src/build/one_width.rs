//! A sheet that draws everything in one width of line (#109): the width does not say what an edge is, but the edges
//! of a view close a shape. An extension line, a leader or a dimension line with its arrows ends at nothing (closed.rs).
//! Provenance: original code; plane geometry.

use super::closed::closed_shapes;
use super::frame::without_frame;
use super::heaps::{Heap, heaps, line_up};
use super::lost::TOO_SMALL;
use super::over::{drawn_for, goes_on};
use super::page::{Arc, Bounds, Group, Line, MOST, TOO_MANY};
use super::places::NO_SIZE;
use super::views::{Chosen, NO_LINE_UP, SMALL_SHAPE};
use super::{Given, Stop};
use crate::file::Kind;

/// The width of the lines that were taken out: narrower than any line of a sheet. So the builder treats them as the thin lines
/// of another sheet. What is inside of a view and belongs to no size is named, and a view among them is a question.
pub const LOOSE: f64 = -1.0;
/// The same for the lines that only their color made thinner than the edges (#188). Each of them that could be an edge is told.
pub const COLORED: f64 = -3.0;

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
        TOO_SMALL,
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

/// Lines that only their color made thinner than the edges (#188) are treated as those that `split` takes out: an edge can have
/// the color of the sizes too, and then a row under "Assumed" says so.
pub fn loosen(groups: &mut [Group]) {
    let whole = groups.iter().filter(|g| !g.dash).map(|g| g.width);
    let widest = whole.fold(0.0, f64::max);
    let is_thinner = |g: &&mut Group| !g.dash && 0.0 < g.width && g.width < widest;
    for group in groups.iter_mut().filter(is_thinner) {
        group.width = COLORED;
    }
}

/// Whether all whole lines are equally wide and some of them belong to the sizes. The round line of a marked angle is taken out of
/// them first: it runs from edge to edge. When a line of a size closes no shape, all that closes none is taken out too, and the
/// dashed lines count as thinner than the edges.
pub fn split(groups: &mut Vec<Group>, sizes: &[Given], page: Bounds) -> bool {
    let mut whole = (0..groups.len()).filter(|i| !groups[*i].dash);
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
    let rest = Group {
        lines: all.lines.clone(),
        arcs,
        ..*all
    };
    // Too many of them, or too many close to each other.
    let Some(found) = few.then(|| closed_shapes(&[&rest])).flatten() else {
        return all.lines.iter().any(of_a_size);
    };
    let mut taken = found.others;
    if angles.is_empty() && !taken.lines.iter().any(of_a_size) {
        return found.edges.lines.iter().any(of_a_size);
    }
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
