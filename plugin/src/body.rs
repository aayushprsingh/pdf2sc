//! The outer body of the part (#301, slice 9): what kind of part it is and how large outside, from the fewest facts. At most three
//! lengths, each from the outermost edge of a view to its other one; no hole, no step and no round corner is needed, and no
//! projection. Each length has its witnesses (body/extent.rs), and each kind of part is a candidate beside the others
//! (body/kinds.rs). A length without a number is measured and marked when the scale is sure, and one that stays open does not take
//! the others with it. Nothing is built from this yet: the builder (build/) goes its own way as before.
//! Provenance: original code. Decision: docs/decisions/301-outline.md.

mod aside;
pub mod axes;
pub mod extent;
pub mod kinds;
mod middle;
pub mod scale;
#[cfg(test)]
mod tests;
mod told;

use crate::build::flat::is_flat;
use crate::build::given::{Turn, sizes_of};
use crate::build::page::{View, bounds, near, views_of};
use crate::build::true_scale::against;
use crate::build::turned::without_marks;
use crate::build::views::Chosen;
use crate::build::{Given, Res};
use crate::file::{File, Unit};
use axes::{Axes, axes, ends};
use extent::{Claim, How, Lines, Number, claim, numbers};
use kinds::{Candidate, Kind, Seen, candidates, chosen, rim};
use scale::{Fit, Misfit, fit};

/// How sure the outer body is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    /// Numbers say each length, and nothing speaks against them.
    Sure,
    /// It has its three lengths, and one or more of them say "check this".
    Marked,
    /// A length is open, or the kind is.
    Asked,
}

/// What kind of part it is, and how large outside.
#[derive(Clone, Debug, PartialEq)]
pub struct Body {
    /// None when no candidate fits the sheet, or two do with different boxes.
    pub kind: Option<Kind>,
    /// The lengths of that kind, or of the candidate that comes nearest. In the order of the axes that the views show; a turned
    /// part has its length first, then its diameter twice.
    pub long: Vec<Claim>,
    /// All kinds side by side, each with what speaks against it.
    pub candidates: Vec<Candidate>,
    /// Why the kind is open, as a sentence without its full stop.
    pub ask: Option<String>,
    pub unit: Unit,
    /// The views that line up with no other one and were set aside (body/aside.rs), by their numbers from 0.
    pub aside: Vec<usize>,
}

impl Body {
    pub fn state(&self) -> State {
        let how = |h: How| self.long.iter().any(|c| c.how == h);
        if self.ask.is_some() || self.long.len() != 3 || how(How::Open) {
            State::Asked
        } else if how(How::Check) || how(How::Measured) || !self.aside.is_empty() {
            State::Marked
        } else {
            State::Sure
        }
    }

    /// The three lengths in mm, when none is open.
    pub fn mm(&self) -> Option<[f64; 3]> {
        match self.long.as_slice() {
            [a, b, c] => Some([a.mm?, b.mm?, c.mm?]),
            _ => None,
        }
    }

    /// What a person has to check or to answer, one sentence for each.
    pub fn says(&self) -> Vec<String> {
        let lengths = self.long.iter().filter(|c| c.how != How::Said);
        let told = lengths.map(|c| format!("{}: {}", c.along, c.says));
        let all = self.ask.iter().cloned().chain(self.asides()).chain(told);
        let mut out: Vec<String> = Vec::new();
        // The diameter of a turned part stands there twice.
        for one in all {
            if !out.contains(&one) {
                out.push(one);
            }
        }
        out
    }
}

/// `across view 1, up and down view 2`: where an axis runs on the sheet.
fn along(ways: &[(usize, usize)]) -> String {
    let one = |(v, k): &(usize, usize)| format!("{} view {}", ["across", "up and down"][*k], v + 1);
    let all: Vec<String> = ways.iter().map(one).collect();
    all.join(", ")
}

/// The scale of each view: its own, or that of a view in line with it when it has no size itself.
fn scales(views: &[View], sizes: &[&Given], axes: &Axes) -> Vec<Option<Fit>> {
    let own: Vec<Option<Fit>> = views.iter().map(|v| fit(v, sizes)).collect();
    // Its own sizes may be too few to prove a scale, and must not say another one.
    let agrees = |i: usize, with: &Fit| {
        let its = own[i].as_ref();
        its.is_none_or(|f| f.against.is_empty() && near(f.by, with.by, 1e-3 * with.by))
    };
    let lent = |i: usize| {
        let shares = |k: &usize| axes.of[*k].iter().any(|a| axes.of[i].contains(a));
        let mut others = (0..views.len()).filter(|k| *k != i).filter(shares);
        let sure = |k: usize| own[k].as_ref().filter(|f| f.sure && agrees(i, f));
        others.find_map(|k| sure(k).map(Fit::lent))
    };
    let is_sure = |i: usize| own[i].as_ref().is_some_and(|f| f.sure);
    (0..views.len())
        .map(|i| lent(i).filter(|_| !is_sure(i)).or_else(|| own[i].clone()))
        .collect()
}

