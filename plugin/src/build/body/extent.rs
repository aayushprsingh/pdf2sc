//! How long the part is along one axis, and who says so (#301, slice 9): a number from end to end of a view, a row of numbers
//! that adds up from end to end, a diameter across it, and the lines themselves at the scale of their view. The witnesses stay apart
//! until `claim` weighs them: numbers that agree are taken, a number goes before the lines, and what is only measured or was chosen
//! among numbers that contradict each other says "check this".
//! Provenance: original code; school arithmetic. The rules are docs/decisions/301-outline.md and 201-assumed.md.

use super::super::Given;
use super::super::lack::COARSE;
use super::super::page::{View, circle, near};
use super::axes::ends;
use crate::file::{Kind, Unit};
use crate::measure::tidy;
use crate::neat::number;

/// Points: a mark of a size stands at the end of a view.
const AT_END: f64 = 0.6;
/// Points: two marks of sizes inside a view are one place.
const ONE_MARK: f64 = 0.5;
/// mm: numbers that say one length, as after rounding on the sheet (`places::ROUNDED`).
pub const SAME: f64 = 0.05;
/// So many different sums of rows are kept for one place: a sheet with more is not looked through.
const MOST: usize = 24;

/// What the sheet says in numbers about a length from end to end.
#[derive(Clone, Debug, PartialEq)]
pub struct Number {
    pub mm: f64,
    /// The sizes that add up to it.
    pub sizes: Vec<usize>,
    /// Each of them can be read in one way only.
    pub one_reading: bool,
    /// It is a diameter.
    pub round: bool,
}

/// What the lines of a view say about it, when the scale of that view is sure.
#[derive(Clone, Debug, PartialEq)]
pub struct Lines {
    pub mm: f64,
    /// By how much that can be off.
    pub off: f64,
    /// The number of the view, from 0.
    pub view: usize,
}

/// How a length is known.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum How {
    /// Numbers say it, and nothing speaks against them.
    Said,
    /// A number says it, and something speaks against it.
    Check,
    /// No number says it: the lines do.
    Measured,
    /// Nothing says it, or what says it cannot be told apart.
    Open,
}

/// One length of the outer body.
#[derive(Clone, Debug, PartialEq)]
pub struct Claim {
    pub mm: Option<f64>,
    pub how: How,
    /// The sizes that it goes by.
    pub sizes: Vec<usize>,
    /// What to check or what is asked, as a sentence without its full stop. `{3}` stands for size 3. Empty when it is `Said`.
    pub says: String,
    /// What else the sheet says it could be, in mm.
    pub others: Vec<f64>,
    /// Where it runs: `across views 1 and 2`. body.rs says it.
    pub along: String,
}

impl Claim {
    pub fn said(given: &Given) -> Self {
        Claim {
            mm: Some(given.value),
            how: How::Said,
            sizes: vec![given.size],
            says: String::new(),
            others: Vec::new(),
            along: "the thickness".into(),
        }
    }

    fn open(says: String, others: Vec<f64>) -> Self {
        Claim {
            mm: None,
            how: How::Open,
            sizes: Vec::new(),
            says,
            others,
            along: String::new(),
        }
    }
}

/// `12.5 mm`, in the unit of the drawing.
pub fn long(mm: f64, unit: Unit) -> String {
    format!("{} {}", tidy(mm / unit.factor(), 4), unit.sign())
}

fn named(sizes: &[usize]) -> String {
    let all: Vec<String> = sizes.iter().map(|i| format!("{{{i}}}")).collect();
    all.join(" + ")
}

/// The numbers that go from one end of this view to the other along the paper's k.
pub fn numbers(v: &View, k: usize, sizes: &[&Given]) -> Vec<Number> {
    let [low, high] = ends(v, k);
    let mut out = Vec::new();
    for s in sizes.iter().filter(|s| s.kind == Kind::Diameter) {
        let Some((c, r)) = circle(&s.points).filter(|_| s.value > 0.0) else {
            continue;
        };
        // On a view from the side the marks stand at its dimension line, which may be beside the view.
        if near(c[k] - r, low, AT_END) && near(c[k] + r, high, AT_END) {
            out.push(Number {
                mm: s.value,
                sizes: vec![s.size],
                one_reading: s.one_reading,
                round: true,
            });
        }
    }
    out.extend(rows(low, high, k, sizes));
    out
}

/// The place of a mark among those of a view: its ends are 0 and 1, the others follow.
fn mark(marks: &mut Vec<f64>, at: f64, by: f64) -> usize {
    let known = marks.iter().position(|m| near(*m, at, by));
    known.unwrap_or_else(|| {
        marks.push(at);
        marks.len() - 1
    })
}

