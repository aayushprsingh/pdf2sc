//! The kinds of part as candidates that stand side by side (#301, slice 9): each says its three lengths, and what on the sheet speaks
//! against it. None is dropped before all are there. `chosen` takes the one with nothing against it and the fewest guesses; two that
//! are as good and differ in their box are a question that names both.
//! Provenance: original code. The rules are docs/decisions/301-outline.md.

use super::super::Given;
use super::super::outer::outer_loop;
use super::super::page::{Arc, View, near};
use super::axes::Axes;
use super::extent::{Claim, How, SAME, long};
use crate::file::Unit;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// Turned once around an axis: a length and a diameter.
    Turned,
    /// One outline, and as thick everywhere.
    Flat,
    /// A block, also with steps. Bent and mixed parts are not told apart from it yet: their box is the same.
    Prismatic,
}

impl Kind {
    pub fn name(self) -> &'static str {
        match self {
            Kind::Turned => "turned",
            Kind::Flat => "flat",
            Kind::Prismatic => "prismatic",
        }
    }
}

/// One kind of part that the sheet may show.
#[derive(Clone, Debug, PartialEq)]
pub struct Candidate {
    pub kind: Kind,
    /// Its three lengths. A turned part has its length first, then its diameter twice. Empty when it cannot be this kind.
    pub long: Vec<Claim>,
    /// What on the sheet speaks against it, as sentences.
    pub against: Vec<String>,
}

impl Candidate {
    fn not(kind: Kind, against: Vec<String>) -> Self {
        Candidate {
            kind,
            long: Vec::new(),
            against,
        }
    }

    pub fn open(&self) -> usize {
        self.long.iter().filter(|c| c.how == How::Open).count()
    }

    pub fn guesses(&self) -> usize {
        self.long.iter().filter(|c| c.how != How::Said).count()
    }

    /// Its lengths in mm, the shortest first. None while one is open.
    pub fn sorted(&self) -> Option<Vec<f64>> {
        let mut all: Vec<f64> = self.long.iter().map(|c| c.mm).collect::<Option<_>>()?;
        all.sort_by(f64::total_cmp);
        Some(all)
    }

    /// `100 x 60 x 10 mm`, with `?` for a length that is open.
    pub fn measures(&self, unit: Unit) -> String {
        let one = |c: &Claim| c.mm.map_or("?".into(), |mm| long(mm, unit));
        let all: Vec<String> = self.long.iter().map(one).collect();
        all.join(" x ")
            .replace(&format!(" {} x", unit.sign()), " x")
    }
}

/// The whole circle that goes around a view: such a view is as wide as it is high, whatever stands inside.
pub fn rim(v: &View) -> Option<&Arc> {
    let around = |c: &&Arc| {
        let at = |end: f64, k: usize, sign: f64| near(c.centre[k] + sign * c.radius, end, 1.0);
        c.whole() && at(v.x0, 0, -1.0) && at(v.x1, 0, 1.0) && at(v.y0, 1, -1.0) && at(v.y1, 1, 1.0)
    };
    v.arcs.iter().find(around)
}

/// A view of nothing but whole circles inside one: the end of a turned part, also of one with holes beside its axis.
pub fn is_round(v: &View) -> bool {
    rim(v).is_some() && v.lines.is_empty() && v.arcs.iter().all(Arc::whole)
}

/// A view that shows no more than an edge: one plain rectangle.
pub fn is_edge(v: &View) -> bool {
    v.arcs.is_empty() && v.lines.len() == 4 && outer_loop(v).is_ok_and(|l| l.is_box())
}

/// What the candidates are made from.
pub struct Seen<'a> {
    pub views: &'a [View],
    pub axes: &'a Axes,
    /// The length along each axis.
    pub claims: &'a [Claim],
    /// For each view, whether a diameter goes across it along the paper's x, and along its y.
    pub across: &'a [[bool; 2]],
    /// How thick the part is, when the person or a word said it.
    pub thick: Option<&'a Given>,
}

