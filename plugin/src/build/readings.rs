//! Which shapes on the sheet are the views of the part, when all of them together are not (#301): each front view with what lines up with
//! it is one way to read the sheet. What it leaves out has to be explained: by a scale of its own, as a detail has, or because no
//! size stands at it. Each way goes through all rules of the builder, and nothing is taken in silence.
//! Provenance: original code; plane geometry, and what every book of drawing says about views: those of one part stand in line and in
//! one scale, and a detail does neither.

use super::detail::{Place, place_of};
use super::frame::place;
use super::given::Turn;
use super::heaps::{Heap, line_up};
use super::page::{Bounds, P, circle, dist, near};
use super::pictures::{pictures, specks};
use super::views::{Chosen, belong, marks, owners};
use super::zigzag::whole;
use super::{Given, Res};
use crate::file::{File, Kind};
use std::collections::BTreeSet;

/// More shapes than this are no views, but pieces of something.
const SHAPES: usize = 12;
/// More ways than this are not tried.
const WAYS: usize = 3;
/// Two scales are one when they differ by no more than this share.
const SAME: f64 = 0.02;
/// Points: how exactly the length of a dimension line says a scale.
const EXACT: f64 = 0.7;

/// One way to read the sheet.
pub struct Reading {
    /// With the views that are taken, and the sizes of a detail where they belong.
    pub file: File,
    /// What was left out, and why, as sentences without a point.
    pub told: Vec<String>,
    /// The sizes that stand at a detail, by their numbers, and were put to the view that it enlarges.
    pub moved: Vec<usize>,
    /// The part is drawn broken, and was put together (zigzag.rs).
    pub is_broken: bool,
    /// The enlarged views themselves.
    enlarged: Vec<usize>,
}

/// A view that fits in no way to read the sheet.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Misfit {
    /// Which one, by its place on the sheet, and why.
    pub text: String,
    /// It has sizes in the scale of the others and is as long as none of them: it can be of another part.
    pub of_another: bool,
}

impl Misfit {
    fn new(text: String, of_another: bool) -> Self {
        Misfit { text, of_another }
    }
}

/// What the ways are made from.
struct Sheet<'a> {
    file: &'a File,
    turn: Turn,
    chosen: Chosen,
    /// Each size with the only shape that it can belong to.
    sizes: Vec<(Given, usize)>,
}

/// The value of a size for each point of its length on the page.
fn scale_of(file: &File, s: &Given) -> Option<(f64, f64)> {
    let long = match (s.kind, s.points.as_slice()) {
        (Kind::Length, &[p, q]) => dist(p, q),
        (Kind::Diameter, all) => 2.0 * circle(all)?.1,
        (Kind::Radius, all) => circle(all)?.1,
        _ => return None,
    };
    let value = file.dimensions[s.size].value?;
    (long > 2.0).then_some((value / long, long))
}

/// "in the upper right". How large it is would be said in the scale of the sheet, and it may have another one.
fn where_is(b: Bounds, page: Bounds) -> String {
    let all = place(b, page);
    all.split(',').next().unwrap_or(&all).to_string()
}

/// The side of the front view that a view stands on.
fn side(front: &Bounds, b: &Bounds) -> usize {
    if b[2] <= front[0] {
        0
    } else if b[0] >= front[2] {
        1
    } else if b[3] <= front[1] {
        2
    } else {
        3
    }
}

/// Whether two views stand out of line, but have a side as long: then they can be of one part, and one was moved.
fn may_be_moved(a: &Heap, b: &Heap) -> bool {
    let long = |h: &Heap, k: usize| h.bounds[k + 2] - h.bounds[k];
    !line_up(&a.bounds, &b.bounds) && (0..2).any(|k| near(long(a, k), long(b, k), 1.0))
}

impl<'a> Sheet<'a> {
    fn new(file: &'a File) -> Res<Self> {
        let turn = Turn::new(file.drawing.turn)?;
        let chosen = Chosen::new(file, &turn)?;
        let own = |s: Given| match owners(&s, &chosen.shapes).as_slice() {
            &[one] => Some((s, one)),
            _ => None,
        };
        let sizes = marks(file, &turn).into_iter().filter_map(own).collect();
        Ok(Sheet {
            file,
            turn,
            chosen,
            sizes,
        })
    }

    fn shapes(&self) -> &[Heap] {
        &self.chosen.shapes
    }

    /// The shapes that are neither a picture of the part nor a speck. The builder has left those out already, and says so.
    fn views(&self) -> Vec<usize> {
        let sizes = marks(self.file, &self.turn);
        let gone = [
            pictures(self.shapes(), &sizes),
            specks(self.shapes(), &sizes),
        ]
        .concat();
        let all = 0..self.shapes().len();
        all.filter(|i| !gone.contains(i)).collect()
    }

