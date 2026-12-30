//! From a dimension's text and value to an expression that keeps what stood on the drawing: 2.40 stays
//! `2.40 in`, 3 7/16 stays `3 7/16 in`, and `6mm` on a sheet in inches stays `6 mm` (#301). The text is used only when it
//! reads as the value. When it reads as another number the two contradict each other, and nobody may choose between them but
//! the person.
//! Provenance: original code; how a text is read follows web/page/values.js of this repository, how an
//! expression is written follows SolidCraft's guide to parameters (docs/book/src/guide/parameters.md).

use crate::file::{Kind, Unit};
use crate::short;

/// How far a text and its value may be apart, as in web/page/values.js.
const NEAR: f64 = 1e-6;
/// A smaller size is none: the page shows a smaller number as 0.
pub const LEAST: f64 = 1e-6;
/// The most characters of a number that is taken from a text.
const LONGEST: usize = 24;

/// One way to read a text: how SolidCraft can write it, and the number.
type Reading = (Option<String>, f64);

pub struct Size {
    /// For SolidCraft, with its unit.
    pub expression: String,
    /// The expression is the text of the sheet, and not the number of the file with all its digits.
    pub as_written: bool,
    /// What the person should know about it.
    pub remark: Option<String>,
}

/// How an inch is divided on a drawing, as in web/page/values.js.
const PARTS: [f64; 7] = [2.0, 4.0, 8.0, 16.0, 32.0, 64.0, 128.0];

/// `12.5`, `12,5`, `.5`, `5.`; `1,250` can be two numbers, `0,125` only one.
fn decimal(s: &str) -> Vec<Reading> {
    let digits = s.chars().filter(char::is_ascii_digit).count();
    let marks = s.chars().filter(|c| matches!(c, '.' | ',')).count();
    if digits == 0 || digits + marks != s.chars().count() || marks > 1 || s.len() > LONGEST {
        return Vec::new();
    }
    let mut ways = vec![s.replace(',', ".")];
    let thousands =
        |(before, after): (&str, &str)| after.len() == 3 && !before.is_empty() && before != "0";
    if s.split_once(',').is_some_and(thousands) {
        ways.push(s.replace(',', ""));
    }
    ways.into_iter()
        .filter_map(|w| w.parse::<f64>().ok().map(|n| (Some(w), n)))
        .collect()
}

/// `7/16`, `3 7/16`, `3-7/16`, or a decimal number.
fn number(s: &str) -> Vec<Reading> {
    let Some((left, bottom)) = s.split_once('/') else {
        return decimal(s);
    };
    let left = left.trim_end();
    let (whole, top) = match left.rfind([' ', '-']) {
        Some(i) => (left[..i].trim_end_matches([' ', '-']), &left[i + 1..]),
        None => ("", left),
    };
    let digits = |t: &str| !t.is_empty() && t.len() <= 9 && t.chars().all(|c| c.is_ascii_digit());
    let bottom = bottom.trim_start();
    if !digits(top) || !digits(bottom) || !(whole.is_empty() || digits(whole)) {
        return Vec::new();
    }
    let n = |t: &str| t.parse::<f64>().unwrap_or(0.0);
    let (w, t, b) = (n(whole), n(top), n(bottom));
    if b == 0.0 || (!whole.is_empty() && t >= b) {
        return Vec::new();
    }
    let written = format!("{whole} {top}/{bottom}");
    vec![(Some(written.trim_start().into()), w + t / b)]
}

/// Whether the text is a number and nothing else.
pub fn is_plain(s: &str) -> bool {
    !number(s).is_empty()
}

/// The value of a decimal number that can mean only one; `1,250` can mean two.
pub fn decimal_of(s: &str) -> Option<f64> {
    match decimal(s).as_slice() {
        [(_, one)] => Some(*one),
        _ => None,
    }
}

/// The same for a decimal number or a fraction, as `3/8`.
pub fn one_of(s: &str) -> Option<f64> {
    match number(s).as_slice() {
        [(_, one)] => Some(*one),
        _ => None,
    }
}

/// The unit that a word names; the error is one that no drawing of ours has.
pub fn unit_of(word: &str) -> Option<Result<Unit, ()>> {
    match word.to_uppercase().trim_end_matches('.') {
        "MM" | "MILLIMETER" | "MILLIMETERS" | "MILLIMETRES" => Some(Ok(Unit::Mm)),
        "IN" | "INCH" | "INCHES" | "\"" | "\u{201d}" | "\u{2033}" => Some(Ok(Unit::Inch)),
        "CM" | "FT" | "FEET" => Some(Err(())),
        _ => None,
    }
}

/// Whether the words beside a length name another unit than its own: `IN`, `0.5 in`.
pub fn other_unit(words: &str, unit: Unit) -> bool {
    let apart = |c: char| c.is_whitespace() || ",;()[]".contains(c);
    let number = |c: char| c.is_ascii_digit() || "./".contains(c);
    let mut units = words
        .split(apart)
        .filter_map(|w| unit_of(w.trim_start_matches(number)));
    unit != Unit::Degree && units.any(|u| u != Ok(unit))
}

/// `630/620`: more likely the two limits of a size than a fraction, as web/page/values.js has it.
fn is_two_limits(written: &str) -> bool {
    written.split_once('/').is_some_and(|(top, bottom)| {
        let (Ok(t), Ok(b)) = (top.parse::<f64>(), bottom.parse::<f64>()) else {
            return false; // a whole number stands before the fraction
        };
        (t >= 10.0 || t >= b) && !PARTS.contains(&b)
    })
}

