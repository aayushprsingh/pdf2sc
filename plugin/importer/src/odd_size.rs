//! One size contradicts the others, and the drawing itself says which one (#301, slice 9): its lines are not as long as its number
//! says, in the one scale that the other sizes prove, and the others say what its lines say. For "Build it" that size is left out, as
//! one for reference, and the part is built from the others. The report says so first (guesses.rs), the name of the design begins
//! with `CHECK: `, and each size that it contradicted says "check this". Whenever it is not plain which size is the wrong one, there
//! is no part, and the reason. Decided by the owner: docs/decisions/301-outline.md.
//! Provenance: original code; which size does not fit its lines, only `plugin/src/body.rs` says.

use crate::answers::long;
use crate::ask::Question;
use crate::sizes::Read;
use crate::tried::Tried;
use pdf2sc_plugin::body::misfits;
use pdf2sc_plugin::body::scale::Misfit;
use pdf2sc_plugin::build::num::sizes_in;
use pdf2sc_plugin::build::places::APART;
use pdf2sc_plugin::build::plan::plan;
use pdf2sc_plugin::file::{File, Kind, Unit};
use pdf2sc_plugin::general::Role;
use pdf2sc_plugin::sketches::Sketches;
use std::collections::BTreeSet;

/// The size that was left out, as the report names it.
#[derive(Clone, Debug, PartialEq)]
pub struct LeftOut {
    /// `57 mm`
    pub says: String,
    /// `across view 1`
    pub place: String,
    /// What the others say there: `55 mm`.
    pub others: String,
    /// What its own lines measure.
    pub lines: String,
}

/// Its number in the file, and those of the sizes that it contradicted.
pub struct Odd {
    size: usize,
    others: Vec<usize>,
}

/// What the others say in the place of this size, in mm. `about`: what the builder says of sizes that do not add up; the two ways to
/// one place differ by so much. None when that is not what the lines of the size say: then more than this one size is off.
fn others_say(odd: &Misfit, about: &str) -> Option<f64> {
    let (_, by) = about.split_once(" differ by ")?;
    let by: f64 = by.strip_suffix(" mm")?.parse().ok()?;
    let mut both = [odd.says - by, odd.says + by].into_iter();
    both.find(|mm| *mm > 0.0 && (mm - odd.lines).abs() <= odd.off)
}

/// What lines measure, no finer than anybody can see: to 0.01 mm, or 0.001 in.
fn seen(mm: f64, file: &File) -> String {
    let least = match file.drawing.unit {
        Some(Unit::Inch) => 0.001 * Unit::Inch.factor(),
        _ => 0.01,
    };
    long((mm / least).round() * least, file)
}

fn place(file: &File, odd: &Misfit) -> String {
    let numbers = Sketches::new(file, false).map(|all| {
        let numbers = odd.views.iter().filter_map(|v| all.number_at(*v));
        numbers.collect::<BTreeSet<_>>()
    });
    let numbers: Vec<usize> = numbers.into_iter().flatten().collect();
    let view = match numbers[..] {
        [] => "a view".into(),
        [n] => format!("view {n}"),
        [n, m, ..] => format!("views {n} and {m}"),
    };
    match odd.along {
        [true, true] => format!("at a round of {view}"),
        [true, false] => format!("across {view}"),
        [false, true] => format!("up and down {view}"),
        [false, false] => format!("aslant in {view}"),
    }
}

/// The sizes without the one that contradicts the others and does not fit its own lines. None when the sizes add up, when the
/// lines speak against none of those that contradict each other, or against more than one.
pub fn without_odd(read: &Read) -> Option<(Read, Odd)> {
    let stop = plan(&read.file).err()?;
    if stop.rule != APART {
        return None;
    }
    let named: Vec<usize> = sizes_in(&stop.about).collect();
    let misfits = misfits(&read.file).ok()?;
    let mut odd = misfits.iter().filter(|m| named.contains(&m.size));
    let (Some(odd), None) = (odd.next(), odd.next()) else {
        return None;
    };
    let file = &read.file;
    let sign = match file.dimensions.get(odd.size)?.kind {
        Kind::Diameter => "\u{d8}",
        Kind::Radius => "R",
        _ => "",
    };
    let left = LeftOut {
        says: format!("{sign}{}", long(odd.says, file)),
        place: place(file, odd),
        others: long(others_say(odd, &stop.about)?, file),
        lines: seen(odd.lines, file),
    };
    let others: Vec<usize> = named.into_iter().filter(|i| *i != odd.size).collect();
    let mut read = read.clone();
    read.file.dimensions.get_mut(odd.size)?.role = Some(Role::Reference);
    let ask = Question::new(format!("is it right, and not {}?", left.says), left.whole());
    for other in &others {
        read.doubts.entry(*other).or_default().push(ask.clone());
    }
    read.guesses.left_out = Some(left);
    read.guesses.steps += 1;
    let size = odd.size;
    Some((read, Odd { size, others }))
}

impl LeftOut {
    pub fn whole(&self) -> String {
        let LeftOut {
            says,
            place,
            others,
            lines,
        } = self;
        format!(
            "{says}, {place}, contradicts the other sizes: they say {others} there, and its own lines measure {lines}. So it was left out, and the part is built from the others. If {says} is right, one of the sizes that say \"check this\" is wrong."
        )
    }
}

impl Odd {
    /// Whether the others make this part alone, and say so. Nothing was measured or guessed in the place of the size that was left
    /// out, the builder did not take it after all, as it does with one for reference when no other size gives a place, and each size
    /// that it contradicted says "check this".
    pub fn is_not_needed(&self, tried: &Tried) -> bool {
        let (guesses, params) = (&tried.guesses, &tried.built.params);
        (guesses.steps, guesses.measured, guesses.middle) == (1, 0, 0)
            && params.names.get(self.size).is_some_and(Option::is_none)
            && !self.others.is_empty()
            && self.others.iter().all(|i| params.asked.contains_key(i))
    }
}
