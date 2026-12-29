//! Prints for each PDF what the importer's reader finds on its first page, and which limits then hold for each size by the plugin's own
//! rules: one line of JSON for a file, for tests/charts/tolerances/run.py. Usage: tolerance-probe <file.pdf>...
//! Provenance: original code. It decides nothing itself: `reader/` reads, and `holds` of `plugin/` says what the general tolerance gives.

use pdf2sc_plugin::file::{self, File};
use pdf2sc_plugin::holds::{Whole, its_fit, whole};
use pdf2sc_reader::sizes::{About, Doubt, For, General, Kind, Note, Rule, Size, Sizes, Topic};
use pdf2sc_reader::{Drawing, Page, Refusal};
use serde_json::{Value, json};
use std::error::Error;

fn kind(size: &Size) -> &'static str {
    match size.kind {
        Kind::Length => "length",
        Kind::Diameter => "diameter",
        Kind::Radius => "radius",
        Kind::Angle => "angle",
    }
}

fn plugin_kind(kind: Kind) -> file::Kind {
    match kind {
        Kind::Length => file::Kind::Length,
        Kind::Diameter => file::Kind::Diameter,
        Kind::Radius => file::Kind::Radius,
        Kind::Angle => file::Kind::Angle,
    }
}

fn rule(r: &Rule) -> Value {
    let (of, places) = match r.of {
        For::All => ("all", None),
        For::Decimals(places) => ("decimals", places),
        For::Fractions => ("fraction", None),
        For::Angles => ("angle", None),
    };
    json!({"for": of, "places": places, "upper": r.tolerance.upper, "lower": r.tolerance.lower})
}

/// As the importer hands it over (`general` in plugin/importer/src/sheet.rs): only when it holds without a question.
fn general(g: &General) -> Option<Value> {
    if !g.sure() {
        return None;
    }
    let rules: Vec<Value> = match g.standard {
        Some(_) => Vec::new(),
        None => g.rules.iter().map(rule).collect(),
    };
    Some(json!({"from": "drawing", "text": g.text, "standard": g.standard, "rules": rules}))
}

/// The words beside a size, as `words` in plugin/importer/src/sizes.rs puts them together.
fn words(size: &Size) -> String {
    let mut all = size.words.clone();
    if size.reference {
        all.insert(0, "for reference".into());
    }
    all.join(", ")
}

/// One size in a file of dimensions (docs/format.md), so that the plugin's rules can be asked about it.
fn in_file(page: &Page, sizes: &Sizes, size: &Size) -> Result<File, Box<dyn Error>> {
    let unit = sizes.unit.map(|u| u.to_string());
    let own = match size.kind {
        Kind::Angle => Some("degree".to_string()),
        _ => unit.clone(),
    };
    let beside = Some(words(size)).filter(|w| !w.is_empty());
    let nothing = json!({"part_name": null, "drawing_number": null, "revision": null, "material": null, "scale": null});
    let mut drawing = json!({
        "sha256": "0".repeat(64), "file_name": null, "kind": "pdf", "turn": 0, "unit": unit, "unit_from": "drawing",
        "page": {"number": 1, "of": 1, "width": page.width, "height": page.height, "unit": "pt"},
        "scale": null, "projection": null, "lines": null, "title_block": nothing, "views": [],
    });
    if let Some(general) = general(&sizes.general) {
        drawing["general_tolerance"] = general;
    }
    let one = json!({
        "id": "d1", "kind": kind(size), "about": null, "name": null, "text": size.text, "words": beside, "belongs_to": null,
        "value": size.value, "unit": own, "tolerance": null, "count": size.count, "points": [], "view": null,
        "read_by": {"who": "reader", "name": "probe"}, "confidence": null, "doubtful": false, "other_readings": [],
        "corrected_from": null, "confirmed": true,
    });
    let all = json!({"format": "pdf2sc-dimensions", "version": 2, "drawing": drawing, "dimensions": [one]});
    file::read(all.to_string().as_bytes()).map_err(|why| format!("{why:?}").into())
}

