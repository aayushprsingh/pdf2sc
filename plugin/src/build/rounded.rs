//! A length that follows from other sizes is printed with few decimals: 8.3, where a round of R15 meets an edge at 8.311 (#188). The
//! part is right then, and the number is only shorter. How far a number can be off by its last place, and what is said about it.
//! Decision: docs/decisions/201-assumed.md. Provenance: original code.

use super::Given;
use super::places::AGREE;
use crate::file::{File, Kind, Unit};
use crate::measure::tidy;

/// mm: a number with one decimal is off by no more. `8` can stand for 8.4, and nobody would call that rounded.
const MOST: f64 = 0.05;

/// Half of the last place of a number with decimals: 0.05 for `8.3`. None for any other text, such as `8` or `3/8`.
fn half_place(text: &str) -> Option<f64> {
    let (before, after) = text.trim().split_once(['.', ','])?;
    let digits = |t: &str| t.chars().all(|c| c.is_ascii_digit());
    let is_one = digits(before) && digits(after) && !after.is_empty();
    is_one.then(|| 0.5 * 0.1_f64.powi(after.len() as i32))
}

/// How far each length can be off by its last place, in mm. Not one with a tolerance of its own: that says how exact it is.
pub fn by_its_print(file: &File, sizes: &[Given]) -> Vec<(usize, f64)> {
    let unit = file.drawing.unit.unwrap_or(Unit::Mm).factor();
    let lengths = sizes.iter().filter(|s| s.kind == Kind::Length);
    let off = lengths.filter_map(|s| {
        let d = file.dimensions.get(s.size)?;
        let half = half_place(d.text.as_deref()?)? * unit;
        let counts = d.tolerance.is_none() && half > AGREE && half <= MOST + 1e-9;
        counts.then_some((s.size, half))
    });
    off.collect()
}

/// `it is 8.311 mm on the part`
pub fn on_the_part(mm: f64, unit: Unit) -> String {
    let its = tidy(mm / unit.factor(), if unit == Unit::Mm { 3 } else { 4 });
    format!("it is {its} {} on the part", unit.sign())
}

#[cfg(test)]
mod tests {
    use super::half_place;

    #[test]
    fn only_decimals_say_how_far_a_number_is_rounded() {
        let near = |t, half: f64| assert!((half_place(t).unwrap() - half).abs() < 1e-12, "{t}");
        near("8.3", 0.05);
        near("8,31", 0.005);
        near(".250", 0.0005);
        for other in ["8", "3/8", "1.375-12", "R8.3", "8.", "1.2.3", ""] {
            assert_eq!(half_place(other), None, "{other}");
        }
    }
}
