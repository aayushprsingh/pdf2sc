//! A size that reads well and can not be meant as it stands (#310): a limit as large as the size, a fraction that has lost its
//! blank, a tolerance at a size for reference, a length that goes through. Each gets a mark, and none is mended by a guess.
//! Provenance: original code. A circle has 2π radians, so an angle in radians is below 6.3:
//! en.wikipedia.org/wiki/Radian. The numbers of steels, 1. and four digits: en.wikipedia.org/wiki/SAE_304_stainless_steel
//! names 1.4301.

use super::Unit;
use super::doubt::Doubt;
use super::odd::Odd;
use super::pattern::patterns;
use super::reading::{Reading, Sort};

/// Below a full circle in radians.
const TURN: f64 = 6.3;
/// The parts of an inch that a scale has.
const PARTS: [u32; 7] = [2, 4, 8, 16, 32, 64, 128];
/// The word that makes a bare number a hole, while no line says more.
const THRU: &str = "THRU";

patterns! {
    /// 12-29-2026: two whole numbers with the same sign and nothing between them are no two limits.
    GLUED = new(r"^(?:-\d+-\d+|\+\d+\+\d+)$");
    ZEROS = new(r"(?:^|[±+ /-])0\d+(?![\d.,])");
    FRACTION = new(r"^(\d+)/(\d+)$");
    STEEL = new(r"^1\.\d{{4}}$");
    /// A dozen or less: more of one thing are seldom counted in brackets, and (25) is a size for reference.
    COUNT = new(r"^\((?:\d|1[0-2])\)$");
    RADIANS = new(r"\d ?rad\.?$");
    THROUGH = new(r"THRU");
    /// 6X 20° (=120°): equal turns and what they make together.
    TURNS = new(r"^((\d{{1,3}}) ?[X×] ?([\d.,]+) ?°) ?(\(? ?= ?([\d.,]+) ?°? ?\)?)$");
}

/// Is this, behind a number, a date and no tolerance?
pub fn is_glued(limits: &str) -> bool {
    GLUED.is(limits)
}

/// The tolerance that was read, as it is written: a limit that cannot be meant takes it away.
pub fn limits(read: &mut Reading, written: &str) {
    let Some(limits) = read.tolerance else {
        return;
    };
    // With its lower limit the size is zero or less. A small round with +.01 as large as itself can be meant.
    let large = read.sort != Sort::Angle && read.value.is_some_and(|v| v + limits.lower <= 0.0);
    let odd = match (ZEROS.is(written), large) {
        (true, _) => Odd::ZerosInFront,
        (_, true) => Odd::LargeLimit,
        _ => return,
    };
    read.tolerance = None;
    read.word(written);
    read.doubt(Doubt::Odd(odd));
}

/// 11/2 can be 1 1/2, 115/16 can be 1 15/16 or 11 5/16.
fn with_blank(top: &str, bottom: u32) -> Vec<String> {
    let cuts = (1..top.len()).filter_map(|at| {
        let (whole, part) = top.split_at(at);
        let n: u32 = part.parse().ok().filter(|_| !part.starts_with('0'))?;
        (n < bottom).then(|| format!("{whole} {part}/{bottom}"))
    });
    cuts.collect()
}

fn fraction(read: &mut Reading, number: &str) {
    let Some(m) = FRACTION.find(number) else {
        return;
    };
    let part = |i: usize| m.group(i).unwrap_or_default();
    let (top, Ok(bottom)) = (part(1), part(2).parse::<u32>()) else {
        return;
    };
    if !PARTS.contains(&bottom) {
        return read.doubt(Doubt::Odd(Odd::NoSuchPart));
    }
    let others = with_blank(&top, bottom);
    if top.parse().is_ok_and(|t: u32| t > bottom) && !others.is_empty() {
        read.others.extend(others);
        read.doubt(Doubt::Odd(Odd::LostBlank));
    }
}

/// `inner`: the text as the drawing has it, without its brackets; `number`: its number alone; `behind`: the words behind it, in
/// capital letters; `unit`: that of the sheet.
pub fn check(
    read: &mut Reading,
    whole: &str,
    inner: &str,
    number: &str,
    behind: &str,
    unit: Option<Unit>,
) {
    if read.sort == Sort::Length && !read.signed && THROUGH.is(behind) {
        // It is mostly a hole that goes through, so the sign for the diameter is missing. `at_line` has the slot.
        read.sort = Sort::Diameter;
        read.signed = true;
        read.text.insert(0, 'Ø');
        read.doubt(Doubt::ByWord(THRU.into()));
    }
    if read.reference && read.tolerance.is_some() {
        read.doubt(Doubt::Odd(Odd::ReferenceWithLimits));
    }
    if read.sort != Sort::Angle {
        fraction(read, number);
    }
    let metric = unit.or(read.unit) != Some(Unit::Inch);
    if metric && STEEL.is(whole) {
        read.doubt(Doubt::Odd(Odd::SteelNumber));
    }
    if COUNT.is(whole) {
        read.doubt(Doubt::Odd(Odd::CountOrReference));
    }
    let small = read.value.is_some_and(|v| v < TURN);
    if metric && small && read.sort == Sort::Radius && RADIANS.is(inner) {
        read.doubt(Doubt::Odd(Odd::Radians));
    }
}