fn turned(seen: &Seen) -> Candidate {
    let n = seen.views.len();
    let (round, sides): (Vec<usize>, Vec<usize>) = (0..n).partition(|i| is_round(&seen.views[*i]));
    let of = &seen.axes.of;
    let not = |why: &str| Candidate::not(Kind::Turned, vec![why.into()]);
    let (along, across) = match (sides.as_slice(), round.first()) {
        ([side], Some(end)) => match (0..2).find(|k| of[*side][*k] == of[*end][*k]) {
            Some(k) => (of[*side][1 - k], of[*side][k]),
            None => return not("the view of circles does not line up with the view from the side"),
        },
        ([side], None) => match seen.across[*side] {
            [false, true] => (of[*side][0], of[*side][1]),
            [true, false] => (of[*side][1], of[*side][0]),
            _ => {
                return not("no view of circles about one middle, and no diameter across one view");
            }
        },
        ([], _) => return not("no view from the side"),
        _ => return not("more than one view with straight edges"),
    };
    let claim = |axis: usize| seen.claims[axis].clone();
    Candidate {
        kind: Kind::Turned,
        long: vec![claim(along), claim(across), claim(across)],
        against: Vec::new(),
    }
}

fn three(kind: Kind, seen: &Seen) -> Candidate {
    let mut against = seen.axes.against.clone();
    if seen.views.len() < 2 {
        against.push("only one view".into());
    } else if seen.axes.count != 3 && against.is_empty() {
        against.push(format!(
            "the views show {} ways of the part, and not three",
            seen.axes.count
        ));
    }
    if !against.is_empty() {
        return Candidate::not(kind, against);
    }
    Candidate {
        kind,
        long: seen.claims.to_vec(),
        against,
    }
}

fn flat(seen: &Seen) -> Candidate {
    let faces = seen.views.iter().filter(|v| !is_edge(v)).count();
    match (seen.views, seen.thick) {
        ([_], Some(thick)) => Candidate {
            kind: Kind::Flat,
            long: [seen.claims, &[Claim::said(thick)]].concat(),
            against: Vec::new(),
        },
        ([_], None) => {
            let why = "one view, and nothing says how thick it is";
            Candidate::not(Kind::Flat, vec![why.into()])
        }
        // Plain rectangles alone are a block as well as a plate: nothing says that it is thin.
        _ if faces != 1 => {
            let why = "not just one view shows more than an edge";
            Candidate::not(Kind::Flat, vec![why.into()])
        }
        _ => three(Kind::Flat, seen),
    }
}

/// All kinds, the most special one first: where two have the same box, that one names the part.
pub fn candidates(seen: &Seen) -> Vec<Candidate> {
    vec![turned(seen), flat(seen), three(Kind::Prismatic, seen)]
}

/// What was chosen among the candidates.
pub enum Chosen {
    /// The number of the candidate.
    One(usize),
    /// Two that are as good, with different boxes.
    Two(usize, usize),
    /// None can be.
    None,
}

pub fn chosen(all: &[Candidate]) -> Chosen {
    let rank = |i: &usize| (all[*i].open(), all[*i].guesses());
    let mut can: Vec<usize> = (0..all.len())
        .filter(|i| all[*i].against.is_empty())
        .collect();
    // The order of the kinds stays among those that are as good.
    can.sort_by_key(rank);
    let Some(&best) = can.first() else {
        return Chosen::None;
    };
    let same_box = |i: &usize| match (all[best].sorted(), all[*i].sorted()) {
        (Some(a), Some(b)) => a.iter().zip(&b).all(|(x, y)| (x - y).abs() <= SAME),
        // While a length is open the box is not known, and nothing can differ.
        _ => true,
    };
    let other = can.iter().find(|i| rank(i) == rank(&best) && !same_box(i));
    match other {
        Some(&other) => Chosen::Two(best, other),
        None => Chosen::One(best),
    }
}
