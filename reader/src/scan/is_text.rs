//! Whether a row of signs is a text at all, or lines that look like one: dashes, the ends of a hatching, an arrow, the cross of a hole.
//! Provenance: original code.

use super::net::NONE;
use super::text::{LEAST, SURE};

/// So sure is one sign that stands alone and on its side.
const SURE_ALONE: f32 = 0.99;
/// A ring of any size reads as one of these: a hole does.
const RINGS: &str = "0OoDQCcGU()°.-|";

/// `signs`: each with how sure it is. `sideways`: the row runs up or down the sheet.
pub fn is_text(signs: &[(char, f32)], sideways: bool) -> bool {
    let read = signs.iter().filter(|s| s.0 != NONE && s.1 >= LEAST);
    let known = read.clone().filter(|s| s.0.is_alphanumeric()).count();
    // A bar alone is a dash of a line, and where most is no sign, nothing is.
    let ring = signs.iter().all(|s| RINGS.contains(s.0));
    // One or two letters on their side are the ends of a hatching.
    let digit = signs.iter().any(|s| s.0.is_ascii_digit());
    let hatched = sideways && !digit && known < 3;
    // One stroke or letter alone, and not sure, is more often the end of a line than a text.
    // On its side it is that, or an arrow, also when it looks like a digit.
    let stray = matches!(signs, [(c, sure)] if *sure < SURE && !('2'..='9').contains(c)
        || sideways && *sure < SURE_ALONE);
    // The center cross of a small hole is a stroke between two dashes. A letter there is the old mark of a datum.
    let letter = signs.iter().any(|s| s.0.is_alphabetic());
    let cross = matches!(signs, [('-', _), _, .., ('-', _)]) && !letter;
    !(cross || stray || known == 0 || 2 * read.count() <= signs.len() || ring || hatched)
}

#[cfg(test)]
mod tests {
    use super::is_text;

    fn sure(text: &str) -> Vec<(char, f32)> {
        text.chars().map(|c| (c, 1.0)).collect()
    }

    #[test]
    fn the_cross_of_a_hole_is_no_text_and_the_mark_of_a_datum_is_one() {
        assert!(!is_text(&sure("-3-"), false));
        assert!(!is_text(&sure("-1-"), true));
        assert!(is_text(&sure("-A-"), false));
        assert!(is_text(&sure("3-4"), false));
    }

    #[test]
    fn one_sign_on_its_side_has_to_be_surer() {
        assert!(is_text(&[('7', 0.98)], false));
        assert!(!is_text(&[('7', 0.98)], true));
        assert!(is_text(&[('7', 0.995)], true));
    }

    #[test]
    fn dashes_rings_and_hatching_are_no_text() {
        assert!(!is_text(&sure("|"), false));
        assert!(!is_text(&sure("O"), false));
        assert!(!is_text(&sure("ZZ"), true));
        assert!(is_text(&sure("THRU"), true));
    }
}
