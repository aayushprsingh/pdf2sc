//! Sizes that lead to one place in two ways and do not agree: how that is said.
//! Provenance: original code; moved out of places.rs.

use super::num::{Num, sizes_in};
use super::{Stop, stop};
use std::collections::BTreeSet;

/// So little apart, in mm, two ways to one place can be from rounded numbers or a tolerance, and no size has to be wrong.
const ROUNDED: f64 = 0.05;
pub const APART: &str = "sizes that do not add up";
pub const NEARLY: &str = "sizes that add up only nearly, as after rounding";

/// Two ways to one place that differ by `off`: the sizes on these ways are named.
pub fn apart(off: &Num) -> Stop {
    let all: BTreeSet<usize> = sizes_in(&off.text()).collect();
    let named: Vec<String> = all.iter().map(|i| format!("{{{i}}}")).collect();
    let by = crate::measure::tidy(off.value.abs(), 3);
    let rule = if off.value.abs() <= ROUNDED {
        NEARLY
    } else {
        APART
    };
    stop(rule, &format!("{} differ by {by} mm", named.join(", ")))
}
