//! The sizes that no text gives and the lines show (#201): with "Stop and tell me" the report has all of them in one list, with what the
//! lines say; else they are in the part, each with "?? check this:".
//! Provenance: original code; what is measured, `plugin/src/measured.rs` says.

use crate::answers::long;
use crate::ask::Question;
use crate::part::Why;
use crate::points::ROW;
use crate::sizes::Read;
use crate::thoughts::listed;
use crate::tried::Way;
use pdf2sc_plugin::answers::{ONE_VIEW, has_thickness, missing, thick};
use pdf2sc_plugin::assume::Taken;
use pdf2sc_plugin::build::Stop;
use pdf2sc_plugin::file::{File, Kind};
use pdf2sc_plugin::first::largest;
use pdf2sc_plugin::measured::measure;

/// The reason of the importer itself (reasons.txt).
const LINES: &str = "sizes that no text gives, and the lines of the drawing show them";

/// `measure`, also when the thickness is still to come: it is another answer. Then the new sizes stand behind the others.
/// Also whether it is.
fn with_any_thickness(file: &mut File, mm: Option<f64>) -> Result<(Vec<Taken>, bool), Stop> {
    let why = match measure(file, true) {
        Ok(all) => return Ok((all, false)),
        Err(why) => why,
    };
    if why.rule != ONE_VIEW || has_thickness(file) {
        return Err(why);
    }
    let n = file.dimensions.len();
    thick(file, mm.filter(|mm| *mm > 0.0).unwrap_or(largest(file)));
    let mut done = measure(file, true);
    file.dimensions.remove(n);
    if let Ok(all) = &mut done {
        all.iter_mut().for_each(|t| t.size -= 1);
    }
    done.map(|all| (all, true))
}

/// `Ø11 mm`, `R3 mm` or `20 mm`.
fn called(file: &File, i: usize) -> String {
    let d = &file.dimensions[i];
    let factor = file.drawing.unit.map_or(1.0, |u| u.factor());
    let sign = match d.kind {
        Kind::Diameter => "\u{d8}",
        Kind::Radius => "R",
        _ => "",
    };
    format!("{sign}{}", long(d.value.unwrap_or(0.0) * factor, file))
}

/// What the lines make of the missing sizes, a sentence for each kind: all of them when they fit into a row, else how many there are
/// and from where to where they go. The list of all stands behind the rows then.
fn shown(file: &File, new: &[Taken]) -> Vec<String> {
    let kinds = [
        (Kind::Length, "length", "lengths"),
        (Kind::Diameter, "diameter", "diameters"),
        (Kind::Radius, "radius", "radii"),
    ];
    let mut out = Vec::new();
    for (kind, one, many) in kinds {
        let its = |t: &&Taken| file.dimensions[t.size].kind == kind;
        let its: Vec<usize> = new.iter().filter(its).map(|t| t.size).collect();
        let value = |i: &usize| file.dimensions[*i].value.unwrap_or(0.0);
        let least = its.iter().min_by(|a, b| value(a).total_cmp(&value(b)));
        let most = its.iter().max_by(|a, b| value(a).total_cmp(&value(b)));
        let (Some(least), Some(most)) = (least, most) else {
            continue;
        };
        let all = listed(its.iter().map(|i| called(file, *i)));
        let named = format!("The lines show the {one} {all}.");
        let row = format!("The lines show the {many} {all}.");
        out.push(match its.len() {
            1 => named,
            _ if row.chars().count() <= ROW => row,
            n => format!(
                "The lines show {n} {many}, from {} to {}.",
                called(file, *least),
                called(file, *most)
            ),
        });
    }
    out
}

/// Puts the measured sizes to the others, or asks. `no_lines`: it is known that the lines do not show them.
pub fn measured(
    mut read: Read,
    thickness: Option<f64>,
    way: Way,
    no_lines: bool,
) -> Result<Read, Why> {
    let lacks = missing(&mut read.file).is_err();
    let all = (lacks && !no_lines).then(|| with_any_thickness(&mut read.file, thickness).ok());
    let Some((new, is_open)) = all.flatten() else {
        return Ok(read);
    };
    if way == Way::Ask {
        let all = listed(new.iter().map(|t| called(&read.file, t.size)));
        let shown = shown(&read.file, &new).join(" ");
        let about = match new.len() {
            1 => format!("1 size was not found. {shown}"),
            many => format!("{many} sizes were not found. {shown}"),
        };
        let more = format!("What the lines show, one by one: {all}.");
        // All that is missing is said at once.
        let is_typed = thickness.is_some_and(|mm| mm > 0.0);
        let about = if is_open && !is_typed {
            format!("How thick it is was not found either: type it too. {about}")
        } else {
            about
        };
        return Err(Why {
            about,
            more,
            ..Why::new(LINES)
        });
    }
    read.guesses.steps += usize::from(!new.is_empty());
    read.guesses.measured += new.len();
    for t in new {
        let ask = Question::new(t.ask, t.whole);
        read.doubts.entry(t.size).or_default().push(ask);
    }
    Ok(read)
}
