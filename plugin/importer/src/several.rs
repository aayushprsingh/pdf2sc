//! A sheet that shows several parts, put together or beside each other (#293): no part with two signs of it, and with one the part and
//! a question.
//! Decision: docs/decisions/293-several-parts.md. Provenance: original code; the signs are those of `reader/src/sizes/assembly.rs`.

use crate::ask::Question;
use crate::part::Why;
use crate::thoughts::large;
use pdf2sc_plugin::short;
use pdf2sc_reader::sizes::{Sign, Sizes, are_several};

/// The reason of the importer itself (reasons.txt).
pub const SEVERAL: &str = "several parts on one sheet";
/// One sign alone, when the person wants to be asked.
const MAYBE: &str = "one sign of several parts";
/// Said in the first line, so that nobody has to look for the reason below.
pub const LINE: &str = " The sheet shows several parts, not one.";
/// Letters of what one sign says: a title can be long.
const LONG: usize = 80;

fn said(sign: &Sign) -> String {
    short(&sign.to_string(), LONG)
}

/// Why there is no part, when the signs are enough. `stop`: one is enough for a person who wants no guess.
pub fn why(sizes: &Sizes, stop: bool) -> Option<Why> {
    let signs = &sizes.assembly;
    let rule = if are_several(signs) {
        SEVERAL
    } else if stop && !signs.is_empty() {
        MAYBE
    } else {
        return None;
    };
    let all: Vec<String> = signs.iter().map(|s| large(&said(s))).collect();
    Some(Why {
        about: format!("{}.", all.join("; ")),
        more: "Their lines together can look like one solid, which would be a wrong part. If it is one part all the same, open this drawing on the web page, save its sizes there, and open that file here. There you can also type which views belong to one part.".into(),
        ..Why::new(rule)
    })
}

/// How many parts a sheet shows, no unit says.
pub fn is_why(why: &Why) -> bool {
    [SEVERAL, MAYBE].contains(&why.rule.as_str())
}

/// The one sign that is not enough: what the first line says of it.
pub fn guess(sizes: &Sizes) -> Option<String> {
    let [one] = sizes.assembly.as_slice() else {
        return None;
    };
    (!are_several(&sizes.assembly)).then(|| said(one))
}

/// The question that each size has then: it can be one of another part.
pub fn question(sign: &str) -> Question {
    Question::of_all(format!(
        "Does the sheet show one part? {}. It was built as one.",
        large(sign)
    ))
}
