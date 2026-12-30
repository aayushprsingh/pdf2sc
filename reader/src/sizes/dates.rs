//! Dates: 2026-12-29, 12/29/26, 29.12.2026, 3-14-42, 29 DEC 2026, also behind a word such as DATE. None of their numbers is a size.
//! Provenance: original code.

use super::letters::tidy;
use super::pattern::patterns;
use super::threads::threads;

patterns! {
    LEAD = any_case(r"^(?:DATE|DATUM|DRAWN|DRN|CHECKED|CHKD|APPROVED|ISSUED|RELEASED)\b[:.]? ?");
    NUMBERS = new(r"^(\d{{1,4}}) ?([-./]) ?(\d{{1,2}}) ?([-./]) ?(\d{{2}}|\d{{4}})$");
    IN_WORDS = any_case(r"^(?:\d{{1,2}}[. -]{{0,2}})?(?:JAN|FEB|MAR|APR|MAY|JUNE?|JULY?|AUG|SEPT?|OCT|NOV|DEC)[A-Z]*[. -]{{0,2}}(?:\d{{1,2}}(?:ST|ND|RD|TH)?,? ?)?(?:'?\d{{2}}|(?:19|20)\d{{2}})$");
}

/// A day and a month, in one order or the other.
fn is_day(a: u32, b: u32) -> bool {
    let day = 1..=31;
    a.min(b) >= 1 && a.min(b) <= 12 && day.contains(&a) && day.contains(&b)
}

/// Is all of the text a date? 1-1/16 is none, and 2-10-32 can be two threads: with dashes a short year must be no usual pitch.
pub fn is_date(text: &str) -> bool {
    let all = tidy(text);
    let own = LEAD.without(&all);
    if IN_WORDS.is(&own) {
        return true;
    }
    let Some(m) = NUMBERS.find(&own) else {
        return false;
    };
    let part = |i: usize| m.group(i).unwrap_or_default();
    let number = |i: usize| part(i).parse::<u32>().unwrap_or(0);
    let (first, last) = (part(1).len(), part(5).len());
    if part(2) != part(4) {
        return false;
    }
    match (first, last) {
        (4, 2) => is_day(number(3), number(5)) && number(3) <= 12,
        (1..=2, 4) => is_day(number(1), number(3)),
        (1..=2, 2) => {
            let pair = format!("{}-{}", part(3), part(5));
            let lead = own.len() < all.len();
            is_day(number(1), number(3)) && (lead || part(2) != "-" || threads(&pair).is_none())
        }
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::is_date;

    #[test]
    fn a_day_with_its_year_is_a_date() {
        for text in [
            "2026-12-29",
            "12-29-2026",
            "12/29/26",
            "3/8/26",
            "29.12.2026",
            "3-14-42",
            "DATE: 12/29/26",
            "DRAWN 3-14-42",
            "29 DEC 2026",
            "DEC. 29, 2026",
        ] {
            assert!(is_date(text), "{text}");
        }
    }

    #[test]
    fn what_can_be_a_size_is_none() {
        for text in [
            "2-10-32",
            "1-1/16",
            "1-1/2",
            "12-45",
            "40-50-60",
            "1.2.3",
            "3/8-16",
            "2026",
            "100-25-10",
            "MAX 12",
        ] {
            assert!(!is_date(text), "{text}");
        }
    }
}
