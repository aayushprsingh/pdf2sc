//! The one list of doubts of the new way (#301): each slice keeps its own list, and the claims that go from slice to slice carry
//! this one, so that a doubt of the reader, of the ties, of the outline, of the features and of the depth all reach the report.
//! Provenance: original code. The sentences for the doubts of slices 10 and 10b are written here, because those slices hand on
//! data and no words (docs/decisions/317-features-slice.md).

use pdf2sc_depth::Doubt as Deep;
use pdf2sc_features::Doubt as Shape;
use pdf2sc_reader::sizes::Doubt as Read;
use pdf2sc_sheet::{Raised, What};
use pdf2sc_ties::Doubt as Tie;

/// What the join itself can be in doubt about.
#[derive(Clone, Debug, PartialEq)]
pub enum Own {
    /// The sheet does not name its unit for sure: what the old way says about it.
    Unit(String),
    /// Nothing on the sheet says in which projection its views stand, and both give a part.
    Projection,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Doubt {
    Reader(Read),
    Ties(Tie),
    /// A length of the outer body: what the outline says about it.
    Outline(String),
    Features(Shape),
    Depth(Deep),
    Join(Own),
}

impl From<Tie> for Doubt {
    fn from(d: Tie) -> Self {
        Doubt::Ties(d)
    }
}

impl From<Shape> for Doubt {
    fn from(d: Shape) -> Self {
        Doubt::Features(d)
    }
}

impl From<Deep> for Doubt {
    fn from(d: Deep) -> Self {
        Doubt::Depth(d)
    }
}

fn shape(d: &Shape) -> String {
    let view = |v: &usize| v + 1;
    match d {
        Shape::LinesLeft { view: v, count } => format!(
            "{count} lines of view {} are no edge of the part as it is built. Check what they show.",
            view(v)
        ),
        Shape::ViewNotUsed { view: v } => format!(
            "View {} stands in line with no other, or has no scale: it was not looked at. Check what it shows.",
            view(v)
        ),
        Shape::ViewAndBody { view: v } => format!(
            "View {} is not as long as the part by its sizes: it was not looked at. Check its sizes.",
            view(v)
        ),
        Shape::Outline { view: v } => format!(
            "The outline of view {} is not closed, or cuts away more than it leaves. Check the shape.",
            view(v)
        ),
        Shape::BodyFromDrawing { .. } => {
            "No size says one outer length: it is measured from the lines. Check it.".into()
        }
        Shape::PlaceFromDrawing => {
            "No size says where a hole or step is: its place is measured from the lines. Check it."
                .into()
        }
        Shape::SizeFromDrawing => {
            "No size says how large a hole or step is: it is measured from the lines. Check it."
                .into()
        }
        Shape::NumberAndLine { .. } => "A size is not as long as its line. Check the number.".into(),
        Shape::TwoNumbers { .. } => "Two sizes give one place two values. Check them.".into(),
        Shape::WhichWay { .. } => {
            "It is not plain whether a size runs across or up and down. Check it.".into()
        }
        Shape::Count { said, drawn, .. } => format!(
            "A note says {said} times, and {drawn} shapes are drawn alike. Check the count."
        ),
        Shape::NoCount { .. } => {
            "One size stands at one of several equal shapes, without a count: it is taken for each. Check them.".into()
        }
        Shape::NotUnderstood { .. } => "A word of a note is not understood. Read the note.".into(),
        Shape::NotUsed { .. } => {
            "A size or a note of the sheet is not in the part. Check it.".into()
        }
        Shape::NoValue { .. } => "A note has no value that can be used. Read the note.".into(),
        Shape::NoWalls { view: v } => format!(
            "View {} shows no walls of a hole or step. Check that it is there.",
            view(v)
        ),
        Shape::WallsDiffer { view: v } => format!(
            "The walls of a hole or step differ in view {}. Check its depth.",
            view(v)
        ),
        Shape::MouthNotDrawn { .. } => {
            "A note names a counterbore or countersink that is not drawn. Check the hole.".into()
        }
        Shape::PageNotRead => "The page has more lines than this program takes.".into(),
        Shape::MouthAssumed => {
            "A round around a hole is taken as its counterbore: nothing says what it is. Check it."
                .into()
        }
    }
}

fn deep(d: &Deep) -> &'static str {
    match d {
        Deep::WordsAndView { .. } => {
            "The words and a view give a hole or step different depths. Say which holds."
        }
        Deep::ViewsDiffer => "Two views show different depths. Say which holds.",
        Deep::BlindWithoutDepth => {
            "A hole ends in the part, and nothing says where. Give its depth."
        }
        Deep::MouthWithoutDepth => "A counterbore has no depth. Give it.",
        Deep::ConeWithoutAngle => "A countersink has no angle. Give it.",
        Deep::ThreadDepthOnly => {
            "A note gives the depth of the thread and none for its hole. Check the hole."
        }
        Deep::BeginsNowhere { .. } => "The walls of a hole begin at no face of the part. Check it.",
        Deep::NoMaterial => "Where a hole or step is drawn, the part has no material. Check it.",
        _ => {
            "Nothing says how deep a hole or step is: it is taken from the lines, or right through. Check its depth."
        }
    }
}

impl Doubt {
    /// One sentence for the person, which says what to do.
    pub fn words(&self) -> String {
        match self {
            Doubt::Reader(d) => d.to_string(),
            Doubt::Ties(d) => d.words(),
            Doubt::Outline(says) => format!("Outer size: {says}."),
            Doubt::Features(d) => shape(d),
            Doubt::Depth(d) => deep(d).into(),
            Doubt::Join(Own::Unit(says)) => says.clone(),
            Doubt::Join(Own::Projection) => {
                "Nothing says whether the views stand in first or third angle, and both give a part. Check that it is not mirrored.".into()
            }
        }
    }

    /// A short name for a count: the slice's own name of the doubt, without its numbers.
    pub fn name(&self) -> String {
        let bare = |d: String| {
            let end = d.find([' ', '(', '{']).unwrap_or(d.len());
            d[..end].to_string()
        };
        match self {
            Doubt::Reader(d) => format!("reader:{}", bare(format!("{d:?}"))),
            Doubt::Ties(d) => format!("ties:{}", d.name()),
            Doubt::Outline(_) => "outline".into(),
            Doubt::Features(d) => format!("features:{}", bare(format!("{d:?}"))),
            Doubt::Depth(d) => format!("depth:{}", bare(format!("{d:?}"))),
            Doubt::Join(d) => format!("join:{}", bare(format!("{d:?}"))),
        }
    }
}

/// The sentence of one open doubt. A narrow margin has one sentence for all slices.
pub fn said(d: &Raised<Doubt>) -> String {
    match &d.what {
        What::Doubt(doubt) => doubt.words(),
        What::Narrow => format!(
            "Something else fits as well here ({}). Check this choice.",
            d.by.name()
        ),
    }
}

/// The short name of one open doubt, for a count.
pub fn named(d: &Raised<Doubt>) -> String {
    match &d.what {
        What::Doubt(doubt) => doubt.name(),
        What::Narrow => format!("narrow:{}", d.by.name()),
    }
}
