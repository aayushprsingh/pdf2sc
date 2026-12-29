//! One drawing through the old way, the new way and both (#301), for tests/join/score.py. Each line of the input is the path of a
//! PDF, and each line of the output is its answer: for each way the part or why there is none, and how many milliseconds it took.
//! Usage: cargo run --release --example join < paths. Provenance: original code.

use pdf2sc_importer::join::Way;
use pdf2sc_importer::join::told::Probe;
use serde_json::{Value, json};
use std::io::{BufRead, Write};
use std::time::Instant;

/// No more pages of one file are looked at.
const MOST_PAGES: usize = 30;

/// One page, and how many pages the file has.
fn answer(bytes: &[u8], page: usize) -> (Value, usize) {
    let start = Instant::now();
    let probe = match Probe::open(bytes.to_vec(), "sheet.pdf", page) {
        Ok(probe) => probe,
        Err(why) => return (json!({"refused": why.to_string()}), 0),
    };
    let mut out = json!({"read_ms": start.elapsed().as_millis() as u64});
    for (name, way) in [("old", Way::Old), ("new", Way::New), ("both", Way::Both)] {
        let start = Instant::now();
        let mut told = probe.told(way);
        told["ms"] = json!(start.elapsed().as_millis() as u64);
        out[name] = told;
    }
    (out, probe.pages())
}

fn main() -> std::io::Result<()> {
    let mut out = std::io::stdout().lock();
    for line in std::io::stdin().lock().lines() {
        let line = line?;
        let path = line.trim();
        if path.is_empty() {
            continue;
        }
        let bytes = match std::fs::read(path) {
            Ok(bytes) => bytes,
            Err(why) => {
                writeln!(out, "{}", json!({"page": 0, "failed": why.to_string()}))?;
                continue;
            }
        };
        let (mut page, mut pages) = (0, 1);
        while page < pages.min(MOST_PAGES) {
            // A fault in one drawing must not end the count of the others: it is counted as a fault.
            let got = std::panic::catch_unwind(|| answer(&bytes, page));
            let (mut got, all) = got.unwrap_or_else(|_| (json!({"panicked": true}), 0));
            got["page"] = json!(page);
            pages = pages.max(all);
            writeln!(out, "{got}")?;
            out.flush()?;
            page += 1;
        }
    }
    Ok(())
}
