//! Prints for each PDF what the importer's reader says about its unit, as JSON, one line for a file, for ../run.py.
//! Usage: pdf2sc-unit-probe [--unnamed] <file.pdf>... With `--unnamed` the sheet is asked as if it did not name its unit, as in
//! reader/tests/unit_signs.rs. Provenance: original code.

use pdf2sc_reader::sizes::{Says, Unit};
use pdf2sc_reader::{Drawing, Refusal};
use serde_json::{Value, json};

fn read(data: Vec<u8>, unnamed: bool) -> Result<Value, Refusal> {
    let page = Drawing::open(data)?.read(0)?;
    let mut sizes = page.sizes()?;
    let named = sizes.unit;
    let both = sizes.both.is_some();
    if unnamed {
        sizes.marks = Default::default();
        sizes.general.unit = None;
    }
    let signs = page.unit_signs(&sizes);
    // The same order as in `taken` of plugin/importer/src/unit.rs.
    let (state, unit) = if sizes.foreign.is_some() {
        ("asked", None)
    } else if let (Some(unit), false) = (named, unnamed) {
        ("taken", Some(unit))
    } else if sizes.units.len() > 1 && !unnamed {
        ("asked", None)
    } else {
        match signs.says() {
            // By the way its numbers are written: a guess that is said first, unless the person wants none.
            Says::Likely(unit) | Says::Written(unit) => ("marked", Some(unit)),
            Says::Differ | Says::TooFew => ("asked", None),
        }
    };
    let texts: Vec<&str> = page.texts.iter().map(|t| t.text.as_str()).collect();
    let list = sizes.sizes.iter().map(|s| {
        let tolerance = s.tolerance.map(|t| [t.upper, t.lower]);
        json!({"text": s.text, "value": s.value, "others": s.others, "doubts": s.doubts.len(), "tolerance": tolerance})
    });
    Ok(json!({
        "state": state, "unit": unit.map(|u| u.to_string()), "named": named.map(|u| u.to_string()), "both": both,
        "differ": signs.says() == Says::Differ,
        "mm": signs.of(Unit::Mm), "inch": signs.of(Unit::Inch),
        "sizes": list.collect::<Vec<_>>(), "texts": texts,
        "left": sizes.left.iter().map(|l| l.text.as_str()).collect::<Vec<_>>(),
        "notes": sizes.notes.iter().map(|n| n.text.as_str()).collect::<Vec<_>>(),
    }))
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut paths: Vec<String> = std::env::args().skip(1).collect();
    let unnamed = paths.first().is_some_and(|p| p == "--unnamed");
    if unnamed {
        paths.remove(0);
    }
    for path in paths {
        let line = read(std::fs::read(path)?, unnamed)
            .unwrap_or_else(|why| json!({"state": "asked", "refused": why.to_string()}));
        println!("{line}");
    }
    Ok(())
}
