//! What a note of the sheet says about all of its sizes. Only a sentence that is known as a whole is taken; one that is known in part
//! never leaves a size with a tolerance that it may not have.
//! Provenance: original code; that a note can make all sizes without a tolerance basic: ASME Y14.5-2009, as
//! `tests/charts/STANDARDS.md` has it.

use super::Size;
use super::areas::Why;
use super::doubt::{Doubt, Word};
use super::general::{General, Open, Question};
use super::letters::{tidy, upper};
use super::opposite::{Pair, pair_of};
use super::pattern::patterns;
use super::rows::Changes;
use super::run::Run;
use super::statement::LONG;

/// Rows of one sentence.
const ROWS: usize = 3;
const SIZES: &str = "(?:DIMENSIONS?|DIMS?|SIZES?)";
const UNLESS: &str = "UNLESS OTHERWISE (?:SPECIFIED|NOTED|STATED|SHOWN|INDICATED)[,:]?";
const NONE: &str = "(?:WITHOUT|WITH NO|HAVING NO) (?:A |ANY )?TOLERANCES?";
const ARE: &str = "(?:IS|ARE|SHALL BE|ARE TO BE|TO BE)(?: CONSIDERED| TAKEN)?(?: AS| TO BE)?";

patterns! {
    NUMBER_OF_NOTE = new(r"^\(?\d{{1,2}}[.)] ?(?=[^\d ])");
    /// A row below that belongs to the sentence above it, also when that could end there.
    GOES_ON = new(r"^(?:EXCEPT|ONLY|FOR|ON|OF|AT|IN|TO|FROM|IF|WHEN|WHERE|THAT|WHICH|LOCATING|UNLESS|AND|OR|BUT|WITH)\b");
    SENTENCE = new(r"[.;](?: |$)");
    WHICH = new(r"^(?:NOTES?:? )?(?:{UNLESS} )?(?:ALL |ANY )?(?:(?:UNTOLERANCED|NON-TOLERANCED) {SIZES}|{SIZES}(?: SHOWN| GIVEN)? {NONE}|{SIZES} NOT TOLERANCED)(?: SHOWN| GIVEN)?(?: ON THIS DRAWING)? {ARE} (?:BASIC|THEORETICALLY EXACT)(?: DIMENSIONS?)?$");
    /// All of them, but for those with a tolerance.
    ALL_BUT = new(r"^(?:ALL )?{SIZES} {ARE} BASIC UNLESS (?:OTHERWISE )?TOLERANCED$");
    /// It speaks of the same, and other words can limit it to some of the sizes.
    PLAIN = new(r"UNTOLERANCED|NON-TOLERANCED|NOT TOLERANCED|UNLESS (?:OTHERWISE )?TOLERANCED|{NONE}\b");
    BASIC = new(r"\bBASIC\b|THEORETICALLY EXACT");
    NOT_BASIC = new(r"\bNOT (?:\w+ )?(?:\w+ )?(?:BASIC|THEORETICALLY)");
}

/// A note that makes the sizes without a tolerance basic: the general tolerance of the sheet is not for them.
#[derive(Clone, Debug, PartialEq)]
pub struct Exact {
    pub text: String,
    /// It counts for all of them. Else it has words that can limit it to some, and nobody knows to which.
    pub all: bool,
}

/// What the notes say about all sizes of the sheet.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ByNote {
    pub exact: Option<Exact>,
    /// The sheet is for two parts, and one of them is drawn.
    pub pair: Option<Pair>,
    /// The texts that it was read from, by their number on the page.
    pub(super) from: Vec<usize>,
}

fn text_of(r: &Run) -> String {
    upper(&tidy(&r.text)).trim().to_string()
}

/// Is `low` the row below `up`, in the same column?
fn is_next(up: &Run, low: &Run) -> bool {
    let away = up.y - low.y;
    low.same_way(up)
        && away > 0.8 * up.size
        && away < 2.0 * up.size
        && (low.size - up.size).abs() < 0.15 * up.size
        && (low.x0 - up.x0).abs() < 4.0 * up.size
}

/// The rows from this one on that can be one note.
fn rows_from(first: usize, runs: &[Run], free: &[usize]) -> Vec<usize> {
    let mut rows = vec![first];
    while rows.len() < ROWS {
        let up = &runs[rows[rows.len() - 1]];
        let below = free.iter().find(|i| is_next(up, &runs[**i]));
        let below = below.filter(|i| !NUMBER_OF_NOTE.is(&text_of(&runs[**i])));
        let Some(below) = below else { break };
        rows.push(*below);
    }
    rows
}

/// Whether one sentence is known as a whole, or speaks of it with other words. None: it is about something else.
fn exact_of(sentence: &str) -> Option<bool> {
    if WHICH.is(sentence) || ALL_BUT.is(sentence) {
        return Some(true);
    }
    (PLAIN.is(sentence) && BASIC.is(sentence) && !NOT_BASIC.is(sentence)).then_some(false)
}

/// The sentences of a text, without the number of the note.
fn sentences(text: &str) -> Vec<String> {
    let ends = SENTENCE.replaced(&NUMBER_OF_NOTE.without(text), |_| "\n".into());
    let all = ends.split('\n').map(|s| s.trim().to_string());
    all.filter(|s| !s.is_empty()).collect()
}

