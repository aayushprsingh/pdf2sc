//! What is drawn on a page that a number can stand at: dimension lines, circles, leaders and angles.
//! Provenance: port of a part of `readPage` in `web/page/read.js`, of this repository.

use super::angles::fans_of;
use super::areas::Sheet;
use super::arrows::Arrows;
use super::geometry::middle;
use super::ground::Ground;
use super::join::{Drawn, Leader};
use super::leaders::{circle_at, circles_of, leaders_of};
use super::none;
use super::pairs::pairs_of;
use super::run::Run;
use crate::shapes::distance;
use std::collections::HashSet;

pub fn drawn_of(ground: &Ground, arrows: Arrows, runs: &[Run], sheet: &Sheet) -> Drawn {
    let mut found = pairs_of(ground, &arrows, runs);
    none::no_places(&mut found, sheet);
    let circles = circles_of(ground, &HashSet::new());
    for d in &mut found.pairs {
        let centre = middle(d.p, d.q);
        d.circle = circles.iter().position(|c| {
            c.sweep > 1.0
                && (c.radius - d.long / 2.0).abs() < 0.4
                && distance(c.centre, centre) < 0.4
        });
    }
    let mut all = Vec::new();
    for arrow in found.left {
        let a = &arrows.all[arrow];
        if let Some(circle) = circle_at(ground, a, &circles) {
            let paths = leaders_of(ground, &arrows.ends, a).into_iter();
            all.extend(paths.map(|path| Leader {
                arrow,
                path,
                circle,
            }));
        }
    }
    Drawn {
        fans: fans_of(ground, &arrows),
        arrows,
        pairs: found.pairs,
        open: found.open,
        leaders: all,
        circles,
    }
}
