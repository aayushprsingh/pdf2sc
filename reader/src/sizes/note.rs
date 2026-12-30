//! One note of the sheet, as a person reads it, with what is doubtful about it.
//! Provenance: original code; moved out of read.rs.

use super::Note;
use super::doubt::Doubt;
use super::geometry::round;
use super::ground::Ground;
use super::guard::Unknown;
use super::reading::{Reading, Sort};
use super::run::Run;

/// Nothing in the drawing is compared with a note, so nothing confirms a sign in it that only its shape tells.
pub fn note(read: &Reading, r: &Run, ground: &Ground, unknown: &Unknown) -> Option<Note> {
    let Sort::Note(about) = read.sort else {
        return None;
    };
    let signs = r.by_shape(&read.text, ground).into_iter();
    let is_unknown = unknown.has(r);
    Some(Note {
        about,
        text: read.text.clone(),
        count: read.count,
        doubts: (read.doubts.iter().cloned())
            .chain(signs.map(Doubt::ByShape))
            .chain(is_unknown.then_some(Doubt::Beside))
            .collect(),
        corners: r.corners(0.0).map(round),
        at: round(r.middle()),
    })
}
