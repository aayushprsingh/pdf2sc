//! 3 x 33.33 = 100: a chain that differs from its total by no more than one of the last decimal of each of its members (#301).
//! None of the numbers is wrong, so there is a part. It goes by the total, and what the person has to look at is said before and
//! after. With decimals one size of the chain follows from the others. With whole numbers, as in 3 x 33 = 100, each one takes its
//! part of what lacks, and only when the lines say the same.
//! Provenance: original code; school arithmetic. Decision: docs/decisions/301-sanity.md.

use super::apart::{APART, NEARLY};
use super::given::{Sizes, Turn};
use super::num::{Num, sizes_in};
use super::plan::Plan;
use super::sane::{Seen, best, rounded, seen_all};
use super::{Given, Res, Stop};
use crate::file::{File, Kind, Unit};
use crate::general::Role;
use crate::holds::role;

/// So many chains of one part are looked at.
const MOST: usize = 8;

/// The members of the chain that does not add up, and its total. None when it is no plain chain.
fn chain<'a>(file: &File, all: &'a Sizes, why: &Stop) -> Option<(Vec<&'a Given>, &'a Given)> {
    if ![NEARLY, APART].contains(&why.rule.as_str()) {
        return None;
    }
    let named: Vec<usize> = sizes_in(&why.about).collect();
    let mine = |s: &&Given| named.contains(&s.size);
    let chain: Vec<&Given> = all.used.iter().filter(mine).collect();
    // One for reference has its own rule (reference.rs): it gives way.
    let is_length = |s: &&Given| {
        let own = role(&file.dimensions[s.size]) != Some(Role::Reference);
        let is_new = own && s.shared.is_none();
        is_new && s.kind == Kind::Length && s.points.len() == 2 && s.count == 1
    };
    // Two sizes of one place contradict each other, however little.
    if chain.len() < 3 || chain.len() != named.len() || !chain.iter().all(is_length) {
        return None;
    }
    let total = *chain.iter().max_by(|a, b| a.value.total_cmp(&b.value))?;
    let parts = chain.into_iter().filter(|s| s.size != total.size);
    Some((parts.collect(), total))
}

fn sum(parts: &[&Given]) -> f64 {
    parts.iter().map(|s| s.value).sum()
}

/// The size that follows from the others. None when the decimals do not explain it.
fn follows(file: &File, parts: &[&Given], total: &Given) -> Option<usize> {
    // One of the last decimal for each member of the chain: twice the half that rounding hides. A whole number has none.
    let slack: f64 = parts.iter().map(|s| 2.0 * rounded(file, s.size)).sum();
    if (sum(parts) - total.value).abs() > slack + 1e-9 {
        return None;
    }
    // What is rounded most follows from the others: of equal ones the last one.
    let least = parts
        .iter()
        .max_by(|a, b| rounded(file, a.size).total_cmp(&rounded(file, b.size)));
    least.map(|s| s.size)
}

/// Whether the lines say this too: each member is as long as the part will have it by the scale of the total, and no other size
/// speaks against the total. Without lines nobody can say it.
fn drawn_so(file: &File, parts: &[Given], total: usize) -> bool {
    let turn = Turn::new(file.drawing.turn).ok();
    let mut seen = turn.map_or_else(Vec::new, |turn| seen_all(file, &turn));
    for s in &mut seen {
        if let Some(part) = parts.iter().find(|p| p.size == s.given.size) {
            s.given.value = part.value;
        }
    }
    let is_part = |s: &&Seen| parts.iter().any(|p| p.size == s.given.size);
    let (its, others): (Vec<&Seen>, Vec<&Seen>) = seen.iter().partition(is_part);
    let Some(whole) = others.iter().find(|s| s.given.size == total) else {
        return false;
    };
    its.len() == parts.len()
        && its.iter().all(|s| s.fits(whole))
        && best(&others).is_none_or(|by| whole.fits(by))
}

/// The members of a chain with whole numbers, each with its part of what lacks up to the total. None when that is one of the last
/// digit for each member or more, or when the lines say something else.
fn shared(file: &File, parts: &[&Given], total: &Given) -> Option<Vec<Given>> {
    let factor = file.drawing.unit.map_or(1.0, Unit::factor);
    let digit = |s: &Given| match rounded(file, s.size) {
        half if half > 0.0 => Some(2.0 * half),
        // Not 1/2 or 1 1/2: a fraction is exact.
        _ => (file.dimensions[s.size].value?.fract() == 0.0).then_some(factor),
    };
    let digits: Vec<f64> = parts.iter().map(|s| digit(s)).collect::<Option<_>>()?;
    let all: f64 = digits.iter().sum();
    if (sum(parts) - total.value).abs() > all - 1e-9 {
        return None;
    }
    let lacks = parts.iter().fold(total.num(), |n, s| n.sub(&s.num()));
    let with = |(s, digit): (&&Given, f64)| {
        let num: Num = s.num().add(&lacks.times(digit / all));
        Given {
            value: num.value,
            shared: Some(num),
            // Its tolerance is one of the number that stands there.
            own: None,
            ..(*s).clone()
        }
    };
    let out: Vec<Given> = parts.iter().zip(digits).map(with).collect();
    drawn_so(file, &out, total.size).then_some(out)
}

/// `made`, and when a chain adds up only nearly, once more by its total: without the one size of it that follows from the others, or
/// with whole numbers that share what lacks.
pub fn with_rounding(file: &File, mut all: Sizes, made: impl Fn(Sizes) -> Res<Plan>) -> Res<Plan> {
    let mut told: Vec<(Vec<usize>, String)> = Vec::new();
    for _ in 0..MOST {
        let why = match made(all.clone()) {
            Ok(mut plan) => {
                plan.assumed.extend(told.iter().map(|t| t.1.clone()));
                let each = |(sizes, text): (Vec<usize>, String)| {
                    sizes.into_iter().map(move |i| (i, text.clone()))
                };
                plan.rounded = told.into_iter().flat_map(each).collect();
                return Ok(plan);
            }
            Err(why) => why,
        };
        let Some((parts, total)) = chain(file, &all, &why) else {
            return Err(why);
        };
        let by = format!(
            "{}, as after rounding: the part goes by {}",
            why.about,
            total.name()
        );
        let mut marked = vec![total.size];
        if let Some(least) = follows(file, &parts, total) {
            told.push((
                marked,
                format!("{by}, and {{{least}}} follows from the others"),
            ));
            let (out, used) = all.used.into_iter().partition(|s| s.size == least);
            all.used = used;
            let out: Vec<Given> = out;
            all.aside.extend(out.into_iter().map(|s| (s, true)));
        } else if let Some(parts) = shared(file, &parts, total) {
            marked.extend(parts.iter().map(|s| s.size));
            told.push((marked, format!("{by}, and the others share what lacks")));
            for part in parts {
                let its = all.used.iter_mut().find(|s| s.size == part.size);
                its.into_iter().for_each(|s| *s = part.clone());
            }
        } else {
            return Err(why);
        }
    }
    made(all)
}
