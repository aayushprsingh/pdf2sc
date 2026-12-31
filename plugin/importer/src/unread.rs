//! Texts of the sheet that were not read as a size and can be one.
//! Provenance: original code.

use crate::thick::is_thickness;
use pdf2sc_reader::sizes::{Aside, Topic};

/// Texts that are in no size, and can be the one that a part lacks: a number with a letter in the place of a digit (5.0O0), or how
/// thick it is. The number of a note (2.), a date and a plain number of a table are none.
pub fn unread(asides: &[Aside]) -> Vec<String> {
    let mut out = Vec::new();
    for a in asides {
        let is_note = a.topic == Topic::Notes;
        if !is_note && a.topic != Topic::Marks {
            continue;
        }
        let texts = a.each.iter().map(|e| &e[0]);
        let texts = texts.filter(|t| is_thickness(t) || is_like_a_number(t, is_note));
        out.extend(texts.cloned());
    }
    out
}

/// `plain`: also one without a wrong letter.
fn is_like_a_number(text: &str, plain: bool) -> bool {
    const WRONG: &str = "OQILSBZ?";
    let text = text.trim().to_uppercase();
    let number = text.trim_end_matches(['.', ')']);
    let is_listed = number.len() < text.len() && number.chars().all(|c| c.is_ascii_digit());
    let is_date = text.matches('/').count() > 1;
    let is_known = |c: char| {
        c.is_ascii_digit() || WRONG.contains(c) || "R\u{d8}.,/+-\u{b1}\u{b0}\"' ()".contains(c)
    };
    text.contains(|c: char| c.is_ascii_digit())
        && text.chars().all(is_known)
        && !is_listed
        && !is_date
        && (plain || text.contains(|c| WRONG.contains(c)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_number_that_was_not_read_as_a_size_is_found() {
        let of = |topic, text: &str| {
            unread(&[Aside {
                topic,
                text: String::new(),
                each: vec![[text.into(), String::new()]],
            }])
        };
        for text in [
            "5.0O0",
            "1O",
            "8?",
            "\u{d8}1O",
            "3 I/2",
            "8 THK",
            ".25 THICK",
        ] {
            assert_eq!(of(Topic::Notes, text), [text]);
            assert_eq!(of(Topic::Marks, text), [text]);
        }
        assert_eq!(of(Topic::Notes, "12"), ["12"]);
        assert!(of(Topic::Marks, "12").is_empty(), "a table has many");
        for text in [
            "2.",
            "10.",
            "3)",
            "2/28/2013",
            "DOD-STD-00100D(AR)",
            "BREAK SHARP EDGES 0.5 MAX",
            "SOS",
            "THICK COAT",
        ] {
            assert!(of(Topic::Notes, text).is_empty(), "{text}");
        }
    }
}