/// Takes the guess by THRU back: the size is what its text says without it. The answer is where the guess stood among the doubts.
pub fn unguess(read: &mut Reading) -> Option<usize> {
    let by_word = |d: &Doubt| matches!(d, Doubt::ByWord(w) if w == THRU);
    let at = read.doubts.iter().position(by_word)?;
    read.doubts.remove(at);
    read.text.remove(0);
    read.sort = Sort::Length;
    read.signed = false;
    Some(at)
}

/// 10 THRU at a dimension line and at no circle: a slot or a window goes through too, so the length stays a length. It can still be
/// a hole that is seen from its side, and that is asked.
pub fn at_line(read: &mut Reading) {
    let round = read.text.clone();
    if let Some(at) = unguess(read) {
        read.doubts.insert(at, Doubt::Odd(Odd::SlotOrHole));
        read.others.push(round);
    }
}

/// The parts of equal turns with their sum: the turns as a size with its count, the sum as it is written, and whether it is
/// the count times the angle.
pub fn turns(up: &str) -> Option<(String, String, bool)> {
    let m = TURNS.find(up)?;
    let number = |i: usize| super::value::plain(&m.group(i)?);
    let (n, each, sum) = (number(2)?, number(3)?, number(5)?);
    let adds_up = (n * each - sum).abs() < 1e-6 * sum.max(1.0);
    Some((m.group(1)?, m.group(4)?, adds_up))
}

#[cfg(test)]
mod tests {
    use super::{Doubt, Odd, Reading, Sort, check, is_glued, limits, turns, with_blank};
    use crate::sizes::Unit;
    use crate::sizes::value::Tolerance;

    fn read(value: f64, upper: f64, lower: f64, written: &str) -> Reading {
        let mut read = Reading::new(Sort::Length, "");
        read.value = Some(value);
        read.tolerance = Some(Tolerance { upper, lower });
        limits(&mut read, written);
        read
    }

    #[test]
    fn a_limit_that_cannot_be_meant_is_not_taken() {
        for (value, upper, lower, written, odd) in [
            (0.5, 5.0, -5.0, "±005", Odd::ZerosInFront),
            (0.5, 0.005, 0.0, "+.005 -000", Odd::ZerosInFront),
            (0.5, 0.5, -0.5, "±.5", Odd::LargeLimit),
            (0.5, 5.0, -5.0, "±5", Odd::LargeLimit),
            (12.0, -29.0, -2026.0, "-29 -2026", Odd::LargeLimit),
        ] {
            let read = read(value, upper, lower, written);
            assert_eq!(read.doubts, [Doubt::Odd(odd)], "{written}");
            assert_eq!(read.tolerance, None, "{written}");
        }
        // The same limits at a larger size, a zero before a point, a zero alone, and an upper limit as large as a small size stay.
        for (value, upper, lower, written) in [
            (50.0, 5.0, -5.0, "±5"),
            (0.5, 0.05, -0.05, "±0.05"),
            (0.5, 0.005, 0.0, "+.005 -.000"),
            (25.0, 0.1, 0.0, "+0.1 0"),
            (0.6, 0.5, -0.5, "±.5"),
            (0.01, 0.01, 0.0, "+.01 0"),
        ] {
            let read = read(value, upper, lower, written);
            assert_eq!(read.doubts, [], "{written}");
            assert!(read.tolerance.is_some(), "{written}");
        }
        let mut angle = Reading::new(Sort::Angle, "");
        (angle.value, angle.tolerance) = (
            Some(1.0),
            Some(Tolerance {
                upper: 1.0,
                lower: -1.0,
            }),
        );
        limits(&mut angle, "±1°");
        assert!(angle.tolerance.is_some() && angle.doubts.is_empty());
    }

    #[test]
    fn a_date_is_no_tolerance() {
        for text in ["-29-2026", "-12-29", "-14-42", "+1+2"] {
            assert!(is_glued(text), "{text}");
        }
        for text in ["-0.1-0.2", "-.005-.010", "+2-1", "-1 -2", "-1/-2", "-29"] {
            assert!(!is_glued(text), "{text}");
        }
    }