/// The sums of the lengths that lead from `low` to `high` along the paper's k, each step forward.
fn rows(low: f64, high: f64, k: usize, sizes: &[&Given]) -> Vec<Number> {
    let mut marks = vec![low, high];
    let mut steps: Vec<(usize, usize, &Given)> = Vec::new();
    for s in sizes {
        let (Kind::Length, &[p, q]) = (s.kind, s.points.as_slice()) else {
            continue;
        };
        // One that lies aslant runs along neither way.
        if !near(p[1 - k], q[1 - k], 0.3) || s.value <= 0.0 {
            continue;
        }
        let (a, b) = (p[k].min(q[k]), p[k].max(q[k]));
        if a < low - AT_END || b > high + AT_END || b - a < ONE_MARK {
            continue;
        }
        let at = |x: f64, marks: &mut Vec<f64>| {
            let end = (0..2).find(|e| near(marks[*e], x, AT_END));
            end.unwrap_or_else(|| mark(marks, x, ONE_MARK))
        };
        let (from, to) = (at(a, &mut marks), at(b, &mut marks));
        if from != to {
            steps.push((from, to, s));
        }
    }
    let mut order: Vec<usize> = (0..marks.len()).collect();
    order.sort_by(|a, b| marks[*a].total_cmp(&marks[*b]));
    let mut sums: Vec<Vec<Number>> = vec![Vec::new(); marks.len()];
    sums[0].push(Number {
        mm: 0.0,
        sizes: Vec::new(),
        one_reading: true,
        round: false,
    });
    for from in order {
        for (_, to, s) in steps.iter().filter(|step| step.0 == from) {
            for n in sums[from].clone() {
                let mut sizes = n.sizes.clone();
                sizes.push(s.size);
                let sum = Number {
                    mm: n.mm + s.value,
                    sizes,
                    one_reading: n.one_reading && s.one_reading,
                    round: false,
                };
                let there = &mut sums[*to];
                match there.iter().position(|o| near(o.mm, sum.mm, 1e-9)) {
                    Some(o) if there[o].sizes.len() > sum.sizes.len() => there[o] = sum,
                    Some(_) => {}
                    None if there.len() < MOST => there.push(sum),
                    None => {}
                }
            }
        }
    }
    std::mem::take(&mut sums[1])
}

/// The numbers that differ, each with the fewest sizes that say it.
fn apart(mut numbers: Vec<Number>) -> Vec<Number> {
    numbers.sort_by_key(|n| n.sizes.len());
    let mut out: Vec<Number> = Vec::new();
    for n in numbers {
        match out.iter_mut().find(|o| near(o.mm, n.mm, SAME)) {
            // What two say is read right, though one of them could be read in two ways.
            Some(o) => o.one_reading |= n.one_reading,
            None => out.push(n),
        }
    }
    out
}

fn measured(lines: &[Lines], unit: Unit) -> Claim {
    let best = lines.iter().min_by(|a, b| a.off.total_cmp(&b.off));
    let Some(best) = best else {
        let says = "no number goes from end to end, and no view there has a sure scale";
        return Claim::open(says.into(), Vec::new());
    };
    if let Some(other) = lines
        .iter()
        .find(|l| !near(l.mm, best.mm, l.off + best.off))
    {
        let says = format!(
            "no number goes from end to end, and views {} and {} are not drawn equally large",
            best.view + 1,
            other.view + 1
        );
        return Claim::open(says, vec![best.mm, other.mm]);
    }
    if best.off > COARSE {
        let says = format!(
            "no number goes from end to end, and the lines of view {} say only about {}",
            best.view + 1,
            long(best.mm, unit)
        );
        return Claim::open(says, vec![best.mm]);
    }
    let factor = unit.factor();
    let taken = number(best.mm / factor, best.off / factor, unit).value * factor;
    Claim {
        mm: Some(taken),
        how: How::Measured,
        sizes: Vec::new(),
        says: format!(
            "no number goes from end to end: the lines of view {} measure {} \u{b1} {}, and {} was taken",
            best.view + 1,
            long(best.mm, unit),
            long(best.off, unit),
            long(taken, unit)
        ),
        others: Vec::new(),
        along: String::new(),
    }
}

/// One length from all that says it.
pub fn claim(numbers: Vec<Number>, lines: &[Lines], unit: Unit) -> Claim {
    let numbers = apart(numbers);
    let fits = |n: &Number| lines.iter().all(|l| near(n.mm, l.mm, l.off.max(SAME)));
    let taken = |n: &Number, how: How, says: String, others: Vec<f64>| Claim {
        mm: Some(n.mm),
        how,
        sizes: n.sizes.clone(),
        says,
        others,
        along: String::new(),
    };
    match numbers.as_slice() {
        [] => measured(lines, unit),
        [one] if lines.is_empty() && !one.one_reading => {
            let says = format!(
                "{} can be read in two ways, and no lines of a sure scale say which",
                named(&one.sizes)
            );
            taken(one, How::Check, says, Vec::new())
        }
        [one] if fits(one) => taken(one, How::Said, String::new(), Vec::new()),
        [one] => {
            let drawn = lines.iter().map(|l| l.mm).fold(f64::NAN, f64::min);
            let says = format!(
                "{} says {}, and the lines are {} long: a piece of the view is left out, or it is not drawn to scale",
                named(&one.sizes),
                long(one.mm, unit),
                long(drawn, unit)
            );
            taken(one, How::Check, says, vec![drawn])
        }
        many => {
            let told: Vec<String> = many
                .iter()
                .map(|n| format!("{} says {}", named(&n.sizes), long(n.mm, unit)))
                .collect();
            let told = told.join(", ");
            let fitting: Vec<&Number> = many
                .iter()
                .filter(|n| !lines.is_empty() && fits(n))
                .collect();
            let others =
                |but: Option<f64>| many.iter().map(|n| n.mm).filter(move |mm| Some(*mm) != but);
            match fitting.as_slice() {
                [one] => {
                    let says = format!("{told}; the lines fit {}", long(one.mm, unit));
                    taken(one, How::Check, says, others(Some(one.mm)).collect())
                }
                _ => {
                    let says = format!("{told}, and the lines do not say which is right");
                    Claim::open(says, others(None).collect())
                }
            }
        }
    }
}
