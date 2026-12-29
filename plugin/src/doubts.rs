//! What the person should know about a size of the file, whatever the design has: why it cannot be taken, and what is open.
//! Provenance: original code.

use crate::file::{About, Kind};
use crate::kept::Size;
use crate::number;

fn note(about: Option<About>) -> String {
    let about = match about {
        Some(About::Thread) => " about a thread",
        Some(About::Material) => " about the material",
        Some(About::Depth) => " about a depth",
        Some(About::Surface) => " about the surface",
        _ => "",
    };
    format!("A note{about}, not a size.")
}

/// Why a size cannot be taken at all.
pub fn refused(size: &Size) -> Option<String> {
    if size.kind == Kind::Note {
        let open = if size.confirmed {
            ""
        } else {
            " Nobody has confirmed it."
        };
        return Some(note(size.about) + open);
    }
    if size.value.is_none() || size.unit.is_none() || size.text.is_none() {
        return Some("The number is missing. Add it on the web page.".into());
    }
    (!size.confirmed).then(|| "Nobody has confirmed it. Confirm it on the web page.".into())
}

/// What the person should know about the size itself. True when it needs a look before it is taken.
pub fn doubts(size: &Size, out: &mut Vec<String>) -> bool {
    let mut ask = false;
    if let Some(tap) = &size.tap {
        out.push(format!("On the drawing stands \"{}\".", tap.note));
        if tap.assumed {
            out.push(format!("Assumed: the usual drill for {}. If yours is another one, write it into the note on the web page, or change it in the design.", tap.name));
        }
        if tap.left {
            out.push("A left-hand thread: check this. Only its hole is made here.".into());
        }
    }
    if size.doubtful {
        out.push("Marked as doubtful: look at the drawing again.".into());
        ask = true;
    }
    if let Some(measured) = &size.misfit {
        out.push(format!(
            "Does not fit its marks on the drawing: they measure {measured}."
        ));
        ask = true;
    }
    let beside = size.beside.as_deref().zip(size.unit);
    if beside.is_some_and(|(words, unit)| number::other_unit(words, unit)) {
        out.push(
            "Beside it stands another unit than that of the number. Is the number right?".into(),
        );
        ask = true;
    }
    if !size.placed && size.kind != Kind::Note {
        out.push("It has no place on the drawing.".into());
    }
    if let Some(others) = &size.others {
        out.push(format!("It could also be read as {others}."));
    }
    if let Some(first) = &size.first {
        out.push(format!("Corrected: {first}."));
    }
    if size.count > 1 {
        out.push(format!("{} times on the part.", size.count));
    }
    ask
}
