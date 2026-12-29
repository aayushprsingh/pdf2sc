//! Slices 10 and 10b together, for sheets/score.py: each line of the input is the key of one sheet (the true answers of the
//! slices before, as slices/10-features/sheets/key.py writes them), each line of the output is the features with the depth of
//! each, or `{"failed": why}`. It also says whether a doubt that went in is in neither answer.
//! Usage: cargo run --release --example depth < keys. Provenance: original code.

#[path = "../../10-features/examples/key/mod.rs"]
mod key;

use pdf2sc_depth::{Depths, Doubt, Reach, depths};
use pdf2sc_features::features;
use pdf2sc_sheet::{Claim, Deep, lost, open};
use serde_json::{Value, json};
use std::io::{BufRead, Write};

impl From<Doubt> for key::Any {
    fn from(doubt: Doubt) -> Self {
        Self::Depth(format!("{doubt:?}"))
    }
}

fn depth(claim: &Claim<Reach, key::Any>) -> Value {
    let reach = claim.value();
    let deep = match reach.depth.deep {
        Some(Deep::Through) => json!("through"),
        Some(Deep::To(mm)) => json!(mm),
        None => Value::Null,
    };
    json!({
        "feature": reach.depth.feature, "deep": deep, "by_view": reach.depth.by_view, "by_words": reach.depth.by_words,
        "from": reach.from, "to": reach.to, "doubts": key::doubts(claim.doubts()),
    })
}

fn answer(line: &str) -> Result<Value, String> {
    let given: Value = serde_json::from_str(line).map_err(|why| why.to_string())?;
    let owned = key::read(&given)?;
    let sheet = owned.sheet();
    let found = features(&sheet);
    let deep: Depths<key::Any> = depths(&sheet, &found);
    let mut out = key::told(&found);
    out["depths"] = deep.depths.iter().map(depth).collect();
    // The one test for all slices: each doubt that went in is in what comes out.
    let after = [open(&found), open(&deep)].concat();
    out["doubts_lost"] = json!(lost(&open(&sheet), &after, &[]).len());
    Ok(out)
}

fn main() -> std::io::Result<()> {
    let mut out = std::io::stdout().lock();
    for line in std::io::stdin().lock().lines() {
        let got = answer(&line?).unwrap_or_else(|why| json!({"failed": why}));
        writeln!(out, "{got}")?;
    }
    Ok(())
}
