//! One length as two numbers, in mm and in inches: which of the two can be the other one, converted?
//! Provenance: original code. The arithmetic is that one inch is 25.4 mm; the rule is in docs/decisions/201-ends-and-units.md.

use super::Unit;
use super::value;

pub const INCH: f64 = 25.4;
/// Two numbers that are farther than this from 25.4 to 1 are no pair with a slip, but two other things. A point at the wrong place
/// makes 10.
const FAR: f64 = 12.0;

/// A number as it is written.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Written {
    pub value: f64,
    /// One in its last place: 0.01 for 0.63. A fraction is exact, and has 0.
    pub last: f64,
}

impl Written {
    /// Of the first number in a text: 4.5 of Ø4.5 in. or of [4.5].
    pub fn of(text: &str) -> Option<Self> {
        let is = |c: char| c.is_ascii_digit() || matches!(c, '.' | ',' | '/' | '⁄' | ' ');
        let begins = |c: char| c.is_ascii_digit() || matches!(c, '.' | ',');
        let text = &text[text.find(begins)?..];
        let text = &text[..text.find(|c| !is(c)).unwrap_or(text.len())];
        let text = text.trim_end();
        let value = value::value(text).ok()?;
        let places = text.split_once(['.', ',']).map_or(0, |(_, p)| p.len());
        let last = match text.contains(['/', '⁄']) {
            true => 0.0,
            false => 10_f64.powi(-(places.min(12) as i32)),
        };
        Some(Self { value, last })
    }
}

/// The two numbers of one size.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Two {
    pub mm: Written,
    pub inch: Written,
}

impl Two {
    /// `a` is in this unit, and `b` in the other one.
    pub fn new(a: Written, unit: Unit, b: Written) -> Self {
        let (mm, inch) = match unit {
            Unit::Mm => (a, b),
            Unit::Inch => (b, a),
        };
        Self { mm, inch }
    }

    /// How far they are apart, in mm.
    pub fn apart(&self) -> f64 {
        (self.mm.value - INCH * self.inch.value).abs()
    }

    /// Can the other number be the one in `unit`, converted, and rounded or cut off? Then it is less than one of its last place
    /// away. 4.5 [115.3] is so when 115.3 was converted, and not when 4.5 was.
    pub fn comes_from(&self, unit: Unit) -> bool {
        let (off, last) = match unit {
            Unit::Inch => (self.apart(), self.mm.last),
            Unit::Mm => (self.apart() / INCH, self.inch.last),
        };
        off < last - 1e-9 || off < 1e-9
    }

    /// The same as a person checks it. A fraction is never rounded: of 15.9 [5/8] the 15.9 is, whichever of the two counts. A
    /// whole inch is seldom rounded either: 40 mm over 1" are two sizes.
    pub fn agrees(&self, unit: Unit) -> bool {
        let (is_fraction, is_whole) = (self.inch.last == 0.0, self.inch.last == 1.0);
        if is_whole && self.apart() > 0.01 * self.mm.value {
            return false;
        }
        self.comes_from(unit) || (is_fraction && self.comes_from(Unit::Inch))
    }

    /// Are they near enough to be one size at all, perhaps with a slip in one of the two?
    pub fn is_near(&self) -> bool {
        let by = self.mm.value / self.inch.value / INCH;
        by < FAR && by * FAR > 1.0
    }
}

#[cfg(test)]
mod tests {
    use super::{Two, Unit, Written};

    fn two(mm: &str, inch: &str) -> Two {
        let of = |t| Written::of(t).expect("a number");
        Two::new(of(mm), Unit::Mm, of(inch))
    }

    #[test]
    fn the_other_number_is_converted_to_its_last_digit() {
        for (mm, inch) in [
            ("114.3", "4.5"),
            ("114", "4.500"),
            ("6.35", ".25"),
            ("6", ".25"),
            // Cut off and not rounded: .283 is 7.188.
            ("7.18", ".283"),
        ] {
            assert!(two(mm, inch).agrees(Unit::Inch), "{mm} {inch}");
        }
        for (mm, inch) in [
            ("120", "4.724"),
            ("120", "4.72"),
            ("30", "1.2"),
            ("15.9", "5/8"),
        ] {
            assert!(two(mm, inch).agrees(Unit::Mm), "{mm} {inch}");
        }
    }

    #[test]
    fn a_slip_agrees_no_more() {
        assert!(!two("115.3", "4.5").agrees(Unit::Inch));
        assert!((two("115.3", "4.5").apart() - 1.0).abs() < 1e-9);
        for inch in ["4.734", "4.729", "4.274", "1"] {
            assert!(!two("120", inch).agrees(Unit::Mm), "{inch}");
        }
        assert!(!two("40", "1").agrees(Unit::Mm), "a whole inch");
    }

    /// 4.72 in is 119.89 mm, and 120 mm is 4.72 in.
    #[test]
    fn the_sum_can_go_one_way_only() {
        let size = two("120.0", "4.72");
        assert!(size.comes_from(Unit::Mm) && !size.comes_from(Unit::Inch));
        let size = two("113.4", "4.463");
        assert!(size.comes_from(Unit::Inch) && !size.comes_from(Unit::Mm));
        let exact = two("12.7", ".5");
        assert!(exact.comes_from(Unit::Inch) && exact.comes_from(Unit::Mm));
    }
}
