//! What comes of all sheets of a folder, a line of JSON for each, for a count before and after a change of a rule (#293). It takes
//! the folders from the environment and is no test of its own:
//! `SHEETS=tests:target/sheets OUT=target/count.jsonl cargo test --release -p pdf2sc-importer --lib -- --ignored count_all_sheets`
//! Original code.

use crate::edges::Skin;
use crate::sizes::{Source, read};
use crate::solid::Solid;
use crate::tests::{MODEL, StandIn};
use crate::tried::{Tried, tried};
use crate::{Opened, open};
use pdf2sc_reader::Drawing;
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

const WORKERS: usize = 3;

fn pdfs(folder: &Path, out: &mut Vec<PathBuf>) {
    let all = std::fs::read_dir(folder).expect("a folder");
    let mut all: Vec<PathBuf> = all.map(|f| f.expect("a file").path()).collect();
    all.sort();
    for path in all {
        if path.is_dir() {
            pdfs(&path, out);
        } else if path.extension().is_some_and(|e| e == "pdf") {
            out.push(path);
        }
    }
}

/// The part that the sizes make, for the stand-in of SolidCraft.
fn made(bytes: Vec<u8>) -> Option<Tried> {
    let drawing = Drawing::open(bytes).ok()?;
    let page = drawing.read_upright(0).ok()?.0;
    let source = Source {
        name: "x.pdf",
        sha256: &"a".repeat(64),
        pages: 1,
        kind: "pdf",
    };
    let sizes = page.sizes().ok()?;
    let read = read(&page, &sizes, &source, None, MODEL.answers.doubt).ok()?;
    tried(read, MODEL.answers, &page.asides(&sizes)).1.ok()
}

/// The design and the report, with a SolidCraft that makes just the part of the sizes.
pub fn opened(bytes: &[u8]) -> Option<(Value, Value, Option<Solid>)> {
    let solid = made(bytes.to_vec()).map(|t| t.built.solid);
    let mut host = solid.as_ref().map_or_else(StandIn::default, StandIn::new);
    let Opened { design, report } = open(bytes.to_vec(), "x.pdf", MODEL, &mut host).ok()?;
    let design = serde_json::from_str(&design).expect("JSON");
    let solid = solid.filter(|_| has_part(&design));
    Some((design, report, solid))
}

fn has_part(design: &Value) -> bool {
    let features = design["features"].as_array();
    features.is_some_and(|all| all.iter().any(|f| f["operation"] == "new_body"))
}

fn line(path: &Path) -> Value {
    let bytes = std::fs::read(path).expect("a file");
    let Some((design, report, solid)) = opened(&bytes) else {
        return json!({"file": path, "part": false, "says": "not opened"});
    };
    let ends = solid.as_ref().and_then(|s| Skin::new(s).ends());
    let params = design["params"].as_array().cloned().unwrap_or_default();
    let is_marked = |p: &&Value| p["comment"].as_str().is_some_and(|c| c.starts_with("??"));
    let rows = report["items"].as_array().cloned().unwrap_or_default();
    let rows: Vec<&Value> = rows.iter().map(|r| &r["title"]).collect();
    json!({
        "file": path, "part": solid.is_some(), "volume": solid.as_ref().map(Solid::volume), "ends": ends,
        "marks": params.iter().filter(is_marked).count(), "says": report["summary"], "rows": rows,
    })
}

#[test]
#[ignore = "it counts, and needs SHEETS and OUT"]
fn count_all_sheets() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let folders = std::env::var("SHEETS").expect("SHEETS");
    let mut files = Vec::new();
    for folder in folders.split(':') {
        pdfs(&root.join(folder), &mut files);
    }
    let (next, lines) = (AtomicUsize::new(0), Mutex::new(Vec::new()));
    let work = || {
        while let Some((i, path)) = {
            let i = next.fetch_add(1, Ordering::Relaxed);
            files.get(i).map(|p| (i, p))
        } {
            let line = line(path).to_string();
            lines.lock().expect("a list").push((i, line));
        }
    };
    std::thread::scope(|scope| {
        for _ in 0..WORKERS {
            scope.spawn(work);
        }
    });
    let mut lines = lines.into_inner().expect("a list");
    lines.sort();
    let text: Vec<String> = lines.into_iter().map(|l| l.1 + "\n").collect();
    let out = root.join(std::env::var("OUT").expect("OUT"));
    std::fs::write(out, text.concat()).expect("written");
}
