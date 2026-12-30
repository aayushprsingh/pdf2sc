//! Turned round (#301): sheets on which nothing is wrong must not be stopped, nor asked about. Other sizes at the same lines, rounded
//! to one, two or three decimals, so that a chain differs from its total in the last one; tolerances; marks that are a little off.
//! And sheets that say that they are not to scale. Provenance: original code.

use super::faults::{Chance, SEED, set, value};
use super::sheets::Sheet;
use serde_json::{Value, json};

pub struct Right {
    pub kind: &'static str,
    pub what: String,
    pub file: Value,
}

const TIMES: [f64; 6] = [1.0 / 3.0, 2.0 / 3.0, 0.937, 1.017, 1.271, 1.7];
/// Sheets with a note that has a number of its own: with other sizes they would need another note.
const NOTED: [&str; 4] = [
    "a pin",
    "a thread",
    "the plate of the examples",
    "the shop sheet",
];
/// mm of a tolerance.
const BANDS: [f64; 3] = [0.05, 0.1, 0.3];
/// Points: so far a mark can be off in a good PDF.
const OFF: f64 = 0.1;
/// Their lines are wrong on purpose.
const NOT_TO_SCALE: &str = "not to scale, and says so";

fn cut(of: f64, decimals: i32) -> f64 {
    let by = 10_f64.powi(decimals);
    (of * by).round() / by
}

/// Each mark of a size as far off as it can be in a good PDF, by chance.
pub fn marks_off(file: &mut Value, chance: &mut Chance) {
    for size in file["dimensions"].as_array_mut().into_iter().flatten() {
        if !["length", "diameter", "radius"].contains(&size["kind"].as_str().unwrap_or_default()) {
            continue;
        }
        for at in size["points"].as_array_mut().into_iter().flatten() {
            for k in 0..2 {
                let by = OFF * (chance.of(201) as f64 / 100.0 - 1.0);
                at[k] = json!(at[k].as_f64().unwrap_or(0.0) + by);
            }
        }
    }
}

pub fn rights(sheet: &Sheet) -> Vec<Right> {
    let right = &sheet.file;
    let many = right["dimensions"].as_array().map_or(0, Vec::len);
    let kind = |i: usize| right["dimensions"][i]["kind"].as_str().unwrap_or_default();
    let is_size = |i: &usize| ["length", "diameter", "radius"].contains(&kind(*i));
    let sizes: Vec<usize> = (0..many).filter(is_size).collect();
    let is_inch = right["dimensions"][sizes[0]]["unit"] == "inch";
    let mut chance = Chance(SEED);
    let mut out = Vec::new();
    let mut add = |kind, what: String, file| out.push(Right { kind, what, file });
    let others = !NOTED.contains(&sheet.name);
    for times in TIMES.into_iter().filter(|_| others) {
        for decimals in if is_inch { 3..=4 } else { 1..=3 } {
            let mut file = right.clone();
            for &i in &sizes {
                set(&mut file, i, cut(value(right, i) * times, decimals));
            }
            add(
                "rounded",
                format!("x {times:.3}, {decimals} decimals"),
                file,
            );
        }
    }
    for band in BANDS.map(|mm| if is_inch { mm / 25.4 } else { mm }) {
        let mut file = right.clone();
        for &i in &sizes {
            file["dimensions"][i]["tolerance"] = json!({"upper": band, "lower": -band});
        }
        add("tolerances", format!("{band:.3}"), file);
    }
    for turn in 0..8 {
        let mut file = right.clone();
        marks_off(&mut file, &mut chance);
        add("marks a little off", turn.to_string(), file);
    }
    // A hole is in no chain, so that the sizes still agree with one another.
    for &i in sizes.iter().filter(|i| kind(**i) == "diameter") {
        for times in [0.9, 1.1] {
            let mut file = right.clone();
            set(&mut file, i, value(right, i) * times);
            file["drawing"]["title_block"]["scale"] = json!("NOT TO SCALE");
            add(NOT_TO_SCALE, format!("{i} x {times}"), file);
        }
    }
    out
}
