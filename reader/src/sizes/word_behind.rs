//! What a word behind a number says about it, each with one plain sentence for the person. Moved out of doubt.rs, which holds
//! the doubts that carry it.
//! Provenance: the words are those of `web/page/read-words.js`, of this repository.

use std::fmt;

/// What a word behind a number says about it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Word {
    Typical,
    AtMost,
    AtLeast,
    Basic,
    Spaced,
    BoltCircle,
    Square,
    Ball,
}

impl fmt::Display for Word {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Typical => {
                "Typical (TYP): it counts for more places than this one. How many is not said."
            }
            Self::AtMost => "Only a limit (MAX): at most this size.",
            Self::AtLeast => "Only a limit (MIN): at least this size.",
            Self::Basic => "Basic size: the exact one, its tolerance stands elsewhere.",
            Self::Spaced => "Equally spaced: where the others stand is not read.",
            Self::BoltCircle => {
                "Of a bolt circle (B.C.): the circle through the middles of holes, not a hole."
            }
            Self::Square => "A square: this size counts both ways.",
            Self::Ball => "Of a ball (S).",
        })
    }
}