    fn at(&self, i: usize) -> String {
        where_is(self.shapes()[i].bounds, self.chosen.page)
    }

    /// Whether a size with a number stands at a shape.
    fn has_size(&self, i: usize) -> bool {
        let is = |(s, of): &(Given, usize)| *of == i && s.kind != Kind::Note;
        self.sizes.iter().any(is)
    }

    /// Whether a size with a number can belong to a shape, and to another one too.
    fn may_have_size(&self, i: usize) -> bool {
        let mut all = marks(self.file, &self.turn).into_iter();
        all.any(|s| s.kind != Kind::Note && owners(&s, self.shapes()).contains(&i))
    }

    /// The scale that the sizes at these shapes agree about. None when there are none, or when they do not agree.
    fn scale(&self, of: &[usize]) -> Option<f64> {
        let mine = self.sizes.iter().filter(|(_, i)| of.contains(i));
        let all: Vec<(f64, f64)> = mine.filter_map(|(s, _)| scale_of(self.file, s)).collect();
        let best = all.iter().max_by(|a, b| a.1.total_cmp(&b.1))?.0;
        let agree = |(scale, long): &&(f64, f64)| near(scale / best, 1.0, SAME + EXACT / long);
        // One size that is drawn otherwise says nothing against the others.
        (2 * all.iter().filter(agree).count() > all.len()).then_some(best)
    }

    /// Each front view with what stands in line with it, one view on each side: the nearest. Those with more sizes come first.
    fn ways(&self) -> Vec<Vec<usize>> {
        let all = self.views();
        let mut out: Vec<Vec<usize>> = Vec::new();
        for &front in &all {
            let its = &self.shapes()[front];
            let mut beside: [Option<(f64, usize)>; 4] = [None; 4];
            for &i in all.iter().filter(|i| **i != front) {
                let other = &self.shapes()[i];
                // One in line by chance has another scale.
                let scales = [self.scale(&[front]), self.scale(&[i])];
                let same = !matches!(scales, [Some(a), Some(b)] if !near(a / b, 1.0, 2.0 * SAME));
                if belong(its, other) && same {
                    let far = super::views::gap(&its.bounds, &other.bounds);
                    let on = &mut beside[side(&its.bounds, &other.bounds)];
                    if on.is_none_or(|(d, _)| far < d) {
                        *on = Some((far, i));
                    }
                }
            }
            let mut way: Vec<usize> = beside.iter().flatten().map(|b| b.1).collect();
            way.push(front);
            way.sort_unstable();
            out.push(way);
        }
        let within = |a: &Vec<usize>, b: &Vec<usize>| a.iter().all(|i| b.contains(i));
        let whole = out.clone();
        out.retain(|a| !whole.iter().any(|b| b.len() > a.len() && within(a, b)));
        let sizes = |way: &Vec<usize>| self.sizes.iter().filter(|(_, i)| way.contains(i)).count();
        out.sort_by_key(|way| (std::cmp::Reverse((sizes(way), way.len())), way.clone()));
        out.dedup();
        // All together are no other way.
        out.retain(|way| way.len() < all.len() && sizes(way) > 0);
        out
    }

    /// Where a shape in another scale belongs on the views, and on which of them it lies best.
    fn enlarged(&self, i: usize, way: &[usize], scale: f64) -> Option<(Place, usize, f64)> {
        let by = self.scale(&[i])? / scale;
        if near(by, 1.0, SAME) {
            return None;
        }
        let found = way.iter().filter_map(|v| {
            let (place, share) = place_of(&self.shapes()[i], by, &self.shapes()[*v])?;
            Some((place, *v, share))
        });
        found.max_by(|a, b| a.2.total_cmp(&b.2))
    }

    /// Why this shape can not be left out: it says something about the part that the others do not have.
    fn against(&self, i: usize, way: &[usize], scale: Option<f64>) -> Option<Misfit> {
        let at = self.at(i);
        let its = &self.shapes()[i];
        // It is a view of this part, however its sizes disagree: one of them is wrong, or read wrong.
        if way.iter().any(|v| belong(&self.shapes()[*v], its)) {
            let text =
                format!("the view {at} lines up with another one, and its sizes do not fit it");
            return Some(Misfit::new(text, false));
        }
        let own = self.scale(&[i]);
        // Those of a second part line up with each other, and nobody but the person chooses between two parts, whatever their scales.
        let mut others = self.views().into_iter();
        let has_own = others.any(|k| {
            let same = match (own, self.scale(&[k])) {
                (Some(a), Some(b)) => near(a / b, 1.0, 2.0 * SAME),
                _ => true,
            };
            k != i && !way.contains(&k) && same && belong(&self.shapes()[k], its)
        });
        if !has_own && way.iter().any(|v| may_be_moved(&self.shapes()[*v], its)) {
            let text = format!(
                "the view {at} is as wide or as high as another one and stands out of line with it"
            );
            return Some(Misfit::new(text, false));
        }
        let is_other = matches!((own, scale), (Some(a), Some(b)) if !near(a / b, 1.0, SAME));
        (self.has_size(i) && (has_own || !is_other)).then(|| {
            let text =
                format!("the view {at} has sizes of its own and lines up with none of the others");
            Misfit::new(text, true)
        })
    }

