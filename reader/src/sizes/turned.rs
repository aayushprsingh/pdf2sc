//! An angle whose limits have signs of their own: 30° ±.5 DEG, 35° +1° -2°, 30°15' ±5' (#301). `SIZE` in `measure.rs` knows plain
//! numbers behind an angle, with one ° at the end.
//! Provenance: original code; 60 minutes are a degree, and 60 seconds a minute.

use super::Unit;
use super::letters::upper;
use super::measure::{ZERO, size};
use super::pattern::patterns;
use super::reading::{Reading, Sort};
use super::run::Run;
use super::value::{Tolerance, degrees};

const N: &str = r"(?:\d+[.,]\d+|[.,]\d+|\d+)";
const PARTS: &str = r#"(?: ?\d+ ?')?(?: ?\d+ ?")?"#;

fn form() -> String {
    let degree = r"(?:°|DEG\.?(?![A-Z]))";
    let turn = format!(r#"(?:{N} ?{degree}{PARTS}|\d+ ?'(?: ?\d+ ?")?)"#);
    let any = format!("(?:{turn}|{N})");
    let zero = format!("{ZERO}(?: ?{degree})?");
    let limits = [
        format!("± ?{turn}"),
        format!("[+-] ?{turn} ?/? ?[+-] ?{any}"),
        format!("[+-] ?{any} ?/? ?[+-] ?{turn}"),
        format!("[+-] ?{turn}(?: ?/ ?| ){zero}"),
        format!("{zero}(?: ?/ ?| )[+-] ?{turn}"),
    ];
    let limits = limits.join("|");
    format!("^(?<size>.*?{N} ?{degree}{PARTS}) ?(?<limits>{limits})(?<rest>(?:[ ,)].*)?)$")
}

patterns! {
    FORM = new("{}", form());
    /// The limits one by one, each with its sign.
    EACH = new(r"[±+-]? ?[\d.,][^±+/-]*");
    MINUTES = new(r"^\d+ ?'");
    SIGNED = new(r"[±+-] ?[\d.,]");
}

/// One limit in degrees, with its sign.
fn limit(text: &str) -> Option<f64> {
    let bare = text.trim_start_matches(['±', '+', '-', ' ']).trim_end();
    let whole = if MINUTES.is(bare) {
        format!("0°{bare}")
    } else {
        bare.to_string()
    };
    let n = degrees(&whole).ok()?;
    Some(if text.starts_with('-') { 0.0 - n } else { n })
}

fn limits(text: &str) -> Option<Tolerance> {
    // Behind a 0 stands a blank, and no sign.
    let (first, rest) = match text
        .strip_prefix('0')
        .and_then(|t| t.split_once([' ', '/']))
    {
        Some((_, rest)) => ("0", rest),
        None => (text, ""),
    };
    let each = [first, rest].into_iter().flat_map(|t| EACH.all(t));
    let each: Option<Vec<f64>> = each.map(|m| limit(&m.all())).collect();
    match each?[..] {
        [one] if text.starts_with('±') && one > 0.0 => Some(Tolerance {
            upper: one,
            lower: -one,
        }),
        [a, b] => Some(Tolerance {
            upper: a.max(b),
            lower: a.min(b),
        }),
        _ => None,
    }
}

/// The whole text as an angle with such limits; none when anything of it is not clear.
pub fn turned(r: &Run, whole: &str, unit: Option<Unit>) -> Option<Reading> {
    if r.limits.is_some() || r.pair.is_some() {
        return None;
    }
    let m = FORM.find(&upper(whole))?;
    let part = |name: &str| -> Option<String> {
        let (from, to) = m.span_of(name)?;
        Some(whole.chars().take(to).skip(from).collect())
    };
    let (front, rest) = (part("size")?, part("rest").unwrap_or_default());
    // A third limit belongs to nothing that is known.
    if SIGNED.is(&front) || SIGNED.is(&rest) {
        return None;
    }
    let written = m.named("limits")?;
    let own = limits(&written)?;
    let mut read = size(r, &(front + &rest), unit)?;
    let value = read.value.filter(|_| read.sort == Sort::Angle)?;
    if own.upper.abs().max(own.lower.abs()) >= value {
        return None;
    }
    read.tolerance = Some(own);
    if written.contains(['\'', '"']) {
        read.told
            .push(format!("Its tolerance is written in minutes: {written}."));
    }
    Some(read)
}
