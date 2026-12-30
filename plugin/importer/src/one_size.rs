//! What one size of the reader is in a file of dimensions: its words, its kind, and whether it is doubtful.
//! Provenance: port of `propose` in `web/page/proposals.js`, of this repository; moved out of sizes.rs.

use pdf2sc_plugin::file;
use pdf2sc_plugin::short;
use pdf2sc_reader::sizes::{Doubt, Kind, Size};

pub fn words(size: &Size) -> Option<String> {
    let reference = size.reference.then(|| "for reference".to_string());
    let all = reference.into_iter().chain(size.words.iter().cloned());
    let all: Vec<String> = all.collect();
    Some(short(&all.join(", "), 200)).filter(|w| !w.is_empty())
}

pub fn kind_of(kind: Kind) -> file::Kind {
    match kind {
        Kind::Length => file::Kind::Length,
        Kind::Diameter => file::Kind::Diameter,
        Kind::Radius => file::Kind::Radius,
        Kind::Angle => file::Kind::Angle,
    }
}

/// Whether its own number or its place is not sure. What is drawn beside it, as lines (#50) or as a sign that nobody knows (#301),
/// says nothing against either.
pub fn is_doubtful(size: &Size) -> bool {
    let beside = |d: &Doubt| matches!(d, Doubt::DrawnText | Doubt::Beside);
    let own = !size.doubts.iter().all(beside);
    !size.others.is_empty() || own || size.fits == Some(false)
}
