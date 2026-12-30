//! One size that is written in two units: .313[7.95] or 2.00 (50.8).
//! Provenance: port of `second`, `rounded` and their patterns in `web/page/read-twice.js`, of this repository.

use super::Unit;
use super::doubt::Doubt;
use super::measure::{limits_form, size, unit_of};
use super::pattern::{Found, patterns};
use super::reading::Reading;
use super::run::Run;
use super::value::{Tolerance, plain, tolerance};

const OWN: &str = r#"(?:mm|inch|in\.?|")?"#;

patterns! {
    /// Also with its own tolerance: 45 ±0.1 [1.772 ±.004] (#301).
    SQUARE = any_case(r"(?<=\d ?{OWN}) ?\[ ?[\d.,]+(?: ?{})? ?{OWN} ?\]", limits_form());
    INSIDE = any_case(r"^\[ ?(?<number>[\d.,]+)(?: ?(?<limits>[±+0-].*?))? ?{OWN} ?\]$");
    /// Round brackets say many things: they hold a second unit only when it is the same size, 2.00 (50.8).
    ROUND = any_case(r"(?<=\d ?{OWN}) ?\( ?([\d.,]+) ?{OWN} ?\)$");
    MAY_COUNT = new(r"^ ?\( ?\d+ ?\)$");
    /// The first number with its unit, and the one in brackets. Not with a tolerance: nobody knows which unit that has.
    TWICE = any_case(r#"(?<![\d.,/⁄'±+-] ?)(\d+[.,]\d+|[.,]\d+|\d+) ?(mm|inch|in\.?|") ?([\[(]) ?(\d+[.,]\d+|[.,]\d+|\d+) ?(mm|inch|in\.?|")? ?([\])])(?!.*[±+]|.*- ?[\d.,])"#);
    PLACES = new(r"[.,](\d+)");
}

/// The unit at a number wins over the one of the sheet (#125): of 0.63in [15.9mm] on a sheet in millimeters 15.9 is the size,
/// and the other one is told beside it.
pub fn in_unit(text: &str, unit: Option<Unit>) -> String {
    let Some(unit) = unit else {
        return text.to_string();
    };
    TWICE.replaced(text, |f| {
        let part = |i| f.group(i).unwrap_or_default();
        let (first, own, open, other, its, close) =
            (part(1), part(2), part(3), part(4), part(5), part(6));
        let is_other = match unit_of(&its) {
            Some(its) => its == unit,
            None => !may_count(&format!("{open}{other}{close}")),
        };
        if unit_of(&own) == Some(unit) || !is_other {
            return f.all();
        }
        let set = match unit {
            Unit::Mm => "mm",
            Unit::Inch => "in",
        };
        format!("{other} {set} {open}{first}{own}{close}")
    })
}

/// The last place of a number, by which it is rounded: 0.01 for 0.63. A fraction is exact.
fn last(text: &str) -> f64 {
    let places = PLACES.find(text).and_then(|f| f.group(1));
    match text.contains(['/', '⁄']) {
        true => 0.0,
        false => 10_f64.powi(-places.map_or(0, |p| p.chars().count() as i32)),
    }
}

/// A whole number without a unit can be a count, 51 (2).
pub fn may_count(text: &str) -> bool {
    MAY_COUNT.is(text)
}

/// The text of a run without the numbers in square brackets that stand in it, and these.
pub fn square(text: &str) -> (String, Vec<String>) {
    let inside: Vec<String> = SQUARE.all(text).iter().map(Found::all).collect();
    (SQUARE.without(text), inside)
}

/// Do both units say the same tolerance? Each number is rounded by itself, and never by a third.
fn is_same_tolerance(own: Tolerance, other: Tolerance, times: f64, slip: f64) -> bool {
    let pairs = [(own.upper, other.upper), (own.lower, other.lower)];
    pairs.into_iter().all(|(a, b)| {
        let (a, b) = (a * times, b);
        (a - b).abs() <= slip.min(0.34 * a.abs().max(b.abs()) + 1e-9)
    })
}

/// Is it the same size, but for the last places of both? Then the two numbers say the unit of the first one, also when it is
/// not written.
pub fn second(read: &mut Reading, inside: &[String], unit: Option<Unit>) {
    let told: Vec<&str> = inside.iter().map(|s| s.trim()).collect();
    let told = told.join(" ");
    let parts = INSIDE.find(&told);
    let number = parts.as_ref().and_then(|p| p.named("number"));
    let limits = parts.and_then(|p| p.named("limits"));
    let digits = |c: &char| c.is_ascii_digit() || matches!(c, '.' | ',');
    let n = plain(&number.unwrap_or_else(|| told.chars().filter(digits).collect()));
    let same = |mm: f64, inch: f64, a: &str, b: &str| {
        (mm - 25.4 * inch).abs() <= (0.01 * mm).min(0.6 * (last(a) + 25.4 * last(b)))
    };
    let value = read.value.filter(|_| inside.len() == 1);
    let same = value.zip(n).and_then(|(v, n)| {
        let inch = same(n, v, &told, &read.text).then_some(Unit::Inch);
        inch.or(same(v, n, &read.text, &told).then_some(Unit::Mm))
    });
    let agrees = |unit: &Unit| {
        let Some(text) = &limits else { return true };
        let (times, slip) = match unit {
            Unit::Inch => (25.4, last(text)),
            Unit::Mm => (1.0 / 25.4, 1.1 * last(text)),
        };
        let both = read.tolerance.zip(tolerance(text, None));
        both.is_some_and(|(own, other)| is_same_tolerance(own, other, times, slip))
    };
    let Some(same) = same.filter(agrees) else {
        read.word(told.clone());
        read.doubt(Doubt::NotTheSame(told));
        return;
    };
    read.told.push(format!(
        "Beside it stands the same size in another unit: {told}."
    ));
    let own = *read.unit.get_or_insert(same);
    if unit.is_some_and(|u| u != own) {
        read.doubt(Doubt::OtherUnit(own));
    }
}

pub fn rounded(r: &Run, text: &str, unit: Option<Unit>) -> Option<Reading> {
    let found = ROUND.find(text).filter(|f| !may_count(&f.all()))?;
    let mut read = size(r, &found.before(), unit)?;
    let by = plain(&found.group(1)?)? / read.value?;
    let same = |n: f64| (by / n - 1.0).abs() <= 0.01;
    (same(25.4) || same(1.0 / 25.4)).then(|| {
        second(&mut read, &[found.all()], unit);
        read
    })
}
