//! The two witnesses of a depth, each by itself: what the words at a feature say, and what the other views show of it.
//! Provenance: original code. `DO NOT BREAK THRU` before THRU: rule 79 of docs/standards/RULES.md (branch issue-301-rules);
//! the rows of one note are one hole: rule 171; several depths all start at the top face: rule 183.

use crate::material::Piece;
use pdf2sc_features::{Feature, Role, Sheet, rows};
use pdf2sc_sheet::{Holds, Sort, Unit};

/// What the words say, in mm.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Words {
    pub through: bool,
    /// It ends in the part, whatever else is said.
    pub blind: bool,
    pub deep: Option<f64>,
    /// The whole angle of a cone, in degrees.
    pub angle: Option<f64>,
    /// The readings that said any of it.
    pub by: Vec<usize>,
}

fn mm_of(unit: Unit) -> f64 {
    match unit {
        Unit::Mm => 1.0,
        Unit::Inch => 25.4,
    }
}

/// Hears one reading. `for_all`: it is a note for all holes, which speaks only where the hole has no word of its own.
fn hear<D>(sheet: &Sheet<D>, is_mouth: bool, n: usize, for_all: bool, out: &mut Words) {
    let Some(reading) = sheet.readings.get(n).map(|r| r.value()) else {
        return;
    };
    let unit = reading
        .unit
        .map_or(mm_of(*sheet.settled.unit.value()), mm_of);
    let said = rows(&reading.text);
    // A note with a row for a mouth speaks to each round of its own; a note without one speaks to the round at which it stands.
    let split = said.iter().any(|r| r.mouth.is_some());
    let mut any = false;
    for row in said
        .iter()
        .filter(|r| !split || r.mouth.is_some() == is_mouth)
    {
        any |= row.through || row.blind || row.deep.is_some() || row.angle.is_some();
        out.through |= row.through;
        out.blind |= row.blind;
        out.deep = out.deep.or(row.deep.map(|d| d * unit));
        out.angle = out.angle.or(row.angle);
    }
    if reading.sort == Sort::Depth
        && !for_all
        && let Some(value) = reading.value
    {
        out.deep = Some(value * unit);
        any = true;
    }
    if any {
        out.by.push(n);
    }
}

pub(crate) fn words<D>(sheet: &Sheet<D>, feature: &Feature) -> Words {
    let mut out = Words::default();
    let is_mouth = matches!(feature.role, Role::Mouth { .. });
    feature
        .said
        .iter()
        .for_each(|n| hear(sheet, is_mouth, *n, false, &mut out));
    // A note for all holes speaks to a hole that has no word of its own.
    let silent = !out.through && !out.blind && out.deep.is_none();
    if silent && matches!(feature.role, Role::Hole | Role::Tapped(_)) {
        for tie in sheet.ties.iter().filter(|t| t.value().span.is_none()) {
            let n = tie.value().reading;
            if sheet
                .readings
                .get(n)
                .is_some_and(|r| matches!(r.value().holds, Holds::Each { .. }))
            {
                hear(sheet, is_mouth, n, true, &mut out);
            }
        }
    }
    out
}

/// What a view shows: it goes from face to face, or it begins at one face and ends in the part.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Shown {
    Through,
    /// `high`: it begins at the high face. `numbered`: a number says where it ends.
    Blind {
        high: bool,
        deep: f64,
        numbered: bool,
    },
    BeginsNowhere,
}

/// `far`: from where to where the walls go, with what is known of each end; `piece`: the material there; `near`: what two
/// places of one line may differ, in mm.
pub(crate) fn shown(far: [f64; 2], numbered: [bool; 2], piece: Piece, near: f64) -> Shown {
    let low = (far[0] - piece[0]).abs() <= near || far[0] < piece[0];
    let high = (far[1] - piece[1]).abs() <= near || far[1] > piece[1];
    match (low, high) {
        (true, true) => Shown::Through,
        (true, false) => Shown::Blind {
            high: false,
            deep: far[1] - piece[0],
            numbered: numbered[1],
        },
        (false, true) => Shown::Blind {
            high: true,
            deep: piece[1] - far[0],
            numbered: numbered[0],
        },
        (false, false) => Shown::BeginsNowhere,
    }
}
