//! What tests/sheets/steps.py measures is the importer that a person gets: `steps` without any true answer comes to the same end as
//! `open`. Original code.

use pdf2sc_importer::Want;
use pdf2sc_importer::compare::Host;
use pdf2sc_importer::steps::{Given, steps};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};

/// It takes down the design that SolidCraft would build, and builds nothing.
#[derive(Default)]
struct Asked(Option<Value>);

impl Host for Asked {
    fn stage(&mut self, design: &str) -> Result<(), String> {
        self.0 = serde_json::from_str(design).ok();
        Err("nobody is here".into())
    }

    fn run(&mut self, _: &str, _: &Value) -> Result<Value, String> {
        Err("nobody is here".into())
    }
}

/// The sizes and the features of a part, or none.
fn part(design: Option<Value>) -> Option<[Value; 2]> {
    design.map(|d| ["params", "features"].map(|k| d[k].clone()))
}

fn agree(path: &Path) -> bool {
    let bytes = std::fs::read(path).expect("the drawing");
    let mut asked = Asked::default();
    let opened = pdf2sc_importer::open(bytes.clone(), "sheet.pdf", Want::default(), &mut asked);
    let own = steps(bytes, &json!(null), Given::Nothing);
    assert_eq!(opened.is_ok(), own.is_ok(), "{}", path.display());
    let own = part(own.ok().and_then(|o| o.1));
    let has_part = own.is_some();
    // Two designs are too long to be shown.
    let its = part(asked.0);
    assert_eq!(has_part, its.is_some(), "{}", path.display());
    assert!(own == its, "another part: {}", path.display());
    has_part
}

#[test]
fn steps_come_to_the_same_end_as_open() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/drawings");
    let folder = std::env::var_os("STEPS_SHEETS").map_or(folder, PathBuf::from);
    let all = std::fs::read_dir(folder).expect("the drawings");
    let all = all.map(|f| f.expect("a file").path());
    let all: Vec<PathBuf> = all
        .filter(|p| p.extension().is_some_and(|e| e == "pdf"))
        .collect();
    let parts = all.iter().filter(|p| agree(p)).count();
    println!("{} drawings, {parts} with a part", all.len());
    assert!(parts > 0 && parts < all.len());
}