    fn reading(&self, way: &[usize]) -> Result<Reading, Misfit> {
        let scale = self.scale(way);
        let mut out = Reading {
            file: self.file.clone(),
            told: Vec::new(),
            moved: Vec::new(),
            is_broken: false,
            enlarged: Vec::new(),
        };
        for i in self.views().into_iter().filter(|i| !way.contains(i)) {
            if let Some(why) = self.against(i, way, scale) {
                return Err(why);
            }
            let at = self.at(i);
            if !self.has_size(i) {
                out.told.push(if self.may_have_size(i) {
                    format!(
                        "The shape {at} is no view of the part: its size may belong to another shape too, and it lines up with no view that was taken"
                    )
                } else {
                    format!(
                        "The shape {at} is no view of the part: no size stands at it, and it lines up with none"
                    )
                });
                continue;
            }
            match scale.and_then(|scale| self.enlarged(i, way, scale)) {
                Some((place, on, _)) => {
                    let mine = self.sizes.iter().filter(|(_, of)| *of == i);
                    let mine: Vec<usize> = mine.map(|(s, _)| s.size).collect();
                    for n in &mine {
                        for p in &mut out.file.dimensions[*n].points {
                            *p = self.back(*p, place.at(self.turn.at(*p)));
                        }
                    }
                    out.told.push(format!(
                        "The view {at} shows a piece of the view {} {} times as large. Its sizes were put there",
                        self.at(on),
                        crate::measure::tidy(1.0 / place.by, 1),
                    ));
                    out.moved.extend(mine);
                    out.enlarged.push(i);
                }
                None => out.told.push(format!(
                    "The view {at} is drawn in another scale. It was left out, with its sizes"
                )),
            }
        }
        out.file.picked = way.iter().map(|i| i + 1).collect();
        if out.moved.is_empty() || self.is_numbered_alike(&out.file) {
            Ok(out)
        } else {
            let text = "the sizes of an enlarged view change which lines are edges";
            Err(Misfit::new(text.into(), false))
        }
    }

    /// A place `p` of the file that goes to the place `to` of the page as it is turned.
    fn back(&self, p: P, to: P) -> P {
        let from = self.turn.at(p);
        let by = self.turn.back([to[0] - from[0], to[1] - from[1]]);
        [p[0] + by[0], p[1] + by[1]]
    }

    /// The sizes help to say which lines are edges. When they have moved, each view still has to have its number.
    fn is_numbered_alike(&self, file: &File) -> bool {
        let mut all = file.clone();
        all.picked.clear();
        let same = |a: &Heap, b: &Heap| (0..4).all(|k| near(a.bounds[k], b.bounds[k], 0.1));
        Sheet::new(&all).is_ok_and(|other| {
            let (a, b) = (self.shapes(), other.shapes());
            a.len() == b.len() && a.iter().zip(b).all(|(a, b)| same(a, b))
        })
    }
}

/// The ways to read a sheet whose shapes are not all views of one part, the likeliest first; and which view fits in none of them, in
/// words. Nobody has chosen views yet, and a picture has no lines to go by.
pub fn readings(file: &File) -> (Vec<Reading>, Vec<Misfit>) {
    let (mut all, mut against) = (Vec::<Reading>::new(), BTreeSet::new());
    let is_open = file.picked.is_empty() && file.plate.is_none() && !file.drawing.is_picture();
    let Some(sheet) = is_open.then(|| Sheet::new(file).ok()).flatten() else {
        return (all, Vec::new());
    };
    if let Some((file, told)) = whole(file) {
        all.push(Reading {
            file,
            told: vec![told],
            moved: Vec::new(),
            is_broken: true,
            enlarged: Vec::new(),
        });
        // The other ways would take one of the pieces for the part.
        return (all, Vec::new());
    }
    if !(2..=SHAPES).contains(&sheet.shapes().len()) {
        return (all, Vec::new());
    }
    for way in sheet.ways().iter().take(WAYS) {
        // What enlarges a piece of the part is not the part.
        let is_piece = |one: &Reading| way.iter().all(|i| one.enlarged.contains(i));
        if all.iter().any(is_piece) {
            continue;
        }
        match sheet.reading(way) {
            Ok(one) => all.push(one),
            Err(why) => {
                against.insert(why);
            }
        }
    }
    (all, against.into_iter().collect())
}
