//! Equal steps with what they make together: 6X 20° (=120°), whose parts sound.rs tells, and 4 x 18 = 72.
//! Provenance: original code (#311); how such steps are written: `std-step-in-brackets` in
//! `tests/charts/STANDARDS.md`, of this repository.

use super::Unit;
use super::doubt::Doubt;
use super::measure::{NUMBER, size};
use super::pattern::patterns;
use super::reading::Reading;
use super::run::Run;
use super::sound::turns;
use super::value::value;

patterns! {
    STEPS = new(r"^(?<n>\d{{1,3}}) ?[X×] ?(?<one>{NUMBER}) ?\(? ?= ?(?<all>{NUMBER}) ?\)?$");
}

/// One step with its count. `up`: the text in capital letters.
pub fn steps(r: &Run, up: &str, unit: Option<Unit>) -> Option<Reading> {
    // 6X 20° (=120°): the sum says that these are turns, and no chamfer of 6 by 20°.
    if let Some((each, sum, adds_up)) = turns(up)
        && let Some(mut read) = size(r, &each, unit)
    {
        match adds_up {
            true => read
                .told
                .push(format!("Equal turns with their sum: {sum}.")),
            false => read.doubt(Doubt::Left(sum)),
        }
        return Some(read);
    }
    let m = STEPS.find(up)?;
    let (one, all) = (m.named("one")?, m.named("all")?);
    let n: u32 = m.named("n")?.parse().ok().filter(|n| *n > 1)?;
    let mut read = size(r, &format!("{n}X {one}"), unit)?;
    let sum = value(&all).ok()?;
    let own = read.value? * f64::from(n);
    if (own - sum).abs() <= 1e-6 * sum {
        read.either = None;
        read.told
            .push(format!("{n} of them = {all}: equal steps with their sum."));
    } else {
        read.doubt(Doubt::Left(format!("= {all}")));
    }
    Some(read)
}
