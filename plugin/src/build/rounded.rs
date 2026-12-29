//! A length that follows from other sizes is printed with few decimals: 12.7, where a round of R20 meets an edge at 12.679 (#188). The
//! part is right then, and the number is only shorter. How far a number can be off by its last place, and what is said about it.
//! Decision: docs/decisions/201-assumed.md. Provenance: original code.

use super::Given;
use super::look::{Built, built};
use super::places::AGREE;
use super::sheet::{Marked, Sheet};
use crate::file::{File, Kind, Unit};
use crate::measure::tidy;
use serde_json::Value;

/// mm: a number with one decimal is off by no more. `12` can stand for 12.4, and nobody would call that rounded.
const MOST: f64 = 0.05;

/// Half of the last place of a number with decimals: 0.05 for `12.7`. None for any other text, such as `12` or `3/8`.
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

/// `it is 12.679 mm on the part`
pub fn on_the_part(mm: f64, unit: Unit) -> String {
    let its = tidy(mm / unit.factor(), if unit == Unit::Mm { 3 } else { 4 });
    format!("it is {its} {} on the part", unit.sign())
}

/// The length on the part that is nearest to what a size says.
pub fn nearest(built: &[Built], k: usize, ends: [f64; 2], value: f64) -> Option<f64> {
    let all = built.iter().filter_map(|b| b.apart(k, ends, value));
    all.min_by(|a, b| (a - value).abs().total_cmp(&(b - value).abs()))
}

/// The lengths that are not on the part as they are printed, but as they can be rounded, with how long they are there in mm.
pub fn rounded(sheet: &Sheet, shots: &[Value]) -> Vec<(usize, f64)> {
    let Ok((_, built)) = built(sheet, shots) else {
        return Vec::new();
    };
    let all = sheet.sizes.iter().filter_map(|s| match s {
        Marked::Length(size, value, k, ends) if sheet.slack(*size) > 0.0 => {
            let its = nearest(&built, *k, *ends, *value)?;
            ((its - value).abs() > 1.5 * AGREE).then_some((*size, its))
        }
        _ => None,
    });
    all.collect()
}

#[cfg(test)]
mod tests {
    use super::half_place;

    #[test]
    fn only_decimals_say_how_far_a_number_is_rounded() {
        let near = |t, half: f64| assert!((half_place(t).unwrap() - half).abs() < 1e-12, "{t}");
        near("12.7", 0.05);
        near("12,68", 0.005);
        near(".250", 0.0005);
        for other in ["12", "3/8", "1.375-12", "R12.7", "12.", "1.2.3", ""] {
            assert_eq!(half_place(other), None, "{other}");
        }
    }
}
