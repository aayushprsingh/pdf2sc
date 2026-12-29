//! What the importer has after each step, for tests/sheets/steps.py. Each line of the input is a job, `{"sheet": a PDF, "labels": its
//! labels or null, "given": 0 to 3, "design": where to write the part or null}`, and each line of the output is its answer.
//! `"paint": a PNG file` paints the first page instead.
//! Usage: cargo run --release --example steps < jobs. Provenance: original code.

use pdf2sc_importer::steps::{Given, steps};
use pdf2sc_reader::Drawing;
use serde_json::{Value, json};
use std::io::{BufRead, Write};

type Any = Box<dyn std::error::Error>;

fn paint(sheet: &str, to: &str) -> Result<Value, Any> {
    let picture = Drawing::open(std::fs::read(sheet)?)?.paint(0)?;
    let picture = picture.ok_or("the page cannot be painted")?;
    std::fs::write(to, &picture.png)?;
    Ok(json!({"pixels": picture.pixels}))
}

fn answer(job: &Value) -> Result<Value, Any> {
    let sheet = job["sheet"].as_str().ok_or("a job without a sheet")?;
    if let Some(to) = job["paint"].as_str() {
        return paint(sheet, to);
    }
    let labels = match job["labels"].as_str() {
        Some(path) => serde_json::from_slice(&std::fs::read(path)?)?,
        None => Value::Null,
    };
    let given = Given::new(job["given"].as_u64().unwrap_or(0));
    let (out, design) = match steps(std::fs::read(sheet)?, &labels, given) {
        Ok(got) => got,
        Err(why) => (json!({"refused": why.to_string()}), None),
    };
    if let (Some(design), Some(path)) = (design, job["design"].as_str()) {
        std::fs::write(path, design.to_string())?;
    }
    Ok(out)
}

fn main() -> Result<(), Any> {
    let mut out = std::io::stdout().lock();
    for line in std::io::stdin().lock().lines() {
        let got = serde_json::from_str(&line?).map_err(Any::from);
        let got = got.and_then(|job| answer(&job));
        let got = got.unwrap_or_else(|why| json!({"failed": why.to_string()}));
        writeln!(out, "{got}")?;
    }
    Ok(())
}