fn exact(runs: &[Run], free: &[usize]) -> Option<(Exact, Vec<usize>)> {
    let mut part = None;
    for first in free {
        let rows = rows_from(*first, runs, free);
        let mut text = String::new();
        for (n, row) in rows.iter().enumerate() {
            text = format!("{text} {}", text_of(&runs[*row])).trim().into();
            let found = sentences(&text).into_iter();
            let Some((said, all)) = found
                .filter_map(|s| exact_of(&s).map(|all| (s, all)))
                .next()
            else {
                continue;
            };
            // A sentence that ends in its own row has nothing to do with the next one.
            let next = rows.get(n + 1).map(|i| text_of(&runs[*i]));
            let goes_on = !text.ends_with(['.', ';']) && next.is_some_and(|t| GOES_ON.is(&t));
            let got = |all| (Exact { text: said, all }, rows[..=n].to_vec());
            if all && !goes_on {
                return Some(got(true));
            }
            part = part.or_else(|| Some(got(false)));
        }
    }
    part
}

/// Whether nothing at the size says how exact it is. What was not understood there is no reason to call it basic.
fn is_plain(size: &Size) -> bool {
    let speaks = |d: &Doubt| {
        matches!(
            d,
            Doubt::Tolerance(_)
                | Doubt::MoreTolerances(_)
                | Doubt::OneLimit(_)
                | Doubt::TwoLimits(..)
                | Doubt::MaybeLimits(_)
                | Doubt::TwoSides(_)
                | Doubt::Fit(_)
                | Doubt::Word(Word::AtMost | Word::AtLeast)
        )
    };
    size.tolerance.is_none() && !size.reference && !size.doubts.iter().any(speaks)
}

/// Reads the notes and does what they say to the sizes. `others`: why a text is no size.
pub fn by_notes(
    runs: &[Run],
    others: &[Option<Why>],
    sizes: &mut [Size],
    general: &mut General,
) -> ByNote {
    let is_note = |w: Why| matches!(w, Why::Note | Why::Title | Why::Table);
    let mut free: Vec<usize> = (0..runs.len())
        .filter(|i| others[*i].is_some_and(is_note) && runs[*i].text.chars().count() < LONG)
        .collect();
    let texts: Vec<(usize, String)> = free.iter().map(|i| (*i, text_of(&runs[*i]))).collect();
    let mut out = ByNote::default();
    if let Some((pair, from)) = pair_of(&texts) {
        (out.pair, out.from) = (Some(pair), from);
    }
    if !texts.iter().any(|t| BASIC.is(&t.1)) {
        return out;
    }
    let changes = Changes::of(runs);
    free.retain(|i| !changes.has(runs, *i));
    let Some((exact, from)) = exact(runs, &free) else {
        return out;
    };
    if exact.all {
        let plain = sizes.iter_mut().filter(|s| is_plain(s));
        plain.for_each(|s| s.basic = true);
    } else if general.sure() {
        general.questions.push(Question {
            text: exact.text.clone(),
            why: Open::Limited,
            says: None,
            from: from.clone(),
        });
    } else {
        return out;
    }
    out.exact = Some(exact);
    out.from.extend(from);
    out
}

#[cfg(test)]
mod tests {
    use super::{exact_of, sentences};

    fn says(text: &str) -> Option<bool> {
        sentences(text).iter().find_map(|s| exact_of(s))
    }

    #[test]
    fn a_note_about_all_plain_sizes_is_known_as_a_whole() {
        for text in [
            "UNTOLERANCED DIMENSIONS ARE BASIC",
            "1. UNTOLERANCED DIMENSIONS ARE BASIC.",
            "3) ALL UNTOLERANCED DIMENSIONS SHOWN ARE CONSIDERED BASIC",
            "DIMENSIONS WITHOUT TOLERANCES ARE BASIC.",
            "ALL DIMENSIONS NOT TOLERANCED ARE TO BE BASIC DIMENSIONS",
            "UNLESS OTHERWISE SPECIFIED, UNTOLERANCED DIMENSIONS ARE BASIC",
            "ALL DIMENSIONS ARE BASIC UNLESS OTHERWISE TOLERANCED",
            "2. DEBURR ALL EDGES. DIMS WITHOUT A TOLERANCE ARE THEORETICALLY EXACT.",
        ] {
            assert_eq!(says(text), Some(true), "{text}");
        }
    }

    #[test]
    fn other_words_can_limit_it_and_a_not_turns_it_round() {
        for text in [
            "UNTOLERANCED DIMENSIONS LOCATING TRUE POSITION ARE BASIC",
            "UNTOLERANCED DIMENSIONS ARE BASIC EXCEPT HOLES",
        ] {
            assert_eq!(says(text), Some(false), "{text}");
        }
        for text in [
            "UNTOLERANCED DIMENSIONS ARE NOT BASIC",
            "BASIC DIMENSIONS PER ASME Y14.5",
            "TOLERANCES DO NOT APPLY TO BASIC DIMENSIONS",
            "UNTOLERANCED DIMENSIONS ±0.1",
        ] {
            assert_eq!(says(text), None, "{text}");
        }
    }
}
