//! A sheet for two parts of which only one is drawn: `-1 SHOWN, -2 OPPOSITE`. The other one is its mirror image.
//! Provenance: original code; how sheets write it: MIL-STD-100G:1997 and MIL-STD-12D:1981, as `tests/charts/STANDARDS.md` has them.

use super::pattern::patterns;

/// `-1`, `4711-2`, `LH`, `RIGHT HAND PART`.
const WHICH: &str = r"(?:PARTS? )?(?:[A-Z\d]{0,15}(?:- ?[A-Z\d]{1,6}){1,3}|L\.?H\.?|R\.?H\.?|(?:LEFT|RIGHT)[ -]HAND)(?: PARTS?)?";
const DRAWN: &str = r"(?:(?:IS|AS) ){0,2}(?:SHOWN|DRAWN)";
const OTHER: &str = r"(?:IS )?(?:THE )?(?:OPPOSITE|OPP\b\.?|MIRROR(?:ED)?(?! FINISH))(?:[ -]?(?:HAND|HND|HD|IMAGE))?\.?(?: OF {})?";
const BETWEEN: &str = r"(?: ?[,;:/.&]| AND)?";

patterns! {
    NUMBER_OF_NOTE = new(r"^\(?\d{{1,2}}[.)] ?(?=[^\d ])");
    IS_DRAWN = new(r"^(?<drawn>{WHICH}) {DRAWN}(?={BETWEEN}(?: |$)|[,;:/.])");
    IS_OTHER = new(r"^(?<other>{WHICH}) {}$", other());
    /// SHOWN: -1, OPPOSITE: -2.
    WORD_FIRST = new(r"^(?:AS )?(?:SHOWN|DRAWN) ?:? ?(?<drawn>{WHICH}){BETWEEN} (?:OPPOSITE|OPP\.?)(?: HAND)? ?:? ?(?<other>{WHICH})\.?$");
    BEHIND = new(r"^{BETWEEN} ?");
    /// It speaks of a second part, and does not say its number.
    NO_NAME = new(r"\b(?:OPPOSITE|OPP\.?)[ -]?(?:HAND|HND|HD)\b|\bMIRROR(?:ED)?[ -]IMAGE\b");
    NOT = new(r"\b(?:NOT?|WITHOUT)\b");
}

fn other() -> String {
    OTHER.replace("{}", WHICH)
}

/// Two parts on one sheet, as the sheet names them.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Pair {
    /// The one that is drawn, when the sheet says which.
    pub shown: Option<String>,
    /// Its mirror image, when it has a name.
    pub opposite: Option<String>,
    /// What the sheet says about them.
    pub text: String,
}

#[derive(Default)]
struct Said {
    shown: Vec<String>,
    opposite: Vec<String>,
    /// It speaks of a second part at all.
    second: bool,
}

fn add(to: &mut Vec<String>, name: Option<String>) -> bool {
    let Some(name) = name.map(|n| n.replace("- ", "-")) else {
        return false;
    };
    if !to.contains(&name) {
        to.push(name);
    }
    true
}

impl Said {
    /// Whether this text is about the two parts.
    fn take(&mut self, text: &str) -> bool {
        let text = NUMBER_OF_NOTE.without(text);
        if let Some(m) = WORD_FIRST.find(&text) {
            self.second = add(&mut self.opposite, m.named("other"));
            return add(&mut self.shown, m.named("drawn"));
        }
        let drawn = IS_DRAWN.find(&text);
        let rest = drawn.as_ref().map_or(text.clone(), |m| {
            BEHIND.without(&m.after()).trim().to_string()
        });
        let other = IS_OTHER.find(rest.trim_end_matches('.'));
        let no_name = other.is_none() && NO_NAME.is(&rest) && !NOT.is(&rest);
        // LH SHOWN, SCALE 1:2 is a text about something else.
        if other.is_none() && !no_name && (drawn.is_none() || !rest.is_empty()) {
            return false;
        }
        self.second |= other.is_some() || no_name;
        if let Some(m) = other {
            add(&mut self.opposite, m.named("other"));
        }
        add(&mut self.shown, drawn.and_then(|m| m.named("drawn")));
        true
    }
}

/// What these texts say about a second part, and which of them say it. `texts`: in capital letters.
pub fn pair_of(texts: &[(usize, String)]) -> Option<(Pair, Vec<usize>)> {
    let mut said = Said::default();
    let its: Vec<&(usize, String)> = texts.iter().filter(|t| said.take(&t.1)).collect();
    if !said.second {
        return None;
    }
    let name = |all: &[String]| (!all.is_empty()).then(|| all.join(", "));
    let words: Vec<&str> = its.iter().map(|t| t.1.as_str()).collect();
    let pair = Pair {
        shown: name(&said.shown),
        opposite: name(&said.opposite),
        text: words.join(" / "),
    };
    Some((pair, its.iter().map(|t| t.0).collect()))
}

#[cfg(test)]
mod tests {
    use super::pair_of;

    fn says(rows: &[&str]) -> Option<[String; 2]> {
        let rows = rows.iter().enumerate();
        let texts: Vec<(usize, String)> = rows.map(|(i, t)| (i, t.to_string())).collect();
        let (pair, _) = pair_of(&texts)?;
        Some([pair.shown, pair.opposite].map(Option::unwrap_or_default))
    }

    #[test]
    fn both_parts_have_their_names() {
        for (rows, shown, opposite) in [
            (&["-1 SHOWN, -2 OPPOSITE"][..], "-1", "-2"),
            (&["-1 SHOWN", "-2 OPPOSITE"], "-1", "-2"),
            (&["3. -1 AS SHOWN; -2 OPP HAND."], "-1", "-2"),
            (&["- 1 SHOWN / - 2 OPP."], "-1", "-2"),
            (
                &["4711-1 IS SHOWN AND 4711-2 IS OPPOSITE HAND"],
                "4711-1",
                "4711-2",
            ),
            (&["LH SHOWN, RH OPPOSITE"], "LH", "RH"),
            (
                &["RIGHT HAND PART SHOWN", "LEFT HAND PART MIRROR IMAGE"],
                "RIGHT HAND PART",
                "LEFT HAND PART",
            ),
            (&["SHOWN: -1, OPPOSITE: -2"], "-1", "-2"),
            (&["-2 IS THE MIRROR IMAGE OF -1"], "", "-2"),
            (
                &["-1 SHOWN", "-3 SHOWN", "-2 OPPOSITE", "-4 OPPOSITE"],
                "-1, -3",
                "-2, -4",
            ),
            (&["ALSO MAKE ONE OPPOSITE HAND"], "", ""),
        ] {
            let right = [shown, opposite].map(String::from);
            assert_eq!(says(rows), Some(right), "{rows:?}");
        }
    }

    #[test]
    fn other_texts_speak_of_no_second_part() {
        for text in [
            "-1 SHOWN",
            "HOLES ON OPPOSITE SIDE",
            "OPPOSITE END",
            "SECTION A-A SHOWN ROTATED",
            "DIMENSIONS SHOWN ARE IN MM",
            "MIRROR FINISH",
            "NO MIRROR IMAGE PART",
            "M10 LH",
        ] {
            assert_eq!(says(&[text]), None, "{text}");
        }
    }
}
