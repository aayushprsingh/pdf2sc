//! What a person can do when no size was found, for each of the reasons that the reader gives (#187). The next step for each
//! stands in reasons.txt.
//! Provenance: original code.

use crate::part::Why;
use crate::words::plain;
use pdf2sc_plugin::build::views::{NO_LINE_UP, SMALL_SHAPE};
use pdf2sc_reader::Page;
use pdf2sc_reader::sizes::{NoSizes, Sizes};

/// The reason of the importer itself (reasons.txt).
const PICTURES: &str = "views that are pictures";
/// What the builder says when what is left of such a sheet is no set of views.
const NO_VIEWS: [&str; 6] = [
    NO_LINE_UP,
    SMALL_SHAPE,
    "two views on the same side",
    "two outlines, and no third view that says what belongs together",
    "no views found",
    "no outlines that the sizes belong to",
];

/// Why the views make no part, when sizes end at pictures: the edges of the part are in those then, and the lines that are left are
/// something else (#188). A shaded picture can also lie behind lines that are edges, so the first reason is told too.
pub fn in_pictures(why: Why, page: &Page, sizes: &Sizes) -> Why {
    let Some([there, all]) = page.sizes_at_pictures(sizes) else {
        return why;
    };
    if !NO_VIEWS.contains(&why.rule.as_str()) {
        return why;
    }
    Why {
        more: format!(
            "{there} of the {all} sizes at lines end at a picture, and what stands in a picture is not read. Some CAD programs save shaded views as pictures. By the lines alone: {}.",
            plain(&why.rule).0
        ),
        ..Why::new(PICTURES)
    }
}

fn quoted(texts: &[String]) -> String {
    let texts: Vec<String> = texts.iter().map(|t| format!("\"{t}\"")).collect();
    texts.join("; ")
}

pub fn why(why: &NoSizes) -> Why {
    let (rule, more) = match why {
        NoSizes::Picture => (
            "the page in this PDF is a picture, not text",
            "Take the PDF that the CAD program saved. Or save the page as a picture, best as PNG, and open that.".into(),
        ),
        NoSizes::PartPicture => (
            "the drawing in this PDF is a picture, not text",
            "Take the PDF that the CAD program saved. Or save the drawing as a picture, best as PNG, and open that.".into(),
        ),
        NoSizes::Alone { texts } => (
            "no number on it stands at a line of the drawing",
            format!("These have a number: {}.", quoted(texts)),
        ),
        NoSizes::Drawn => (
            "the numbers in this PDF are lines, not text",
            "Save the PDF again so that its texts stay text, when the CAD program can do that. Or save the page as a picture, best as PNG, and open that.".into(),
        ),
        NoSizes::NotJoined { texts } => (
            "its numbers were read, but not what they measure",
            format!("Some of them: {}. They could not be joined to the lines beside them. The arrows may have a form that is not known here.", quoted(texts)),
        ),
        NoSizes::NotUnderstood { texts, strange } => {
            let mut more = if texts.is_empty() {
                String::from("No text of it has a number.")
            } else {
                format!("These have a number: {}.", quoted(texts))
            };
            if *strange {
                more += " The file does not say which letters some of its signs are. Save the PDF again with other letters.";
            }
            ("it has text, but none of it was understood as a size", more)
        }
        NoSizes::Nothing => ("no size was found on it", String::new()),
    };
    Why {
        more,
        ..Why::new(rule)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::words::{Next, plain};

    #[test]
    fn each_reason_has_its_next_step_and_names_what_was_read() {
        let texts = vec![String::from("42"), String::from("R7")];
        let strange = false;
        let named = [
            NoSizes::NotJoined {
                texts: texts.clone(),
            },
            NoSizes::Alone {
                texts: texts.clone(),
            },
            NoSizes::NotUnderstood { texts, strange },
        ];
        let others = [
            NoSizes::Picture,
            NoSizes::PartPicture,
            NoSizes::Drawn,
            NoSizes::Nothing,
        ];
        for one in named.iter().chain(&others) {
            let why = why(one);
            // One without a row in reasons.txt says "check each size", and here there is none to check.
            if !matches!(
                one,
                NoSizes::Picture | NoSizes::PartPicture | NoSizes::Drawn
            ) {
                let next = plain(&why.rule).1;
                assert!(
                    matches!(next, Next::There("mark its sizes by hand")),
                    "{one:?}"
                );
            }
            let names = why.more.contains("\"42\"; \"R7\"");
            assert_eq!(names, named.contains(one), "{one:?}");
        }
    }
}
