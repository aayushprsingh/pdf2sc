//! A sheet on which not each shape is a view of the part (#301): a detail, a picture, a table. When all shapes together make no part, the
//! ways to read some of them as its views are tried side by side. One part that comes out of them is built, and says "CHECK". Two
//! parts that differ are a question. When there is none, the report names the view that fits in no way.
//! Provenance: original code; which ways there are, `plugin/src/build/readings.rs` says.

use crate::ask::Question;
use crate::compare::are_alike;
use crate::part::Why;
use crate::sizes::Read;
use crate::tried::{TWO, Tried};
use pdf2sc_plugin::build::readings::{Reading, readings};
use pdf2sc_plugin::build::views::{NO_LINE_UP, NOT_CHOSEN};

/// The rows of the report about a part that was read so. Each begins as those about what was assumed.
pub const SOME: &str = "Assumed: not every shape on the sheet is a view of the part";
pub const ENLARGED: &str = "Assumed: the sizes at an enlarged view are for the view beside it";
/// How the text about what was left out begins. The person has chosen nothing.
const LEFT_OUT: &str = "what was taken for no view of this part: ";

type Made = (Vec<[String; 2]>, Tried);

/// What the ways say when none makes a part.
pub enum Against {
    /// Two parts that fit equally well.
    Two(Why),
    /// The views that fit in no way, in words.
    Misfits(Vec<String>),
}

impl Against {
    /// The reason that the person reads. `first`: why all shapes together make no part.
    pub fn or(self, first: Why) -> Why {
        match self {
            Against::Two(why) => why,
            // Any other reason says more than where a view stands.
            Against::Misfits(all) if first.rule == NO_LINE_UP && !all.is_empty() => Why {
                about: format!("{}; {}", all.join("; "), first.about),
                ..first
            },
            Against::Misfits(_) => first,
        }
    }
}

/// The sizes and the sheet as this way has them, with what it took by itself.
fn read_so(read: &Read, way: Reading) -> Read {
    let mut out = read.clone();
    out.file = way.file;
    let more = format!(
        "{}. If this is not so, the part is wrong.",
        way.told.join(". ")
    );
    let row = if way.moved.is_empty() { SOME } else { ENLARGED };
    out.about.push([row.into(), more]);
    out.guesses.of_the_sheet = true;
    out.guesses.steps += 1;
    for i in way.moved {
        let ask = Question::new(
            "is it for this place?",
            "It stands at an enlarged view, and was put to the same place of the view that this shows.",
        );
        out.doubts.entry(i).or_default().push(ask);
    }
    out
}

fn in_words(mut made: Tried) -> Tried {
    for text in &mut made.built.not {
        if let Some(rest) = text.strip_prefix(NOT_CHOSEN) {
            *text = format!("{LEFT_OUT}{rest}");
        }
    }
    made
}

/// The part that some of the shapes make. None when there is no other way to read the sheet. `go`: from the sizes to a part.
pub fn some_views(
    read: &Read,
    go: &dyn Fn(Read) -> (Vec<[String; 2]>, Result<Tried, Why>),
) -> Option<Result<Made, Against>> {
    let (ways, against) = readings(&read.file);
    if ways.is_empty() && against.is_empty() {
        return None;
    }
    let mut found: Option<Made> = None;
    for way in ways {
        let (rows, Ok(made)) = go(read_so(read, way)) else {
            continue;
        };
        match &found {
            Some((_, first)) if !are_alike(&first.built.solid, &made.built.solid) => {
                return Some(Err(Against::Two(two(first, &made))));
            }
            Some(_) => {}
            None => found = Some((rows, in_words(made))),
        }
    }
    Some(found.ok_or(Against::Misfits(against)))
}

fn two(one: &Tried, other: &Tried) -> Why {
    Why {
        about: format!(
            "By some of the views it is {}. By others it is {}.",
            one.measures, other.measures
        ),
        ..Why::new(TWO)
    }
}
