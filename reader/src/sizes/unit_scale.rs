//! In which unit the lines of a sheet are drawn at a scale that people use: 1:2 in inches is 1:50.8 in mm, and nobody draws so.
//! Provenance: original code; the rules are in docs/decisions/187-unit-from-the-sheet.md.

use super::Unit;
use super::scale::Scale;

/// The true length for one on the paper, of 1:1, 1:2 and so on; the other way round for 2:1. No two of them are 25.4 times
/// apart, by far.
const USUAL: [f64; 11] = [
    1.0, 2.0, 4.0, 5.0, 8.0, 10.0, 16.0, 20.0, 50.0, 100.0, 200.0,
];
/// These are used too, and are no sign: 1:25 in inches is nearly 1:1 in mm on a sheet that was printed a little smaller. They are
/// only a doubt.
const SELDOM: [f64; 5] = [2.5, 12.0, 24.0, 25.0, 48.0];
/// So near is the scale of a CAD drawing. 25 and 25.4 are three times as far apart.
const NEAR: f64 = 0.005;

fn near(a: f64, b: f64) -> bool {
    (a / b - 1.0).abs() < NEAR
}

/// The true length for one on the paper, when a point is so long in this unit.
fn to(per_point: f64, unit: Unit) -> f64 {
    per_point * 72.0 / if unit == Unit::Inch { 1.0 } else { 25.4 }
}

fn named(per_point: f64, unit: Unit) -> Option<String> {
    let to = to(per_point, unit);
    USUAL.iter().find_map(|n| match () {
        () if near(to, *n) => Some(format!("1:{n}")),
        () if near(1.0 / to, *n) => Some(format!("{n}:1")),
        () => None,
    })
}

/// The one unit in which the lines have a usual scale, and that scale. None: in both or in neither.
pub fn usual(per_point: f64) -> Option<(Unit, String)> {
    match [Unit::Mm, Unit::Inch].map(|unit| named(per_point, unit)) {
        [Some(at), None] => Some((Unit::Mm, at)),
        [None, Some(at)] => Some((Unit::Inch, at)),
        _ => None,
    }
}

/// Do the lines have a scale that somebody could have used in this unit, and none in the other one?
fn only_in(per_point: f64, unit: Unit) -> bool {
    let can_be = |unit: Unit| {
        let seldom = SELDOM.iter().any(|n| near(to(per_point, unit), *n));
        seldom || named(per_point, unit).is_some()
    };
    let other = match unit {
        Unit::Mm => Unit::Inch,
        Unit::Inch => Unit::Mm,
    };
    can_be(unit) && !can_be(other)
}

/// Do the numbers alone show their unit clearly (#188)? 12 and 130 do, and .250 and 3/8, unless the lines have a scale only in the
/// other unit. `is_strong`: they are such ones. 0.250 can be mm too, so there all lines have to be drawn at a usual scale.
pub fn is_clear(unit: Unit, is_strong: bool, scale: &Scale) -> bool {
    let by = scale.per_point.filter(|_| scale.fit > 1);
    if is_strong {
        let other = match unit {
            Unit::Mm => Unit::Inch,
            Unit::Inch => Unit::Mm,
        };
        return !by.is_some_and(|by| only_in(by, other));
    }
    let its = by.filter(|_| scale.fit == scale.of).and_then(usual);
    its.is_some_and(|(its, _)| its == unit)
}

#[cfg(test)]
mod tests {
    use super::super::scale::State;
    use super::{Scale, Unit, is_clear, only_in, usual};

    #[test]
    fn numbers_that_can_be_mm_too_need_all_lines() {
        let inch = 1.0 / 72.0;
        let scale = |per_point, fit, of| Scale {
            state: State::Lines,
            unit: None,
            per_point: Some(per_point),
            per_words: None,
            said: None,
            unsure: Vec::new(),
            fit,
            of,
            ratio: None,
            not: Vec::new(),
        };
        let weak = |s: &Scale| is_clear(Unit::Inch, false, s);
        assert!(weak(&scale(inch / 2.0, 2, 2)));
        assert!(
            !weak(&scale(inch / 2.0, 2, 3)),
            "one line says something else"
        );
        assert!(!weak(&scale(inch / 2.0, 1, 1)), "one length alone");
        assert!(!weak(&scale(inch / 1.9, 2, 2)), "no usual scale");
        assert!(!weak(&scale(inch * 25.4, 2, 2)), "a usual one in mm");
        let strong = |s: &Scale| is_clear(Unit::Mm, true, s);
        assert!(strong(&scale(inch / 1.9, 2, 3)));
        assert!(!strong(&scale(inch * 25.0, 2, 3)));
    }

    #[test]
    fn a_scale_is_usual_in_one_unit() {
        let (mm, inch) = (25.4 / 72.0, 1.0 / 72.0);
        assert_eq!(usual(mm), Some((Unit::Mm, "1:1".into())));
        assert_eq!(usual(inch / 2.0), Some((Unit::Inch, "2:1".into())));
        // Printed smaller, and 1:25 in inches: neither is a sign, and the second one is a doubt.
        assert_eq!(usual(mm / 0.94), None);
        assert_eq!(usual(inch * 25.0), None);
        assert!(only_in(inch * 25.0, Unit::Inch) && !only_in(inch * 25.0, Unit::Mm));
        assert!(only_in(mm, Unit::Mm) && !only_in(mm, Unit::Inch));
        assert!(
            ![Unit::Mm, Unit::Inch]
                .iter()
                .any(|u| only_in(mm / 0.94, *u))
        );
    }
}
