//! The value of a number as it stands on a drawing: 40, 1.375, 12,5, 3 7/16, 45° 30'; and its tolerance. What can mean two
//! things has none.
//! Provenance: port of `web/page/values.js`, of this repository.

use super::letters::tidy;
use super::pattern::patterns;

const MAX: f64 = 1e6;
/// Of a tolerance that is not 0.
const LEAST: f64 = 1e-6;
/// How an inch is divided on a drawing.
pub const PARTS: [u64; 7] = [2, 4, 8, 16, 32, 64, 128];
const NUMBER: &str = r"(?:\d+ )?\d+ ?[/⁄] ?\d+|\d+[.,]?\d*|[.,]\d+";

/// The two limits, as what is added to the size.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tolerance {
    pub upper: f64,
    pub lower: f64,
}

/// What a size is measured in: such a sign can stand behind each of its limits.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Measure {
    Mm,
    Inch,
    Degree,
}

patterns! {
    THOUSANDS = new(r"^\d{{1,3}},\d{{3}}$");
    DECIMAL = new(r"^(?:\d+(?:[.,]\d*)?|[.,]\d+)$");
    FRACTION = new(r"^(?:(\d+)(?: | ?- ?))?(\d+) ?[/⁄] ?(\d+)$");
    ANGLE = any_case(r#"^([\d.,]+)(?: ?(?:°|deg(?:rees?)?\.?|(?= \d))(?: ?([\d.,]+) ?'(?!'))?(?: ?([\d.,]+) ?")?)?$"#);
    /// With its sign; only 0 needs none.
    TWO = new(r"^([+-] ?(?:{NUMBER})|0+(?:[.,]0*)?|[.,]0+)( ?[/;] ?| |(?=[+-]))([+-] ?(?:{NUMBER})|0+(?:[.,]0*)?|[.,]0+)$");
    BOTH_WAYS = new(r"^\+ ?/? ?- ?(?=[\d.,])");
    ONE = new(r"^(±?) ?(.*)$");
    OTHER_UNIT = any_case(r#"\d ?(?:°|deg|mm|inch|in\b|"|')"#);
    DEGREE_BEHIND = any_case(r" ?(?:°|deg\.?)(?= |/|;|[+-]|$)");
    MM_BEHIND = any_case(r" ?mm(?= |/|;|[+-]|$)");
    INCH_BEHIND = any_case(r#" ?(?:inch|in\.?|")(?= |/|;|[+-]|$)"#);
    /// 1-1/16 can be 1 and 1/16, or +1 and -1/16.
    MIXED = new(r"\d ?-");
    WHOLE = new(r"^[+-] ?\d+$");
    LESS_PART = new(r"^- ?\d+ ?[/⁄]");
    SIGN = new(r"^[+-] ?");
}

/// The value of plain digits with a point or a comma; none when these are no such thing.
pub fn plain(text: &str) -> Option<f64> {
    text.replace(',', ".").parse().ok()
}

/// Of a decimal number that can mean only one.
pub fn decimal(s: &str) -> Result<f64, String> {
    // 0,125 can only be a decimal comma.
    if THOUSANDS.is(s) && !s.starts_with("0,") {
        return Err(format!(
            "{s} can mean two numbers, {} or {}.",
            s.replace(',', "."),
            s.replace(',', "")
        ));
    }
    let number = DECIMAL.is(s).then(|| plain(s)).flatten();
    number.ok_or_else(|| format!("{s} is no number that can be read."))
}

fn number(s: &str) -> Result<f64, String> {
    let Some(f) = FRACTION.find(s) else {
        return decimal(s);
    };
    let read = |i: usize| -> Result<u64, String> {
        let digits = f.group(i).unwrap_or_else(|| "0".into());
        digits.parse().map_err(|_| format!("{s} is too long."))
    };
    let (whole, top, bottom) = (read(1)?, read(2)?, read(3)?);
    let mixed = f.group(1).is_some();
    if bottom == 0 {
        return Err("A fraction cannot have 0 below its line.".into());
    }
    if mixed && (top >= bottom || whole == 0) {
        return Err(format!("{s} is not written as a fraction is."));
    }
    // 630/620 are the two limits of a size and no fraction.
    if (top >= 10 || top >= bottom) && !PARTS.contains(&bottom) {
        return Err(format!("{s} can be a fraction or two limits."));
    }
    Ok(whole as f64 + top as f64 / bottom as f64)
}

/// Minutes and seconds only behind the degrees: 30' alone is not cut into 3 degrees and 0 minutes.
pub fn degrees(s: &str) -> Result<f64, String> {
    let wrong = || format!("{s} is no angle that can be read.");
    let m = ANGLE.find(s).ok_or_else(wrong)?;
    let part = |i: usize| m.group(i).map_or(Ok(0.0), |x| decimal(&x));
    let (d, min, sec) = (part(1)?, part(2)?, part(3)?);
    if min >= 60.0 || sec >= 60.0 {
        return Err("Minutes and seconds of an angle are below 60.".into());
    }
    if (d % 1.0 != 0.0 && (min > 0.0 || sec > 0.0)) || (min % 1.0 != 0.0 && sec > 0.0) {
        return Err("Only the last part of an angle can have decimals.".into());
    }
    Ok(d + min / 60.0 + sec / 3600.0)
}

fn within(n: f64, most: f64) -> Result<f64, String> {
    match n {
        n if n <= 0.0 => Err("The value must be more than 0.".into()),
        n if n > most => Err("The value is too large.".into()),
        n => Ok(n),
    }
}

/// The number of a length, without its sign and its unit.
pub fn value(text: &str) -> Result<f64, String> {
    within(number(text)?, MAX)
}

pub fn angle(text: &str) -> Result<f64, String> {
    within(degrees(text)?, 360.0)
}

/// One limit without its sign.
pub fn limit_of(s: &str) -> Option<f64> {
    let n = number(s).ok().filter(|_| !MIXED.is(s))?;
    (n <= MAX && (n == 0.0 || n >= LEAST)).then_some(n)
}

/// ±0.1, 0.1, +0.1 -0.05, +0.1/-0.05, +0.2 +0.1, +0.1 0. One limit alone is none.
pub fn tolerance(text: &str, of: Option<Measure>) -> Option<Tolerance> {
    let own = tidy(text);
    let bare = match of {
        Some(Measure::Degree) => DEGREE_BEHIND.without(&own),
        Some(Measure::Mm) => MM_BEHIND.without(&own),
        Some(Measure::Inch) => INCH_BEHIND.without(&own),
        None => own,
    };
    let s = BOTH_WAYS.replaced(&bare, |_| "±".into());
    if OTHER_UNIT.is(&s) {
        return None;
    }
    if let Some(two) = TWO.find(&s) {
        let (first, between) = (two.group(1)?, two.group(2)?);
        let second = two.group(3)?;
        // +1 -1/16 can mean two things.
        let close = between.is_empty() || second.chars().nth(1) == Some(' ');
        if WHOLE.is(&first) && LESS_PART.is(&second) && close {
            return None;
        }
        let read = |x: &str| {
            let n = limit_of(&SIGN.without(x))?;
            Some(if x.starts_with('-') && n > 0.0 { -n } else { n })
        };
        let (a, b) = (read(&first)?, read(&second)?);
        return Some(Tolerance {
            upper: a.max(b),
            lower: a.min(b),
        });
    }
    let upper = limit_of(&ONE.find(&s)?.group(2)?)?;
    let lower = if upper > 0.0 { -upper } else { 0.0 };
    Some(Tolerance { upper, lower })
}

#[cfg(test)]
mod tests {
    use super::{Measure, Tolerance, angle, tolerance, value};

    #[test]
    fn a_number_that_can_mean_two_things_has_no_value() {
        assert_eq!(value("12,5"), Ok(12.5));
        assert_eq!(value("3 7/16"), Ok(3.4375));
        assert_eq!(value("0,125"), Ok(0.125));
        for text in ["1,250", "630/620", "3 7/0", "0", "1.2.3", "50,,"] {
            assert!(value(text).is_err(), "{text}");
        }
    }

    #[test]
    fn an_angle_has_minutes_only_behind_its_degrees() {
        assert_eq!(angle("45°"), Ok(45.0));
        assert_eq!(angle("45°30'"), Ok(45.5));
        assert_eq!(angle("7.5°"), Ok(7.5));
        assert!(angle("30'").is_err() && angle("45°61'").is_err() && angle("45.5°30'").is_err());
    }

    #[test]
    fn a_tolerance_has_two_limits() {
        let is = |text: &str, upper: f64, lower: f64| {
            assert_eq!(
                tolerance(text, None),
                Some(Tolerance { upper, lower }),
                "{text}"
            );
        };
        is("±0.1", 0.1, -0.1);
        is("+0.1 -0.05", 0.1, -0.05);
        is("+0.1/-0.05", 0.1, -0.05);
        is("0 -.005", 0.0, -0.005);
        is("+0.2 +0.1", 0.2, 0.1);
        is("+1/16 -1/32", 0.0625, -0.03125);
        for text in ["+0.1", "-0.02", "+1-1/16", "±0.1 mm", "", "±", "±1,250"] {
            assert_eq!(tolerance(text, None), None, "{text}");
        }
        let half = tolerance("±0.5°", Some(Measure::Degree));
        assert_eq!(half.map(|t| t.upper), Some(0.5));
    }
}