/// Which limits hold in the end, and where they come from: a size for reference or a basic one has none, then its own numbers, its
/// fit, and the general tolerance, in the order of docs/decisions/57-tolerances.md.
fn holds(page: &Page, sizes: &Sizes, size: &Size) -> Result<Value, Box<dyn Error>> {
    if size.reference {
        return Ok(json!({"from": "reference"}));
    }
    if size.basic {
        return Ok(json!({"from": "basic"}));
    }
    if let Some(t) = size.tolerance {
        return Ok(json!({"from": "size", "upper": t.upper, "lower": t.lower}));
    }
    if let Some(fit) = its_fit(plugin_kind(size.kind), &words(size)) {
        return Ok(json!({"from": "fit", "fit": fit}));
    }
    // `whole` gives nothing to a size without a value, and a file cannot hold one without its place.
    if size.value.is_none() {
        return Ok(json!({"from": "none", "why": "it has no value"}));
    }
    // A file that the plugin refuses is a fault of this probe or of the reader, never a size without a tolerance: the run stops.
    let file = in_file(page, sizes, size)?;
    let first = file.dimensions.first();
    Ok(match first.and_then(|d| whole(d, &file.drawing)) {
        Some(Whole::Gives { tolerance, by, .. }) => {
            json!({"from": "note", "upper": tolerance.upper, "lower": tolerance.lower, "by": by})
        }
        Some(Whole::None(why)) => json!({"from": "none", "why": why}),
        None => json!({"from": "none"}),
    })
}

fn doubts(all: &[Doubt]) -> Vec<String> {
    all.iter().map(ToString::to_string).collect()
}

fn size(page: &Page, sizes: &Sizes, s: &Size) -> Result<Value, Box<dyn Error>> {
    // As `is_doubtful` in plugin/importer/src/sizes.rs, and a number that nobody can say for sure.
    let marked =
        !s.doubts.is_empty() || !s.others.is_empty() || s.fits == Some(false) || s.value.is_none();
    Ok(json!({
        "kind": kind(s), "text": s.text, "value": s.value, "words": s.words, "count": s.count, "others": s.others,
        "corners": s.corners, "marked": marked, "doubts": doubts(&s.doubts), "told": s.told, "joined": !s.points.is_empty(),
        "holds": holds(page, sizes, s)?,
    }))
}

fn note(n: &Note) -> Value {
    let about = match n.about {
        About::Thread => "thread",
        About::Depth => "depth",
        About::Other => "other",
    };
    json!({
        "about": about, "text": n.text, "count": n.count, "corners": n.corners, "marked": !n.doubts.is_empty(),
        "doubts": doubts(&n.doubts),
    })
}

fn sheet(path: &str) -> Result<Value, Box<dyn Error>> {
    // read_upright, as the importer does it.
    let (page, _) = Drawing::open(std::fs::read(path)?)?.read_upright(0)?;
    let sizes = page.sizes()?;
    let g = &sizes.general;
    let asked = g.questions.iter();
    let asked = asked.map(|q| json!({"text": q.text, "why": q.why.to_string()}));
    // What the report says about texts that no size has: a tolerance that is left over there is no silent loss.
    let asides = page.asides(&sizes);
    let of = |topics: &[Topic]| -> Vec<&[String; 2]> {
        let mine = asides.iter().filter(|a| topics.contains(&a.topic));
        mine.flat_map(|a| &a.each).collect()
    };
    let all = sizes.sizes.iter().map(|s| size(&page, &sizes, s));
    let left = sizes.left.iter();
    let left = left.map(|l| json!({"text": l.text, "why": l.why.said(), "corners": l.corners}));
    Ok(json!({
        "unit": sizes.unit.map(|u| u.to_string()),
        "sizes": all.collect::<Result<Vec<_>, _>>()?,
        "notes": sizes.notes.iter().map(note).collect::<Vec<_>>(),
        "general": {
            "sure": g.sure(), "text": g.text, "standard": g.standard, "rules": g.rules.iter().map(rule).collect::<Vec<_>>(),
            "questions": asked.collect::<Vec<_>>(), "angles": g.angles,
        },
        "loose": of(&[Topic::Tolerances]),
        "unused": of(&[Topic::Notes, Topic::TitleBlock, Topic::Marks]),
        "left": left.collect::<Vec<_>>(),
    }))
}

fn main() -> Result<(), Box<dyn Error>> {
    for path in std::env::args().skip(1) {
        let line = match sheet(&path) {
            Ok(line) => line,
            // The reader may refuse a sheet, and that is an answer. All else is a fault, and the run stops.
            Err(why) if why.is::<Refusal>() => json!({"refused": why.to_string()}),
            Err(why) => return Err(format!("{path}: {why}").into()),
        };
        println!("{line}");
    }
    Ok(())
}
