//! Slice 5 of the new way, as `main` has it (#301): the views that the plugin's builder finds, as the seam type, and the lines
//! of the page as slices 6 to 8 and 10 take them. The builder finds its views with the help of the sizes of the old reader;
//! a slice of its own, which finds them from the lines alone, takes this file's place later.
//! Provenance: original code; the calls are those of `pdf2sc_plugin::body::seen` and of `build::plan`.

use super::doubt::Doubt;
use super::{Stop, stop};
use pdf2sc_features as shapes;
use pdf2sc_plugin::body::axes::axes;
use pdf2sc_plugin::build::given::{Turn, sizes_of};
use pdf2sc_plugin::build::page::{Group, View, bounds, views_of};
use pdf2sc_plugin::build::turned::without_marks;
use pdf2sc_plugin::build::views::{Chosen, marks};
use pdf2sc_plugin::file::File;
use pdf2sc_reader::sizes::EndMark;
use pdf2sc_sheet::{Area, Claim, Point, Slice, Views};
use pdf2sc_ties as ties;

/// A full line is an edge when it is at least this share of the widest full line in the views (as slice 10 has it).
const THICK: f64 = 0.7;
/// Points: how far outside of the box of its view the end of an edge may lie.
const NEAR: f64 = 0.6;

pub struct Seen {
    /// The views as the builder has them, with their lines.
    pub views: Vec<View>,
    pub groups: Vec<Group>,
    pub claims: Views<Doubt>,
    /// What the builder left out of the views, in words.
    pub left: Vec<String>,
}

fn area(v: &View) -> Area {
    Area::of([v.x0, v.y0, v.x1, v.y1])
}

/// The views of the part of this file, or why there are none.
pub fn seen(file: &File) -> Result<Seen, Stop> {
    let no = |why: pdf2sc_plugin::build::Stop| stop(Slice::Views, &why.rule);
    if file.drawing.turn != 0.0 {
        return Err(stop(Slice::Views, "a page that is turned"));
    }
    let turn = Turn::new(file.drawing.turn).map_err(no)?;
    let chosen = Chosen::new(file, &turn).map_err(no)?;
    let used = sizes_of(file, &turn, &chosen.skip, false).map(|all| all.used);
    let sizes = used.unwrap_or_else(|_| marks(file, &turn));
    let paper = turn.at([file.drawing.page.width, file.drawing.page.height]);
    let (found, _) = views_of(&chosen.groups, &sizes, bounds(&[[0.0, 0.0], paper])).map_err(no)?;
    let views: Vec<View> = found.into_iter().map(|v| without_marks(v).0).collect();
    if views.is_empty() {
        return Err(stop(Slice::Views, "no view was found"));
    }
    let of = axes(&views).of;
    let in_line = |i: usize| {
        let shares = |k: &usize| of[*k].iter().any(|a| of[i].contains(a));
        (0..views.len())
            .filter(|k| *k != i)
            .filter(shares)
            .collect()
    };
    let claims = (0..views.len()).map(|i| {
        Claim::only(pdf2sc_sheet::View {
            area: area(&views[i]),
            part: 0,
            in_line: in_line(i),
        })
    });
    Ok(Seen {
        claims: Views {
            views: claims.collect(),
            fit: vec![
                pdf2sc_sheet::Projection::Third,
                pdf2sc_sheet::Projection::First,
            ],
        },
        left: chosen.told.clone(),
        groups: chosen.groups,
        views,
    })
}

fn inside(areas: &[Area], p: Point) -> bool {
    let holds = |a: &Area| {
        a.left - NEAR <= p[0]
            && p[0] <= a.right + NEAR
            && a.top - NEAR <= p[1]
            && p[1] <= a.bottom + NEAR
    };
    areas.iter().any(holds)
}

/// The lines of the page for slice 10: each with its width and its dashes, as the builder sorted them.
pub fn for_features(groups: &[Group]) -> shapes::Drawn {
    let mut out = shapes::Drawn::default();
    for group in groups {
        let dash = match (group.dash, group.chain) {
            (_, true) => shapes::Dash::Chain,
            (true, _) => shapes::Dash::Dash,
            _ => shapes::Dash::None,
        };
        let width = group.width;
        out.lines
            .extend(group.lines.iter().map(|(a, b)| shapes::Line {
                a: *a,
                b: *b,
                width,
                dash,
            }));
        out.arcs.extend(group.arcs.iter().map(|c| shapes::Arc {
            centre: c.centre,
            radius: c.radius,
            from: c.from.to_degrees(),
            sweep: c.sweep.to_degrees(),
            width,
            dash,
        }));
    }
    out
}

/// The lines of the page for slices 6 to 8: each with the pen that a person would call it by. An edge is a full line of the
/// widest pen. On a sheet with one pen for all, only what lies in a view is an edge.
pub fn for_ties(seen: &Seen, marks: &[EndMark], fills: &[Vec<Point>]) -> ties::Drawn {
    let areas: Vec<Area> = seen.views.iter().map(area).collect();
    let full = || seen.groups.iter().filter(|g| !g.dash && !g.chain);
    let in_views = |g: &&Group| {
        let lines = g
            .lines
            .iter()
            .any(|(a, b)| inside(&areas, *a) && inside(&areas, *b));
        lines || g.arcs.iter().any(|c| inside(&areas, c.centre))
    };
    let widest = full().filter(in_views).map(|g| g.width).fold(0.0, f64::max);
    let one_pen = full().all(|g| g.width >= THICK * widest);
    let mut out = ties::Drawn::default();
    for group in &seen.groups {
        let pen = |is_in: bool| match (group.dash, group.chain) {
            (_, true) => ties::Pen::Chain,
            (true, _) => ties::Pen::Dashed,
            _ if group.width >= THICK * widest && (!one_pen || is_in) => ties::Pen::Thick,
            _ => ties::Pen::Thin,
        };
        out.lines
            .extend(group.lines.iter().map(|(a, b)| ties::Line {
                from: *a,
                to: *b,
                pen: pen(inside(&areas, *a) && inside(&areas, *b)),
            }));
        out.rounds.extend(group.arcs.iter().map(|c| ties::Round {
            middle: c.centre,
            radius: c.radius,
            pen: pen(inside(&areas, c.centre)),
            whole: c.whole(),
        }));
    }
    // An arrow as the reader found it, drawn again as the slim triangle that it is; a slash as its stroke.
    for mark in marks {
        let (tip, way, long) = (mark.tip, mark.way, mark.long.max(1.5));
        let at = |along: f64, across: f64| {
            [
                tip[0] + way[0] * along - way[1] * across,
                tip[1] + way[1] * along + way[0] * across,
            ]
        };
        out.shapes.push(if mark.slash {
            ties::Shape {
                points: vec![at(-long / 2.0, 0.0), at(long / 2.0, 0.0)],
                closed: false,
                filled: false,
            }
        } else {
            ties::Shape {
                points: vec![tip, at(-long, 0.2 * long), at(-long, -0.2 * long)],
                closed: true,
                filled: true,
            }
        });
    }
    // A dot at the end of a line is a small filled round, with more corners than an arrow has.
    let dots = fills.iter().filter(|f| f.len() >= 6);
    out.shapes.extend(dots.map(|f| ties::Shape {
        points: f.clone(),
        closed: true,
        filled: true,
    }));
    out
}
