//! The slice alone, for sheets/score.py: each line of the input is the key of one sheet (the true answers of the slices before,
//! as sheets/key.py writes them), each line of the output is what the slice found, or `{"failed": why}`.
//! Usage: cargo run --release --example features < keys. Provenance: original code.

mod key;

use pdf2sc_features::features;
use serde_json::{Value, json};
use std::io::{BufRead, Write};

fn answer(line: &str) -> Result<Value, String> {
    let given: Value = serde_json::from_str(line).map_err(|why| why.to_string())?;
    let owned = key::read(&given)?;
    Ok(key::told(&features(&owned.sheet())))
}

fn main() -> std::io::Result<()> {
    let mut out = std::io::stdout().lock();
    for line in std::io::stdin().lock().lines() {
        let got = answer(&line?).unwrap_or_else(|why| json!({"failed": why}));
        writeln!(out, "{got}")?;
    }
    Ok(())
}
