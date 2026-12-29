//! The length as a witness: distance on the paper times the scale is the number. The scale is the one on which most sizes agree, or
//! the one of the title block; a detail can have its own. A sheet that is not to scale is noticed, and then no length speaks.
//! Provenance: original code.

use super::super::pattern::patterns;
use super::super::said::scale_of;
use super::super::{Sizes, Unit};
use super::stand::{FAR, Stand};
use super::{By, Claim, Length, Sort, Span};
use crate::Page;

/// Of a length: a CAD program draws exactly. And points: a tip can stand a little beside its line.
const TIGHT: f64 = 0.006;
const SLIP: f64 = 0.7;
/// Degrees.
const TURN: f64 = 0.7;

patterns! {
    UNTRUE = any_case(r"\b(?:NTS|N\.T\.S|NOT TO SCALE|DO NOT MEASURE|SCALE ?:? ?NONE)\b");
}

pub struct Measure {
    pub scale: Option<(f64, By)>,
    pub details: Vec<f64>,
    pub not_to_scale: bool,
    /// The scale of each view that has its own.
    own: Vec<(usize, f64)>,
}

/// A number at a place with the true length of a point that it says there.
struct Vote {
    claim: usize,
    span: usize,
    ratio: f64,
    long: f64,
    weight: f64,
}

fn agrees(ratio: f64, scale: f64, long: f64) -> bool {
    (ratio / scale - 1.0).abs() < TIGHT + SLIP / long
}

/// The scale with the most weight behind it: each number counts once.
fn most(votes: &[Vote], said: Option<f64>) -> Option<(f64, Vec<usize>)> {
    let mut best: Option<(f64, f64, Vec<usize>)> = None;
    for v in votes {
        let mut by: Vec<(usize, f64)> = Vec::new();
        let (mut sum, mut of) = (0.0, 0.0);
        for o in votes
            .iter()
            .filter(|o| agrees(o.ratio, v.ratio, o.long.min(v.long)))
        {
            match by.iter_mut().find(|b| b.0 == o.claim) {
                Some(b) => b.1 = b.1.max(o.weight),
                None => by.push((o.claim, o.weight)),
            }
            // The longer line says it more exactly.
            sum += o.ratio * o.long * o.weight;
            of += o.long * o.weight;
        }
        let weight: f64 = by.iter().map(|b| b.1).sum::<f64>()
            + if said.is_some_and(|s| agrees(s, v.ratio, v.long)) {
                0.6
            } else {
                0.0
            };
        if best.as_ref().is_none_or(|b| weight > b.0 + 1e-9) {
            best = Some((weight, sum / of, by.into_iter().map(|b| b.0).collect()));
        }
    }
    best.map(|(_, scale, by)| (scale, by))
}

fn votes(claims: &[Claim], spans: &[Span], stands: &[Vec<Stand>]) -> Vec<Vote> {
    let mut out = Vec::new();
    for (n, c) in claims.iter().enumerate().filter(|(_, c)| c.sort.is_drawn()) {
        for s in stands[n].iter().filter(|s| s.cost < FAR) {
            let Some(long) = spans[s.span].long(c.sort).filter(|l| *l > 1.0) else {
                continue;
            };
            for value in c.values.iter().filter(|v| **v > 0.0) {
                out.push(Vote {
                    claim: n,
                    span: s.span,
                    ratio: value / long,
                    long,
                    weight: (FAR + 0.1 - s.cost) * (long / 15.0).min(1.0),
                });
            }
        }
    }
    out
}

/// Do these numbers say more than one length? The same number at two equal places is one witness.
fn differ(claims: &[Claim], by: &[usize]) -> bool {
    let first = by.first().and_then(|n| claims[*n].values.first());
    by.iter().any(|n| claims[*n].values.first() != first)
}

fn is_untrue(
    page: &Page,
    sizes: &Sizes,
    claims: &[Claim],
    stands: &[Vec<Stand>],
    fits: &dyn Fn(usize, usize) -> bool,
) -> bool {
    if page.texts.iter().any(|t| UNTRUE.is(&t.text))
        || sizes.left.iter().any(|l| UNTRUE.is(&l.text))
    {
        return true;
    }
    // Those that stand clearly at one place, whatever its length is.
    let clear = (0..claims.len()).filter_map(|n| {
        let [first, rest @ ..] = &stands[n][..] else {
            return None;
        };
        let alone = rest.first().is_none_or(|o| o.cost > first.cost + 0.4);
        let is_clear = claims[n].sort == Sort::Length && claims[n].is_read;
        (is_clear && first.cost < 0.5 && alone).then(|| fits(n, first.span))
    });
    let clear: Vec<bool> = clear.collect();
    let fit = clear.iter().filter(|f| **f).count();
    clear.len() >= 4 && 5 * fit < 2 * clear.len()
}

