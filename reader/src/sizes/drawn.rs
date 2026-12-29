//! Are the letters of a page drawn as lines? Some programs write the numbers as strokes or as filled shapes, and only a few words
//! as text. What looks like a row of letters: small groups of strokes of one height, close beside each other.
//! Provenance: port of `web/page/read-drawn.js`, of this repository.

use super::geometry::{Area, around, box_of, middle};
use super::ground::Ground;
use super::near::{Near, Work};
use crate::Page;
use crate::shapes::{Point, distance};
use std::collections::{BTreeMap, HashMap, HashSet};

/// Points: so high can a letter be.
pub(super) const LOW: f64 = 3.0;
pub(super) const HIGH: f64 = 30.0;
/// Letters: a scale bar or a logo has fewer.
const ENOUGH: usize = 8;
/// Strokes that are looked at.
const MOST: usize = 40_000;
/// Groups so close to one that it is no letter: hatching, a picture made of strokes.
pub(super) const CROWD: usize = 24;

struct Stroke {
    ends: Vec<Point>,
    area: Area,
    /// One for a straight line. A round or a shape can be a letter by itself.
    count: usize,
    /// An arc through many places ends a little beside the last one.
    fitted: bool,
}

fn strokes(ground: &Ground, page: &Page) -> Vec<Stroke> {
    let is_small = |b: &Area| b[2] - b[0] <= HIGH && b[3] - b[1] <= HIGH;
    let fills = ground.fills.iter().filter(|f| f.len() > 4);
    let fills = fills.map(|f| (f.clone(), box_of(f), f.len(), false));
    let blots = page.blots.iter().map(|b| (Vec::new(), *b, 2, false));
    let arcs = ground.arcs.iter().filter(|a| a.radius <= HIGH);
    let arcs = arcs.map(|a| (a.ends.to_vec(), box_of(&a.points(12)), 2, true));
    let lines = ground.lines.iter();
    let lines = lines.map(|l| (l.ends.to_vec(), box_of(&l.ends), 1, false));
    let all = fills.chain(blots).chain(arcs).chain(lines);
    let all = all.filter(|(_, area, ..)| is_small(area)).take(MOST);
    all.map(|(ends, area, count, fitted)| Stroke {
        ends,
        area,
        count,
        fitted,
    })
    .collect()
}

fn root(parent: &mut [usize], i: usize) -> usize {
    let mut k = i;
    while parent[k] != k {
        parent[k] = parent[parent[k]];
        k = parent[k];
    }
    k
}

/// Strokes whose ends or corners meet, in one box.
pub(super) struct Group {
    pub area: Area,
    pub strokes: usize,
}

pub(super) fn groups_of(page: &Page) -> Vec<Group> {
    groups(&strokes(&Ground::new(page), page))
}

/// Slanted letters that stand close are not one group.
fn groups(small: &[Stroke]) -> Vec<Group> {
    let mut parent: Vec<usize> = (0..small.len()).collect();
    let mut at: HashMap<(i64, i64), usize> = HashMap::new();
    for (i, s) in small.iter().enumerate() {
        for p in &s.ends {
            let [u, v] = p.map(|n| if s.fitted { 5.0 * n } else { 5.0 * n + 0.5 }.floor() as i64);
            let more = i64::from(s.fitted);
            for key in (u..=u + more).flat_map(|u| (v..=v + more).map(move |v| (u, v))) {
                if let Some(other) = at.get(&key) {
                    let (a, b) = (root(&mut parent, i), root(&mut parent, *other));
                    parent[a] = b;
                } else {
                    at.insert(key, i);
                }
            }
        }
    }
    let mut out: BTreeMap<usize, Group> = BTreeMap::new();
    for (i, s) in small.iter().enumerate() {
        let b = s.area;
        let its = out.entry(root(&mut parent, i)).or_insert(Group {
            area: b,
            strokes: 0,
        });
        its.strokes += s.count;
        let a = its.area;
        its.area = box_of(&[[a[0], a[1]], [a[2], a[3]], [b[0], b[1]], [b[2], b[3]]]);
    }
    out.into_values().collect()
}

/// Do enough letters stand in rows of such groups, in any direction? What is one: beside two of them, at the same step, stands a
/// third one.
pub fn letters_drawn(page: &Page) -> bool {
    let size = |b: &Area| (b[2] - b[0]).max(b[3] - b[1]);
    let all = groups_of(page).into_iter().map(|g| g.area);
    let all = all.filter(|b| (LOW..=HIGH).contains(&size(b)));
    let mut all: Vec<(Point, f64)> = all
        .map(|b| (middle([b[0], b[1]], [b[2], b[3]]), size(&b)))
        .collect();
    all.sort_by(|a, b| {
        let [x, y] = [0, 1].map(|k| a.0[k].total_cmp(&b.0[k]));
        x.then(y).then(a.1.total_cmp(&b.1))
    });
    let work = Work::default();
    let mut near: Near<usize> = Near::new(&work);
    for (i, (at, _)) in all.iter().enumerate() {
        near.at(i, *at);
    }
    let like = |a: usize, b: usize| {
        let [a_, b_] = [all[a].1, all[b].1];
        a != b && a_.min(b_) > 0.65 * a_.max(b_)
    };
    let mut seen: HashSet<usize> = HashSet::new();
    for (a, (at, size)) in all.iter().enumerate() {
        let beside = near.within(around(*at, 1.3 * size));
        if beside.len() > CROWD {
            continue;
        }
        for b in beside {
            let to = all[b].0;
            if !like(a, b) || distance(*at, to) < 0.35 * size {
                continue;
            }
            let next = [0, 1].map(|k| 2.0 * to[k] - at[k]);
            let third = near.within(around(next, 0.5 * size));
            if let Some(c) = third.into_iter().find(|c| *c != a && like(*c, b)) {
                seen.extend([a, b, c]);
            }
        }
        if seen.len() >= ENOUGH {
            return true;
        }
    }
    false
}