    fn checked(whole: &str, number: &str, sort: Sort, unit: Unit) -> Reading {
        let mut read = Reading::new(sort, number);
        read.value = super::super::value::value(number).ok();
        let inner = whole.trim_matches(['(', ')']);
        let behind = inner
            .strip_prefix(number)
            .unwrap_or_default()
            .to_uppercase();
        check(&mut read, whole, inner, number, &behind, Some(unit));
        read
    }

    #[test]
    fn a_fraction_that_lost_its_blank_says_what_else_it_is() {
        assert_eq!(with_blank("11", 2), ["1 1/2"]);
        assert_eq!(with_blank("115", 16), ["1 15/16", "11 5/16"]);
        assert_eq!(with_blank("20", 4), [] as [&str; 0]);
        for (text, odd) in [
            ("11/2", Odd::LostBlank),
            ("21/4", Odd::LostBlank),
            ("3/7", Odd::NoSuchPart),
            ("1/10", Odd::NoSuchPart),
        ] {
            let read = checked(text, text, Sort::Length, Unit::Inch);
            assert_eq!(read.doubts, [Doubt::Odd(odd)], "{text}");
        }
        // Usual fractions, also above one, and the same digits as a decimal.
        for text in ["1/2", "13/16", "3/2", "9/8", "63/64", "11.2", "1 1/2"] {
            let read = checked(text, text, Sort::Length, Unit::Inch);
            assert_eq!(read.doubts, [], "{text}");
        }
        assert_eq!(checked("3/7", "3/7", Sort::Angle, Unit::Inch).doubts, []);
    }

    #[test]
    fn a_number_that_can_be_something_else_asks() {
        let odd = |o: Odd| vec![Doubt::Odd(o)];
        assert_eq!(
            checked("1.4301", "1.4301", Sort::Length, Unit::Mm).doubts,
            odd(Odd::SteelNumber)
        );
        assert_eq!(
            checked("(4)", "4", Sort::Length, Unit::Mm).doubts,
            odd(Odd::CountOrReference)
        );
        assert_eq!(
            checked("(12)", "12", Sort::Length, Unit::Inch).doubts,
            odd(Odd::CountOrReference)
        );
        assert_eq!(
            checked("0.6 rad", "0.6", Sort::Radius, Unit::Mm).doubts,
            odd(Odd::Radians)
        );
        // On a sheet in inches four decimals are usual, and other numbers of this look are sizes.
        for (whole, number, sort, unit) in [
            ("1.4301", "1.4301", Sort::Length, Unit::Inch),
            ("1.430", "1.430", Sort::Length, Unit::Mm),
            ("2.4301", "2.4301", Sort::Length, Unit::Mm),
            ("(4.5)", "4.5", Sort::Length, Unit::Mm),
            ("(125)", "125", Sort::Length, Unit::Mm),
            ("(25)", "25", Sort::Length, Unit::Mm),
            ("(13)", "13", Sort::Length, Unit::Mm),
            ("4", "4", Sort::Length, Unit::Mm),
            ("12 rad", "12", Sort::Radius, Unit::Mm),
            ("0.6 RAD", "0.6", Sort::Radius, Unit::Mm),
            ("0.6 rad", "0.6", Sort::Radius, Unit::Inch),
        ] {
            assert_eq!(
                checked(whole, number, sort, unit).doubts,
                [],
                "{whole} {unit}"
            );
        }
    }

    #[test]
    fn a_length_that_goes_through_is_a_hole_with_a_mark() {
        let read = checked(".250 THRU", ".250", Sort::Length, Unit::Inch);
        assert_eq!(read.sort, Sort::Diameter);
        assert_eq!(read.text, "Ø.250");
        assert_eq!(read.doubts, [Doubt::ByWord("THRU".into())]);
        let mut round = Reading::new(Sort::Diameter, "Ø.250");
        round.signed = true;
        check(
            &mut round,
            "Ø.250 THRU",
            "Ø.250 THRU",
            ".250",
            " THRU",
            None,
        );
        assert_eq!(round.doubts, []);
        assert_eq!(
            checked(".250 TYP", ".250", Sort::Length, Unit::Inch).doubts,
            []
        );
    }

    #[test]
    fn equal_turns_have_their_sum() {
        let parts = |t: &str| turns(t);
        assert_eq!(
            parts("6X 20° (=120°)"),
            Some(("6X 20°".into(), "(=120°)".into(), true))
        );
        assert_eq!(
            parts("3X 40° = 120°"),
            Some(("3X 40°".into(), "= 120°".into(), true))
        );
        assert_eq!(
            parts("8 × 22,5° (= 180°)"),
            Some(("8 × 22,5°".into(), "(= 180°)".into(), true))
        );
        assert_eq!(parts("6X 20° (=100°)").map(|p| p.2), Some(false));
        for text in ["6X 20°", "6 X 20° TYP", "6X 20 (=120)", "20° (=120°)"] {
            assert_eq!(parts(text), None, "{text}");
        }
    }
}
