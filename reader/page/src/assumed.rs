//! What was assumed about the whole sheet, because no word on it says it (#303). It goes into the work, so that the page, the plugin and
//! the design each say it (docs/decisions/303-assumed-about-the-sheet.md).
//! Provenance: original code; the sentences are after those of `plugin/importer/src`, of this repository.

use pdf2sc_reader::Page;
use pdf2sc_reader::sizes::{Both, Holes, Sizes, Unit};
use serde_json::{Value, json};

/// Letters of all rows of a table together: a text of the file has at most 500.
const ROWS: usize = 300;

fn unit(both: &Both, unit: Unit) -> String {
    let its = match unit {
        Unit::Mm => "millimeters",
        Unit::Inch => "inches",
    };
    let apart = (both.apart * 1000.0).round() / 1000.0;
    let apart = if apart > 0.0 {
        format!("up to {apart} mm apart ({} and {})", both.inch, both.mm)
    } else {
        "and they agree".into()
    };
    format!(
        "The sheet gives sizes in both units, {apart}, and no words say which one counts. The {its} were taken."
    )
}

fn rows(holes: &Holes) -> String {
    let all: Vec<&str> = holes.off.iter().map(|o| o.text.as_str()).collect();
    let all = all.join("; ");
    let short: String = all.chars().take(ROWS).collect();
    let more = if short.len() < all.len() { "..." } else { "" };
    format!(
        "No circle fits this in the table of holes: {short}{more}. Compare the holes of the part with the drawing."
    )
}

/// Each with what it is about, in the words of docs/format.md.
fn list(page: &Page, sizes: &Sizes) -> Vec<(&'static str, String)> {
    let mut out = Vec::new();
    if let Some(which) = page.projection().filter(|_| page.projection_is_drawn()) {
        out.push(("projection", format!(
            "The {which}-angle projection is from the symbol on the sheet. No word on the sheet names it. If the symbol is wrong, the part is mirrored."
        )));
    }
    if let Some((both, its)) = sizes.both.as_ref().zip(sizes.unit) {
        out.push(("unit", unit(both, its)));
    }
    if let Some(holes) = &sizes.holes {
        if holes.radius > 0.0 {
            out.push(("origin", format!(
                "The small circle at \"{}\" is no hole. It marks the origin of the table of holes.",
                holes.said
            )));
        }
        if !holes.off.is_empty() {
            out.push(("holes", rows(holes)));
        }
    }
    out
}

pub fn all(page: &Page, sizes: &Sizes) -> Vec<Value> {
    let all = list(page, sizes).into_iter();
    all.map(|(about, text)| json!({"about": about, "text": text}))
        .collect()
}

/// The same for the lists of the page, which name the rows of the table by themselves.
pub fn told(page: &Page, sizes: &Sizes) -> Vec<String> {
    let all = list(page, sizes).into_iter();
    all.filter(|(about, _)| *about != "holes")
        .map(|(_, text)| format!("Assumed: {text}"))
        .collect()
}
