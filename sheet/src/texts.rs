//! What the slices of reading hand on: letters (2), texts (3) and statements (4). Each is handed on inside a `Claim`.
//! Provenance: original code. The fields follow the labels of the made-up sheets (tests/sheets/README.md) and what the reader
//! keeps today in `reader::Text`, `sizes::run::Run`, `sizes::areas::Why` and `sizes::reading::Reading`.

use crate::Area;

/// Slice 2: letters that stand together in the file. Where the PDF does not name a letter, `alts` says what else its shape
/// can be.
#[derive(Clone, Debug, PartialEq)]
pub struct Text {
    pub letters: String,
    pub area: Area,
    pub alts: Vec<Alt>,
}

/// Another reading of one letter.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Alt {
    /// Which letter of the text, counted from 0.
    pub at: usize,
    pub letter: char,
}

/// Slice 3: the pieces that are one text, as a person sees it, and of what kind it is. It has no value yet.
#[derive(Clone, Debug, PartialEq)]
pub struct Run {
    pub words: String,
    pub area: Area,
    /// The texts of slice 2 that it is made of, by their numbers.
    pub from: Vec<usize>,
    pub kind: Kind,
}

/// Where a text stands, which says whether it can be about the shape. These are the kinds that the sheet itself shows; that a
/// text is the second unit of a size, or was taken by a size beside it, is found later and is no kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// At the part: it can be a size.
    Free,
    Title,
    Table,
    /// At the edge of the sheet.
    Zone,
    /// In a tolerance frame.
    Frame,
    Scale,
    /// Alone in a circle.
    Letter,
    /// In a hexagon.
    Flag,
    /// At a surface sign.
    Finish,
    Note,
    /// A letter of it cannot be read.
    Strange,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unit {
    Mm,
    Inch,
}

/// What a statement is about.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sort {
    Length,
    Diameter,
    Radius,
    /// Its value is in degrees.
    Angle,
    Thread,
    Depth,
    Chamfer,
    /// A note about the shape that is none of these, or that the reader does not tell apart yet: today it has a chamfer and the
    /// hole that a screw goes through as one sort.
    Other,
    /// A tolerance for all sizes without one of their own.
    General,
    /// It says nothing about the shape.
    Nothing,
}

/// For what a statement holds. The last two are values that stand elsewhere: slice 4 reads them, slice 7 finds their places.
#[derive(Clone, Debug, PartialEq)]
pub enum Holds {
    /// For the place where it stands.
    Here,
    /// For what has this name: the letter A at a dimension line, and `A = 12.5` in a table.
    Named(String),
    /// For each thing of a sort: a note for all holes, or all holes with this mark.
    Each { sort: Sort, marked: Option<String> },
}

/// Slice 4: what one text says by itself. What else it can say are the others of its claim. The unit is not chosen here.
#[derive(Clone, Debug, PartialEq)]
pub struct Reading {
    /// The text of slice 3 that says it, by its number.
    pub run: usize,
    pub sort: Sort,
    /// The number with its sign, as it stands on the drawing.
    pub text: String,
    /// As it is written, in the unit of the sheet, whichever that is. None: the text gives no value, and a doubt says why; or
    /// it is another reading of which only the text is kept.
    pub value: Option<f64>,
    /// Its own tolerance: how far above and how far below. A side road: it never stops a part.
    pub limits: Option<[f64; 2]>,
    /// How often it is there, and whether the text says so.
    pub count: u32,
    pub counted: bool,
    /// Only for reference, by brackets or by REF.
    pub reference: bool,
    /// The unit that the text itself names, as in `25 mm`.
    pub unit: Option<Unit>,
    pub holds: Holds,
}

/// Slice 4, beside the readings: what on the sheet speaks for a unit. A sign is evidence; slice 8 chooses.
#[derive(Clone, Debug, PartialEq)]
pub struct UnitSign {
    pub run: usize,
    pub speaks_for: Unit,
}
