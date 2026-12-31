//! The rows of the report: what is not in the part, or was taken as it usually is, each as one short message.
//! Provenance: original code; the texts are those of `reader/` and of `plugin/src/build`.

use crate::part::Params;
use crate::points::ROW;
use crate::thoughts::large;
use pdf2sc_plugin::build::alike::ONE_MIDDLE;
use pdf2sc_plugin::build::all_through::HAS_FLOOR;
use pdf2sc_plugin::build::frame::of_the_sheet;
use pdf2sc_plugin::build::not_to_scale::{ALONE, NOT_COMPARED};
use pdf2sc_plugin::build::over::BY_COLOR;
use pdf2sc_plugin::build::over_round::OVER_ROUND;
use pdf2sc_plugin::build::turned_reading::{ANYWHERE, NO_SIGN};
use pdf2sc_reader::sizes::{Aside, Topic};
use serde_json::Value;

/// The code of a topic, and what stands behind its rows.
pub fn behind(topic: Topic) -> (&'static str, &'static str) {
    const NOTHING: &str = "Nothing was made from it. If it is about the shape, change the part.";
    match topic {
        Topic::General => ("general", "No size has this tolerance."),
        Topic::Angles => (
            "general",
            "It stands alone on the sheet. If it is of one place only, the other angles have none.",
        ),
        Topic::Tolerances => ("tolerances", "No size has it, and one may need it."),
        Topic::NoNumber => ("no_number", "Look on the drawing which size it is."),
        Topic::Drawn => (
            "drawn",
            "These letters are lines or shapes in the PDF, and only texts are read here. They can be a size, a note or the unit: compare the drawing. Or save the PDF again so that its texts stay text, when the CAD program can do that.",
        ),
        Topic::Unseen => (
            "unseen",
            "They are invisible, very small, very large, cut away or far outside of the page.",
        ),
        Topic::Hidden => ("hidden", "The PDF has it as a text that may be hidden."),
        Topic::Comments => ("comments", "Comments, stamps and form fields are not read."),
        Topic::Scales => ("scales", "The part has the numbers of the sizes."),
        Topic::Notes => ("notes", NOTHING),
        Topic::Marks => ("marks", NOTHING),
        Topic::Works => ("works", "They say how the part is made, and are no sizes."),
        Topic::TitleBlock => ("title_block", NOTHING),
        Topic::Pictures => ("pictures", "Only lines and texts are read."),
        Topic::Pictorial => (
            "pictorial",
            "They show the part aslant. If one of them is a view of its own, look what the part lacks.",
        ),
        Topic::Plan => ("plan", "Each of them stands there once."),
        Topic::Tables => (
            "tables",
            "The drawing names sizes by letters, and their numbers stand in a table. Such a table is not read: take these sizes from it.",
        ),
        Topic::Crowded => (
            "crowded",
            "The picture is full of small pieces, such as dust, a rough margin or very small text. The shortest, and what lies outside of the frame of the sheet, were not followed, so a line or a number of the drawing can be among them.",
        ),
        Topic::Washed => (
            "washed",
            "It was a watermark, or a wide face in one pale grey. Thin lines of the same grey that touch it went with it. Compare the drawing. If the grey is a part of it, open a picture without it.",
        ),
    }
}

/// A row for each thing that stands on the sheet and is in no size.
pub fn of_topic(aside: &Aside) -> Vec<String> {
    let first = aside.each.first().map_or("", |e| e[0].as_str());
    match aside.topic {
        Topic::NoNumber if first.is_empty() => {
            return vec![match aside.each.len() {
                1 => "A size may be missing: 1 dimension line has no number".into(),
                n => format!("A size may be missing: {n} dimension lines have no number"),
            }];
        }
        Topic::Scales => {
            let all: Vec<&str> = aside.each.iter().map(|e| e[0].as_str()).collect();
            let all = all.join(", ");
            return vec![format!(
                "The sheet has several scales, and none was used: {all}"
            )];
        }
        _ => {}
    }
    let row = |[text, why]: &[String; 2]| match aside.topic {
        Topic::Angles => format!("Check \"{text}\": it was taken for all angles"),
        Topic::General if why.is_empty() => {
            format!("General tolerance for angles \"{text}\": it is not clear")
        }
        Topic::General => {
            let why = why.replace("says more than one thing", "has several");
            format!("General tolerance \"{text}\": {why}")
        }
        Topic::Tolerances => format!("The tolerance \"{text}\": which size is it for?"),
        Topic::NoNumber => format!("A size may be missing: a line of {text} has no number"),
        Topic::Drawn if text == "1" => {
            "Not read: letters drawn as lines, in 1 place. Look at the sheet".into()
        }
        Topic::Drawn => {
            format!("Not read: letters drawn as lines, in {text} places. Look at the sheet")
        }
        Topic::Unseen if text == "1" => "1 text that nobody can see: compare the sizes".into(),
        Topic::Unseen => format!("{text} texts that nobody can see: compare the sizes"),
        Topic::Hidden => format!("Does the drawing show \"{text}\"? The PDF may hide it"),
        Topic::Comments => format!("Comments and stamps in the PDF ({text})"),
        Topic::Pictures => format!("What stands in pictures on the page ({text})"),
        Topic::Pictorial => format!("The edges over a shaded picture of the part ({text})"),
        Topic::Plan => {
            format!("The numbers 1 to {text} in circles were taken as an inspection plan")
        }
        Topic::Tables => {
            format!(
                "The sheet has a table of sizes ({text} numbers): sizes named by a letter are missing"
            )
        }
        Topic::Crowded => {
            format!(
                "Sizes may be missing: {text} small pieces of the picture were left out. Compare with the drawing"
            )
        }
        Topic::Washed => "Taken out: a pale watermark or face. Lines there may be missing".into(),
        // They stand in one row behind all others (texts.rs).
        Topic::Scales | Topic::Notes | Topic::Marks | Topic::Works | Topic::TitleBlock => {
            String::new()
        }
    };
    aside.each.iter().map(row).collect()
}