/// `stands`: where the numbers stand by the paper alone.
pub fn measure(
    page: &Page,
    sizes: &Sizes,
    claims: &[Claim],
    spans: &[Span],
    stands: &[Vec<Stand>],
) -> Measure {
    let votes = votes(claims, spans, stands);
    let title = sizes.scale.per_words.or_else(|| {
        // The unit is not known: the title block still allows only two scales.
        let said = scale_of(sizes.scale.said.as_deref()?)?;
        let by = |u: Unit| if u == Unit::Inch { 1.0 } else { 25.4 } / 72.0 * said.to / said.of;
        let near = |s: &f64| votes.iter().filter(|v| agrees(v.ratio, *s, v.long)).count();
        [by(Unit::Mm), by(Unit::Inch)]
            .into_iter()
            .filter(|s| near(s) > 0)
            .max_by_key(near)
    });
    let found = most(&votes, title);
    let scale = match (found, title) {
        (Some((s, by)), _) if by.len() >= 2 && differ(claims, &by) => Some((s, By::Sizes)),
        (Some((s, by)), Some(t)) if !by.is_empty() && agrees(s, t, 100.0) => Some((t, By::Title)),
        // Two equal sizes, or one: the title block has to agree.
        (_, Some(t)) if votes.iter().any(|v| agrees(v.ratio, t, v.long)) => Some((t, By::Title)),
        _ => None,
    };
    let mut out = Measure {
        scale,
        details: Vec::new(),
        not_to_scale: false,
        own: Vec::new(),
    };
    if let Some((main, _)) = scale {
        out.own = details(page, sizes, claims, spans, &votes, main);
    }
    out.details = out.own.iter().map(|o| o.1).collect();
    let fits = |n: usize, s: usize| out.says(&claims[n], &spans[s]).0 == Length::Fits;
    out.not_to_scale = is_untrue(page, sizes, claims, stands, &fits);
    if out.not_to_scale {
        out.scale = None;
        out.details.clear();
        out.own.clear();
    }
    out
}

/// The views with another scale than the sheet: one that is written beside a view, or one on which its sizes agree.
fn details(
    page: &Page,
    sizes: &Sizes,
    claims: &[Claim],
    spans: &[Span],
    votes: &[Vote],
    main: f64,
) -> Vec<(usize, f64)> {
    let mut out = Vec::new();
    // The scales that stand beside a view, against the one of the title block.
    let words = page.texts.iter().filter_map(|t| scale_of(&t.text));
    let own = sizes
        .scale
        .said
        .as_deref()
        .and_then(scale_of)
        .map_or(1.0, |s| s.of / s.to);
    let said: Vec<f64> = words
        .map(|w| main * own * w.to / w.of)
        .filter(|s| !agrees(*s, main, 200.0))
        .collect();
    let views = spans
        .iter()
        .filter_map(|s| s.view)
        .max()
        .map_or(0, |v| v + 1);
    for view in 0..views {
        let here = |v: &&Vote| spans[v.span].view == Some(view);
        if votes
            .iter()
            .filter(here)
            .any(|v| v.long > 5.0 && agrees(v.ratio, main, v.long))
        {
            continue;
        }
        let its: Vec<Vote> = votes.iter().filter(here).map(|v| Vote { ..*v }).collect();
        let by_words = said
            .iter()
            .find(|s| its.iter().any(|v| agrees(v.ratio, **s, v.long)));
        let by_sizes = most(&its, None).filter(|(_, by)| by.len() >= 2 && differ(claims, by));
        let found = by_words.copied().or(by_sizes.map(|b| b.0));
        if let Some(s) = found {
            out.push((view, s));
        }
    }
    out
}

impl Measure {
    /// What the length says about this number at this place, and the value with which it fits.
    pub fn says(&self, c: &Claim, s: &Span) -> (Length, Option<f64>) {
        if let Some(turn) = s.angle {
            let fit = c.values.iter().find(|v| (turn - **v).abs() < TURN);
            // An angle is drawn as it is, whatever the scale is, but not on a sheet that is not to scale.
            return match fit {
                Some(v) => (Length::Fits, Some(*v)),
                None if self.not_to_scale => (Length::Unknown, None),
                None => (Length::Off, None),
            };
        }
        let own = self.own.iter().find(|o| Some(o.0) == s.view).map(|o| o.1);
        let scale = own.or(self.scale.map(|s| s.0));
        let (Some(scale), Some(long)) = (scale, s.long(c.sort)) else {
            return (Length::Unknown, None);
        };
        if !matches!(c.sort, Sort::Length | Sort::Diameter | Sort::Radius) {
            return (Length::Unknown, None);
        }
        let more = if c.sort == Sort::Radius { 1.0 } else { 2.0 };
        let longs = std::iter::once(long).chain(s.others.iter().map(|r| more * r));
        let longs: Vec<f64> = longs.collect();
        let is_it = |v: &&f64| {
            let near = |l: &f64| (l * scale - **v).abs() <= (TIGHT * **v).max(SLIP * scale);
            longs.iter().any(near)
        };
        match c.values.iter().find(is_it) {
            Some(v) => (Length::Fits, Some(*v)),
            None => (Length::Off, None),
        }
    }
}