/// The body that these views and sizes show. `sizes`: all that the drawing gives, also those for reference. `thick`: how thick
/// the part is, when the person or a word of the sheet said it.
pub fn of_views(views: &[View], sizes: &[&Given], thick: Option<&Given>, unit: Unit) -> Body {
    let all = of(views, sizes, thick, unit);
    aside::without_lone_views(all, views, sizes, thick, unit)
}

/// The body that all of these views show together.
fn of(views: &[View], sizes: &[&Given], thick: Option<&Given>, unit: Unit) -> Body {
    let axes = axes(views);
    let scales = scales(views, sizes, &axes);
    let mut across = vec![[false; 2]; views.len()];
    let mut claims = Vec::new();
    for axis in 0..axes.count {
        let (mut said, mut drawn): (Vec<Number>, Vec<Lines>) = (Vec::new(), Vec::new());
        // A view with a circle around it is as wide as it is high: what says one of its two lengths says the other.
        let equal = views.iter().zip(&axes.of);
        let equal = equal.filter(|(v, of)| rim(v).is_some() && of.contains(&axis));
        let mut same: Vec<usize> = equal.flat_map(|(_, of)| *of).collect();
        same.push(axis);
        same.sort_unstable();
        same.dedup();
        for (v, k) in same.iter().flat_map(|a| axes.ways(*a)) {
            let its = numbers(&views[v], k, sizes);
            across[v][k] |=
                its.iter().any(|n| n.round) || middle::about_middle(&views[v], k, sizes);
            said.extend(its);
            let [low, high] = ends(&views[v], k);
            let lines = scales[v].as_ref().filter(|f| f.sure);
            let lines = lines.map(|f| f.measure(k, high - low));
            drawn.extend(lines.filter(|l| l[1].is_finite()).map(|[mm, off]| Lines {
                mm,
                off,
                view: v,
            }));
        }
        let mut one = claim(said, &drawn, unit);
        one.along = along(&axes.ways(axis));
        claims.push(one);
    }
    let seen = Seen {
        views,
        axes: &axes,
        claims: &claims,
        across: &across,
        thick,
    };
    let candidates = candidates(&seen);
    let (kind, long, ask) = match chosen(&candidates) {
        kinds::Chosen::One(i) => (Some(candidates[i].kind), candidates[i].long.clone(), None),
        kinds::Chosen::Two(i, k) => {
            let (a, b) = (&candidates[i], &candidates[k]);
            let ask = format!(
                "it can be {}, {}, or {}, {}",
                a.kind.name(),
                a.measures(unit),
                b.kind.name(),
                b.measures(unit)
            );
            (None, a.long.clone(), Some(ask))
        }
        kinds::Chosen::None => {
            let not = |c: &Candidate| format!("not {}: {}", c.kind.name(), c.against.join(", "));
            let all: Vec<String> = candidates.iter().map(not).collect();
            (None, claims.clone(), Some(all.join("; ")))
        }
    };
    Body {
        kind,
        long,
        candidates,
        ask,
        unit,
        aside: Vec::new(),
    }
}

/// The views of the part of this file, all sizes of its sheet, also those for reference, and how thick the person says it is.
fn seen(file: &File) -> Res<(Vec<View>, Vec<Given>, Option<Given>)> {
    let d = &file.drawing;
    let turn = Turn::new(d.turn)?;
    let chosen = Chosen::new(file, &turn)?;
    let all = sizes_of(file, &turn, &chosen.skip, is_flat(file, &chosen.groups))?;
    let page = bounds(&[[0.0, 0.0], turn.at([d.page.width, d.page.height])]);
    let (views, _) = views_of(&chosen.groups, &all.used, page)?;
    let views: Vec<View> = views.into_iter().map(|v| without_marks(v).0).collect();
    let aside = all.aside.into_iter().map(|a| a.0);
    Ok((
        views,
        all.used.into_iter().chain(aside).collect(),
        all.thick,
    ))
}

/// The outer body of the part of this file, from all that stands on its sheet. An error when the sheet has no views or no unit.
pub fn body(file: &File) -> Res<Body> {
    let (views, sizes, thick) = seen(file)?;
    let sizes: Vec<&Given> = sizes.iter().collect();
    let unit = file.drawing.unit.unwrap_or(Unit::Mm);
    Ok(of_views(&views, &sizes, thick.as_ref(), unit))
}

/// The sizes of this file whose lines are not as long as their number says, where the other sizes prove the scale of the sheet:
/// when sizes contradict each other, these are the ones that the drawing itself speaks against. None in a picture, whose lines are
/// only about where they were drawn, and none when a text of the sheet says that nobody shall go by its lines.
pub fn misfits(file: &File) -> Res<Vec<Misfit>> {
    if file.drawing.is_picture() || against(file).is_some() {
        return Ok(Vec::new());
    }
    let (views, sizes, _) = seen(file)?;
    let sizes: Vec<&Given> = sizes.iter().collect();
    Ok(scale::misfits(&views, &sizes))
}