/// The first line of the report, with a word on the drawn letters when these rows have them and it has room for it. What to do next
/// is never cut off for it.
pub fn and_drawn(line: String, rows: &[Value], room: usize) -> String {
    if !rows.iter().any(|r| r["code"] == "drawn") {
        return line;
    }
    let next = " Next: ";
    let long = [" Letters drawn as lines", " Drawn letters"];
    let with = long.map(|told| line.replacen(next, &format!("{told} were not read.{next}"), 1));
    let fits = with.into_iter().find(|l| l.chars().count() <= room);
    fits.unwrap_or(line)
}

/// What the other views show and a flat plate does not have: a row for each view, and one for their sizes.
fn other_views(text: &str) -> Option<Vec<String>> {
    let (what, all) = text.split_once(": ")?;
    if !what.ends_with("because it was made as one flat plate") {
        return None;
    }
    let row = |one: &str| match one.strip_prefix("the sizes ") {
        Some(sizes) if !sizes.contains(", ") => {
            format!("The size {sizes}, which is not at the plate")
        }
        Some(sizes) => {
            let row = format!("The sizes {sizes}, which are not at the plate");
            let short = format!(
                "{} sizes that are not at the plate",
                sizes.split(", ").count()
            );
            if row.chars().count() <= ROW {
                row
            } else {
                short
            }
        }
        None => large(one),
    };
    Some(all.split("; ").map(row).collect())
}

/// What the builder did not use, a row for each thing. None for the frame of the sheet and small marks: they are never a part of the
/// shape.
pub fn left(text: &str) -> Vec<String> {
    if of_the_sheet(text) {
        return Vec::new();
    }
    other_views(text).unwrap_or_else(|| vec![one_left(text)])
}

fn one_left(text: &str) -> String {
    let (before, _) = text.split_once(" (").unwrap_or((text, ""));
    let many = |text: &str| !text.starts_with("1 ");
    if let Some((lines, _)) = before.split_once(" in other kinds of lines beside the views") {
        let ask = if many(lines) {
            "are they edges"
        } else {
            "is it an edge"
        };
        return format!("{lines} beside the views: {ask} of the part?");
    }
    // The second one is that of a sheet with one width for everything.
    let words = [
        ", in another width than its edges",
        ", apart from its closed outlines",
    ];
    if let Some((lines, _)) = words.iter().find_map(|w| before.split_once(w)) {
        let ask = if many(lines) {
            "are they edges"
        } else {
            "is it an edge"
        };
        return format!("{lines}: {ask} of the part?");
    }
    if let Some((shapes, _)) = before.split_once(", in line with no view") {
        let shapes = shapes.split(" in ").next().unwrap_or(shapes);
        let ask = if many(shapes) { "is one" } else { "is it" };
        return format!("{shapes} beside the views: {ask} a view of the part?");
    }
    large(text)
}

/// A size that is drawn in another one (scale.rs), without the second half when both have no room. Under Details it is whole.
fn drawn_otherwise(text: &str) -> &str {
    let first = text.strip_suffix(", and its number counts");
    let is_long = "Assumed: ".len() + text.chars().count() > ROW;
    first.filter(|_| is_long).unwrap_or(text)
}

