//! Which way a thread winds, by the words of its note: `M10 LH`, `1/4-20 UNC L.H.`, `LEFT HAND M10`. Nothing written means right-hand.
//! Provenance: original code; the rule is ISO 6410-1:1993, 4.4, as `tests/charts/STANDARDS.md` has it.

const LEFT: [&str; 6] = [
    "LEFT HANDED",
    "LEFT-HANDED",
    "LEFT HAND",
    "LEFT-HAND",
    "L.H",
    "LH",
];
const RIGHT: [&str; 6] = [
    "RIGHT HANDED",
    "RIGHT-HANDED",
    "RIGHT HAND",
    "RIGHT-HAND",
    "R.H",
    "RH",
];

/// Where one of these words stands alone, from and to.
fn found(up: &str, words: &[&str]) -> Option<(usize, usize)> {
    let is_letter = |c: Option<char>| c.is_some_and(char::is_alphanumeric);
    words.iter().find_map(|word| {
        let mut all = up.match_indices(word);
        let (at, _) = all.find(|(at, _)| {
            let end = at + word.len();
            !is_letter(up[..*at].chars().next_back()) && !is_letter(up[end..].chars().next())
        })?;
        Some((at, at + word.len()))
    })
}

/// Is it a left-hand thread? And the note without the words about it, so that they stand in the way of nothing.
pub fn hand(note: &str) -> (bool, String) {
    let (mut rest, mut left) = (note.to_string(), false);
    for (words, is_left) in [(&LEFT, true), (&RIGHT, false)] {
        // The letters of the words are plain ones, so the places in both texts are the same.
        while let Some((from, to)) = found(&rest.to_ascii_uppercase(), words) {
            let to = to + usize::from(rest[to..].starts_with('.'));
            rest.replace_range(from..to, " ");
            left |= is_left;
        }
    }
    (left, rest)
}

/// Is this the note of a left-hand thread?
pub fn is_left(note: &str) -> bool {
    hand(note).0
}

#[cfg(test)]
mod tests {
    use super::{hand, is_left};

    #[test]
    fn a_left_hand_thread_is_known_by_its_words() {
        for note in [
            "M10 LH",
            "M10-LH",
            "M10 LH THRU",
            "m10 lh",
            "M10 L.H.",
            "M10 LEFT HAND",
            "M10 Left-Hand THREAD",
            "LH M10",
            "1/4-20 UNC-2B-LH",
            "M10 (LH)",
            "Ø10 ↧12 LH",
        ] {
            assert!(is_left(note), "{note}");
        }
        for note in [
            "M10",
            "M10 RH",
            "M10 RIGHT HAND",
            "M10 6H",
            "M10 ALH",
            "M10 LEFT",
        ] {
            assert!(!is_left(note), "{note}");
        }
        assert_eq!(hand("M10 L.H. THRU").1, "M10   THRU");
    }
}
