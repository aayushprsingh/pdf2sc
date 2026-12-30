//! Slices 8 and 9 of the new way (#301): what is settled about the whole sheet, and the outer body, both as seam types. The
//! outline is that of `pdf2sc_plugin::body`; it reads the file that the new ties were written into. A length of the body takes
//! over the doubts of the ties that it goes by.
//! Provenance: original code.

use super::doubt::{Doubt, Own};
use super::tied::Tied;
use super::{Stop, stop};
use crate::sizes::Read;
use pdf2sc_plugin::body::extent::How;
use pdf2sc_plugin::body::kinds::Kind;
use pdf2sc_plugin::body::{State, body};
use pdf2sc_plugin::file::{File, Projection as Stands, Unit as Its};
use pdf2sc_sheet::{Body, Claim, Form, Margin, Projection, Raised, Settled, Slice, Unit};

pub struct Outer {
    pub body: Body<Doubt>,
    /// The three lengths in mm, when none of them is open and the kind is known.
    pub mm: Option<[f64; 3]>,
}

/// The size of the reader that this size of the file is: the file leaves out what no part can go by. By their places.
fn reader_size(file: &File, tied: &Tied, size: usize) -> Option<usize> {
    let points = &file.dimensions.get(size)?.points;
    if points.is_empty() {
        return None;
    }
    let same = |a: &[[f64; 2]]| {
        a.len() == points.len()
            && a.iter()
                .zip(points)
                .all(|(p, q)| (p[0] - q[0]).abs() < 1e-3 && (p[1] - q[1]).abs() < 1e-3)
    };
    tied.sizes.sizes.iter().position(|s| same(&s.points))
}

/// The doubts of the ties that these sizes of the file have. A size that cannot be found again has those of all ties: none
/// may get lost.
fn of_ties(file: &File, tied: &Tied, sizes: &[usize]) -> Vec<Raised<Doubt>> {
    let mut out = Vec::new();
    for size in sizes {
        match reader_size(file, tied, *size).and_then(|n| tied.solved.ties.get(n)) {
            Some(tie) => out.extend(tie.doubts().iter().cloned()),
            None => {
                let all = tied.solved.ties.iter().flat_map(|t| t.doubts());
                out.extend(all.cloned());
            }
        }
    }
    out.dedup();
    out
}

/// The outer body by the new ties, or why the way stops here. With the body: its three lengths in mm when all are known.
pub fn outline(read: &Read, tied: &Tied) -> Result<Outer, (Stop, Option<[f64; 3]>)> {
    let file = &read.file;
    let its = body(file).map_err(|why| (stop(Slice::Outline, &why.rule), None))?;
    let mm = its.mm().filter(|_| its.state() != State::Asked);
    let Some(kind) = its.kind else {
        let ask = its.ask.as_deref().unwrap_or("nothing says it");
        let why = format!("the kind of part is open: {ask}");
        return Err((stop(Slice::Outline, &why), mm));
    };
    let [a, b, c] = its.long.as_slice() else {
        return Err((stop(Slice::Outline, "the part has not three lengths"), mm));
    };
    // A length that no number says and no sure scale measures is a question: no part is built around a guess.
    if let Some(open) = [a, b, c].into_iter().find(|one| one.how == How::Open) {
        let why = format!(
            "a length of the part is open: {}: {}",
            open.along, open.says
        );
        return Err((stop(Slice::Outline, &why), mm));
    }
    let mut form = Claim::only(match kind {
        Kind::Turned => Form::Turned,
        Kind::Flat => Form::Flat,
        Kind::Prismatic => Form::Prismatic,
    });
    for says in its.asides() {
        form.doubt(Slice::Outline, Doubt::Outline(says));
    }
    let long = [a, b, c].map(|one| {
        let mut claim = Claim::only(one.mm.filter(|_| one.how != How::Open));
        claim.inherit(of_ties(file, tied, &one.sizes));
        if one.how != How::Said {
            let says = format!("{}: {}", one.along, one.says);
            claim.doubt(Slice::Outline, Doubt::Outline(says));
        }
        claim
    });
    Ok(Outer {
        body: Body { form, long },
        mm,
    })
}

/// What is settled about the whole sheet. The unit is the one that the reader took; the scales are those of the new ties. A
/// projection that nothing names is open: `which` is the one that is tried, and the other one stands beside it.
pub fn settled(read: &Read, tied: &Tied, which: Projection) -> Settled<Doubt> {
    let file = &read.file;
    let unit = match file.drawing.unit {
        Some(Its::Inch) => Unit::Inch,
        _ => Unit::Mm,
    };
    let mut unit = Claim::only(unit);
    if read.guesses.unit.is_some() {
        let says = read.unit.as_ref().map(|u| u[0].clone());
        let says = says.unwrap_or_else(|| "The unit of the sheet is not named".into());
        unit.doubt(
            Slice::Settle,
            Doubt::Join(Own::Unit(format!("{says}. Check the unit."))),
        );
    }
    let projection = match named(file) {
        Some(named) => Claim::only(named),
        None => {
            let other = match which {
                Projection::First => Projection::Third,
                Projection::Third => Projection::First,
            };
            Claim::among(Slice::Settle, which, vec![other], Margin::Narrow)
        }
    };
    Settled {
        unit,
        projection,
        scales: tied.solved.scales.clone(),
    }
}

/// The projection that the sheet names, by a word or by its symbol.
pub fn named(file: &File) -> Option<Projection> {
    match *file.drawing.projection {
        Some(Stands::First) => Some(Projection::First),
        Some(Stands::Third) => Some(Projection::Third),
        None => None,
    }
}