/// What the drawing does not say. None when a question about the size says it already.
pub fn assumed(text: &str, params: &Params) -> Option<String> {
    let drill = text.strip_prefix("the drill of the thread ");
    if let Some((thread, _)) = drill.and_then(|t| t.split_once(", ")) {
        let ask = format!("drill for {thread}?");
        if params.checks.iter().any(|c| c.ask.contains(&ask)) {
            return None;
        }
    }
    // The hole itself asks whether it is in the middle, a slanted length whether it is at 45 degrees, and one across a round part
    // whether it is a diameter. The end out of line is among the guesses (guesses.rs).
    if [
        ", and no text says where it is",
        ", and no text says so",
        NO_SIGN,
        ANYWHERE,
    ]
    .iter()
    .any(|end| text.ends_with(end))
    {
        return None;
    }
    let typical = " of its view, because TYP stands beside it";
    let row = if let Some(size) = text.strip_suffix(typical) {
        format!("{size} (TYP)")
    } else if text.starts_with("the drawing shows no hidden lines") {
        "nothing is hidden, as the drawing has no dashed lines".into()
    } else if let Some((size, _)) = text.split_once(" is for reference only, and it is taken") {
        format!("{size} is used, though it is only for reference")
    } else if let Some((lines, _)) = text.split_once(BY_COLOR) {
        format!("{lines} by color")
    } else if let Some((hole, _)) = text.split_once(" goes through: ") {
        format!("{hole} goes through")
    } else if let Some((hole, _)) = text.split_once(HAS_FLOOR) {
        format!("{hole} has a floor, against ALL HOLES THROUGH")
    } else if let Some((arcs, _)) = text.split_once(ONE_MIDDLE) {
        arcs.into()
    } else if let Some((size, _)) = text.split_once(OVER_ROUND) {
        size.into()
    } else if let Some((views, _)) = text.split_once(" projection, which the sheet does not say") {
        format!("{views} projection, by their edges")
    } else if let Some((said, _)) = text.split_once(NOT_COMPARED) {
        format!("{said}: nobody compared the part with lines")
    } else if let Some((_, by)) = text.split_once(", as after rounding: ") {
        by.into()
    } else if let Some((size, _)) = text.split_once(ALONE) {
        format!("{size} is right, but nobody could compare it")
    } else if let Some((size, _)) = text.split_once(" is both lengths of the chamfer ") {
        format!("{size} is both lengths of a chamfer")
    } else {
        drawn_otherwise(text).into()
    };
    Some(format!("Assumed: {row}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_size_that_is_drawn_in_another_one_fits_into_a_row() {
        let one = "\u{d8}5 mm is drawn 5.4 mm wide";
        let whole = format!("{one}, and its number counts");
        assert_eq!(drawn_otherwise(&whole), whole);
        let many = format!("one of the rounds of {one}");
        let whole = format!("{many}, and its number counts");
        assert_eq!(drawn_otherwise(&whole), many);
    }

    /// The text is that of the builder (one_plate.rs).
    #[test]
    fn each_view_that_a_plate_does_not_have_is_a_row() {
        let what = "what the other views show, because it was made as one flat plate";
        let view = "view 3 at the right, about 10 mm wide and about 60 mm high";
        let rows = left(&format!("{what}: {view}; the sizes 4 mm"));
        let is = [
            "View 3 at the right, about 10 mm wide and about 60 mm high",
            "The size 4 mm, which is not at the plate",
        ];
        assert_eq!(rows, is);
        let many = ["12.25 mm"; 9].join(", ");
        let rows = left(&format!("{what}: the sizes {many}"));
        assert_eq!(rows, ["9 sizes that are not at the plate"]);
    }

    /// The texts are those that the builder makes (over.rs, beside.rs, frame.rs).
    #[test]
    fn lines_that_can_be_edges_are_asked_about() {
        let says = |text: &str| left(text).join(" ");
        let if_so = "if they are edges of a view, this is not the whole part)";
        let beside = format!(
            "7 lines in other kinds of lines beside the views that close nothing and belong to no size ({if_so}"
        );
        assert_eq!(
            says(&beside),
            "7 lines beside the views: are they edges of the part?"
        );
        let inside = "1 line inside of the front view, in another width than its edges (if it is an edge, this is not the whole part)";
        assert_eq!(
            says(inside),
            "1 line inside of the front view: is it an edge of the part?"
        );
        let one_width = "2 lines inside of the front view, apart from its closed outlines (if they are edges, this is not the whole part)";
        assert_eq!(
            says(one_width),
            "2 lines inside of the front view: are they edges of the part?"
        );
        let shape = "1 closed shape in another kind of line, in line with no view, such as the frame of the sheet (if one is a view of the part, this is not the whole part)";
        assert_eq!(
            says(shape),
            "1 closed shape beside the views: is it a view of the part?"
        );
        assert_eq!(says("the note \"2 X 45°\""), "The note \"2 X 45°\"");
    }
}
