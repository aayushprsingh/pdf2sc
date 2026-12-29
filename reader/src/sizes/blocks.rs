//! The parts of a sheet that hold no sizes: the title block, the tables, and what lies at the edge.
//! Provenance: port of `sheetOf` in `web/page/read-sheet.js`, of this repository.

use super::areas::turned;
use super::balloons::Balloons;
use super::geometry::{Area, box_of, grown, holds};
use super::grids::{grids, rim_of};
use super::ground::Ground;
use super::phrases::is_title;
use super::run::Run;
use crate::shapes::Point;

pub struct Parts {
    title: Vec<Area>,
    flats: Vec<Area>,
    pub tables: Vec<Area>,
    pub rim: Option<Area>,
    all: Area,
    pub size: [f64; 2],
}

impl Parts {
    /// A block with steps: what has no line of the block above it stands in the free corner beside it.
    pub fn in_title(&self, at: Point) -> bool {
        self.title.iter().any(|b| holds(*b, at, 1.0))
            && (self.flats.is_empty()
                || self
                    .flats
                    .iter()
                    .any(|f| f[0] - 1.0 < at[0] && f[2] + 1.0 > at[0] && f[1] < at[1] + 1.0))
    }

    pub fn at_edge(&self, at: Point) -> bool {
        match self.rim {
            Some(rim) => !holds(rim, at, -0.2),
            None => !holds(self.all, at, -0.035 * self.size[0].min(self.size[1])),
        }
    }
}

fn joined(list: &[Area]) -> Area {
    let ends = |b: &Area| [[b[0], b[1]], [b[2], b[3]]];
    box_of(&list.iter().flat_map(ends).collect::<Vec<_>>())
}

/// The tables among the groups that look like one. A group with circled numbers and the arrows of a dimension in it is a view:
/// there the circles and their leaders are left out, and it is a table only where it still looks like one. A table has no
/// arrows, and its circled numbers count like its other texts.
fn no_views(
    looks: Vec<Area>,
    lines: &[[Point; 2]],
    words: &[Point],
    [circled, tips]: [&[Point]; 2],
    size: [f64; 2],
) -> Vec<Area> {
    let inside = |b: Area, list: &[Point]| list.iter().filter(|p| holds(b, **p, 1.0)).count();
    let (views, mut tables): (Vec<Area>, Vec<Area>) = looks
        .into_iter()
        .partition(|b| inside(*b, circled) > 0 && inside(*b, tips) >= 2);
    if views.is_empty() {
        return tables;
    }
    for g in grids(lines, size) {
        let [x0, y0, x1, y1] = g.area;
        let within = |v: &Area| holds(*v, [x0, y0], 1.0) && holds(*v, [x1, y1], 1.0);
        if g.rows >= 4 && g.posts >= 3 && inside(g.area, words) >= 6 && views.iter().any(within) {
            tables.push(g.area);
        }
    }
    tables
}

/// `tips`: of the arrows of the page.
pub fn parts(
    runs: &[Run],
    ground: &Ground,
    turn: [f64; 2],
    balloons: &Balloons,
    tips: &[Point],
) -> Parts {
    let up = |p: Point| turned(turn, p);
    let (w, h) = (ground.width, ground.height);
    let all = box_of(&[[0.0, 0.0], [w, 0.0], [w, h], [0.0, h]].map(up));
    let size = [all[2] - all[0], all[3] - all[1]];
    let words: Vec<(&Run, Point, bool)> = runs
        .iter()
        .map(|r| (r, up(r.middle()), is_title(&r.text)))
        .collect();
    let lines: Vec<[Point; 2]> = ground.lines.iter().map(|l| l.ends.map(up)).collect();
    let rim = rim_of(&lines, all, size);
    // The pieces of the sheet's frame touch the title block, and would make one group of both.
    let rimmed = |[a, b]: &[Point; 2]| {
        [0, 1].into_iter().any(|i| {
            let edge = 0.06 * size[i];
            (a[i] - b[i]).abs() < 0.4 && (a[i] < all[i] + edge || a[i] > all[i + 2] - edge)
        })
    };
    let bare = lines.iter().enumerate();
    let bare = bare.filter(|(i, l)| !rimmed(l) && !balloons.lines.contains(i));
    let bare: Vec<[Point; 2]> = bare.map(|(_, l)| *l).collect();
    let free: Vec<[Point; 2]> = lines.into_iter().filter(|l| !rimmed(l)).collect();
    let (mut title, mut tables, mut flats) = (Vec::new(), Vec::new(), Vec::new());
    for g in grids(&free, size) {
        let b = g.area;
        if (b[2] - b[0]) * (b[3] - b[1]) > 0.45 * size[0] * size[1] {
            continue;
        }
        let inside: Vec<_> = words.iter().filter(|x| holds(b, x.1, 1.0)).collect();
        if inside.iter().filter(|x| x.2).count() >= 2 {
            title.push(b);
            flats.extend(g.flats);
        } else if g.rows >= 4 && g.posts >= 3 && inside.len() >= 6 {
            tables.push(b);
        }
    }
    let of = |circled: bool| -> Vec<Point> {
        let all = words.iter().enumerate();
        all.filter(|(i, _)| balloons.runs.contains(i) == circled)
            .map(|(_, x)| x.1)
            .collect()
    };
    let tips: Vec<Point> = tips.iter().map(|p| up(*p)).collect();
    let tables = no_views(tables, &bare, &of(false), [&of(true), &tips], size);
    // What lies between a title block and the sheet's frame belongs to it.
    for b in &mut title {
        for i in 0..4 {
            if let Some(rim) = rim.filter(|rim| (b[i] - rim[i]).abs() < 0.07 * size[i % 2]) {
                b[i] = if i < 2 {
                    b[i].min(rim[i])
                } else {
                    b[i].max(rim[i])
                };
            }
        }
    }
    // A title block can be made of pieces that do not touch.
    let is_low = |b: &&Area| b[3] > all[1] + 0.72 * size[1];
    let low: Vec<Area> = title.iter().filter(is_low).copied().collect();
    if low.len() > 1 {
        title.push(joined(&low));
    }
    if title.is_empty() {
        // No lines around it: the words themselves, when enough of them stand together in a lower corner.
        let near = words
            .iter()
            .filter(|x| x.2 && x.1[1] > all[1] + 0.7 * size[1]);
        let near: Vec<&Run> = near.map(|x| x.0).collect();
        if near.len() >= 3 {
            let corners: Vec<Point> = near.iter().flat_map(|r| r.corners(0.0).map(up)).collect();
            title.push(grown(box_of(&corners), 6.0));
        }
    }
    Parts {
        title,
        flats,
        tables,
        rim,
        all,
        size,
    }
}