/// `45`, `7.5°`, `45 deg`, `45° 30' 15"`. SolidCraft has no unit for minutes, so these have no text.
fn degrees(s: &str) -> Vec<Reading> {
    let lower = s.to_ascii_lowercase();
    let cut = |mark: &str| lower.find(mark).map(|i| (&s[..i], &s[i + mark.len()..]));
    let marks = ["°", "º", "degrees", "degree", "deg.", "deg"];
    let Some((whole, rest)) = marks.iter().find_map(|m| cut(m)) else {
        return decimal(s);
    };
    let whole = decimal(whole.trim());
    let rest = rest.trim();
    if rest.is_empty() {
        return whole;
    }
    let one = |t: &str| decimal(t.trim()).first().map(|r| r.1);
    let (minutes, rest) = match rest.split_once('\'') {
        Some((m, after)) if !after.starts_with('\'') => (one(m), after.trim()),
        _ => (Some(0.0), rest),
    };
    let seconds = match rest.strip_suffix('"').or_else(|| rest.strip_suffix("''")) {
        Some(s) => one(s),
        None if rest.is_empty() => Some(0.0),
        None => None,
    };
    match (whole.first(), minutes, seconds) {
        (Some((_, d)), Some(m), Some(s)) => vec![(None, d + m / 60.0 + s / 3600.0)],
        _ => Vec::new(),
    }
}

/// `s` without `mark` at its start or its end, in any case of its letters.
fn without<'a>(s: &'a str, mark: &str, at_start: bool) -> Option<&'a str> {
    let lower = s.to_ascii_lowercase();
    if at_start {
        lower.starts_with(mark).then(|| s[mark.len()..].trim())
    } else {
        lower
            .ends_with(mark)
            .then(|| s[..s.len() - mark.len()].trim())
    }
}

/// Every way to read the text; empty when it is no plain number. With the other unit, when the text names it: the numbers are
/// converted then, and what is written is in that unit.
fn readings(text: &str, kind: Kind, unit: Unit) -> (Vec<Reading>, Option<Unit>) {
    let plain: String = text
        .chars()
        .map(|c| match c {
            '\u{2018}' | '\u{2019}' | '\u{2032}' => '\'',
            '\u{201c}' | '\u{201d}' | '\u{2033}' => '"',
            '\u{2010}'..='\u{2013}' | '\u{2212}' => '-',
            '\u{2044}' => '/',
            c => c,
        })
        .collect();
    let plain = plain.split_whitespace().collect::<Vec<_>>().join(" ");
    let mut s = plain.as_str();
    if kind == Kind::Angle {
        return (degrees(s), None);
    }
    let (before, behind): (&[&str], &[&str]) = match kind {
        Kind::Diameter => (&["ø", "Ø", "⌀", "dia", "d"], &["dia.", "dia"]),
        Kind::Radius => (&["r"], &["rad.", "rad", "r"]),
        _ => (&[], &[]),
    };
    let (mut dot, mut other) = (false, None);
    if let Some((mark, rest)) = before.iter().find_map(|m| Some((*m, without(s, m, true)?))) {
        // DIA.5 can be 5 or .5: both are tried.
        dot = mark == "dia" && rest.starts_with('.');
        s = rest;
    }
    if let Some(rest) = behind.iter().find_map(|m| without(s, m, false)) {
        s = rest;
    }
    let units = [
        ("mm", Unit::Mm),
        ("inch", Unit::Inch),
        ("in.", Unit::Inch),
        ("in", Unit::Inch),
        ("\"", Unit::Inch),
    ];
    if let Some((rest, its)) = units
        .iter()
        .find_map(|(m, u)| Some((without(s, m, false)?, *u)))
    {
        s = rest;
        if its != unit && !number(s).is_empty() {
            other = Some(its);
        }
    }
    let mut ways = number(s);
    if dot {
        ways.extend(number(s[1..].trim_start()));
    }
    if let Some(its) = other {
        // The number in the unit of the drawing; SolidCraft gets the text with its own unit, which it knows.
        let k = its.factor() / unit.factor();
        ways = ways.into_iter().map(|(w, n)| (w, n * k)).collect();
    }
    (ways, other)
}

/// The size for SolidCraft, or why it is not taken.
pub fn size(text: &str, value: f64, kind: Kind, unit: Unit) -> Result<Size, String> {
    let shown = short(text, 40);
    let sign = unit.sign();
    if value < LEAST {
        return Err("The number is too small to be a size.".into());
    }
    let (ways, other) = readings(text, kind, unit);
    let its = other.unwrap_or(unit).sign();
    let near = |n: f64| (n - value).abs() <= NEAR * value;
    let of_value = format!("{value} {sign}");
    match ways.iter().find(|(_, n)| near(*n)) {
        Some((written, n)) => {
            let limits = written.as_deref().is_some_and(is_two_limits);
            let remark = if limits || ways.len() > 1 {
                Some(format!(
                    "The text \"{shown}\" can mean two things. It is taken as {value} {sign}."
                ))
            } else if (n - value).abs() > 1e-9 * value {
                Some(format!(
                    "The text says \"{shown}\", the number in the file is {value} {sign}. Check them."
                ))
            } else {
                None
            };
            let expression = written.as_ref().map_or(of_value, |w| format!("{w} {its}"));
            let as_written = written.is_some();
            Ok(Size {
                expression,
                remark,
                as_written,
            })
        }
        None if ways.is_empty() => Ok(Size {
            expression: of_value,
            as_written: false,
            remark: Some(format!(
                "Text on the drawing: \"{shown}\". Check the number."
            )),
        }),
        None if other.is_some() => Err(format!(
            "The text \"{shown}\" has another unit than the number, {value} {sign}. Correct it on the web page."
        )),
        None => Err(format!(
            "The text says \"{shown}\", the number is {value} {sign}. Correct it on the web page."
        )),
    }
}
