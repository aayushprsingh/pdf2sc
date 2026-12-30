//! The faults: one thing changed at a time, and two at once, by rule. The same seed gives the same cases.
//! Provenance: original code; the numbers by chance are those of a linear congruential generator, as in any textbook.

use super::sheets::Sheet;
use serde_json::{Value, json};

pub struct Case {
    pub kind: &'static str,
    /// The sizes that are wrong, by their numbers.
    pub wrong: Vec<usize>,
    pub what: String,
    pub file: Value,
}

pub const SEED: u64 = 301;

pub struct Chance(pub u64);

impl Chance {
    /// One of so many.
    pub fn of(&mut self, many: usize) -> usize {
        let next = self.0.wrapping_mul(6_364_136_223_846_793_005);
        self.0 = next.wrapping_add(1_442_695_040_888_963_407);
        (self.0 >> 33) as usize % many.max(1)
    }
}

fn number(value: f64) -> String {
    let text = format!("{value:.4}");
    text.trim_end_matches('0').trim_end_matches('.').to_string()
}

/// Puts another number to a size, with its text.
pub fn set(file: &mut Value, i: usize, value: f64) {
    let one = &mut file["dimensions"][i];
    let sign = match one["kind"].as_str() {
        Some("diameter") => "\u{d8}",
        Some("radius") => "R",
        _ => "",
    };
    // The number is what stands there.
    let read: f64 = number(value).parse().unwrap_or(value);
    let text = format!("{sign}{}", number(value));
    (one["text"], one["value"]) = (json!(text), json!(read));
}

pub fn value(file: &Value, i: usize) -> f64 {
    file["dimensions"][i]["value"].as_f64().unwrap_or(0.0)
}

fn kind(file: &Value, i: usize) -> &str {
    file["dimensions"][i]["kind"].as_str().unwrap_or_default()
}

/// The number with another digit at one place.
fn other_digit(of: f64, chance: &mut Chance) -> f64 {
    let text = number(of);
    let is_digit = |i: &usize| text.as_bytes()[*i].is_ascii_digit();
    let digits: Vec<usize> = (0..text.len()).filter(is_digit).collect();
    loop {
        let at = digits[chance.of(digits.len())];
        let mut new = text.clone();
        new.replace_range(at..=at, &chance.of(10).to_string());
        let new: f64 = new.parse().unwrap_or(0.0);
        if new > 0.0 && new != of {
            return new;
        }
    }
}

/// A 6 that was read as an 8, or an 8 as a 6: the first one there.
fn six_or_eight(of: f64) -> Option<f64> {
    let mut text = number(of);
    let at = text.find(['6', '8'])?;
    let other = if &text[at..=at] == "6" { "8" } else { "6" };
    text.replace_range(at..=at, other);
    text.parse().ok()
}

pub fn cases(sheet: &Sheet) -> Vec<Case> {
    let mut chance = Chance(SEED);
    let mut out = Vec::new();
    let right = &sheet.file;
    let all = right["dimensions"].as_array().map_or(0, Vec::len);
    let is_size = |i: &usize| ["length", "diameter", "radius"].contains(&kind(right, *i));
    let sizes: Vec<usize> = (0..all).filter(is_size).collect();
    let is_inch = right["dimensions"][sizes[0]]["unit"] == "inch";
    // An inch that was taken for a mm, or the other way round.
    let factor = if is_inch { 25.4 } else { 1.0 / 25.4 };
    let mut add = |kind, wrong: &[usize], what: String, change: &dyn Fn(&mut Value)| {
        let mut file = right.clone();
        change(&mut file);
        out.push(Case {
            kind,
            wrong: wrong.to_vec(),
            what,
            file,
        });
    };
    for &i in &sizes {
        let (was, its) = (value(right, i), kind(right, i));
        let mut changed = vec![
            ("one digit", other_digit(was, &mut chance)),
            ("a lost point", 10.0 * was),
            ("the other unit", was * factor),
        ];
        changed.extend(six_or_eight(was).map(|new| ("6 for 8", new)));
        for (kind, new) in changed {
            let what = format!("{i}: {} for {}", number(new), number(was));
            add(kind, &[i], what, &|f| set(f, i, new));
        }
        // None of those that are left is wrong.
        let what = format!("{i}: no {}", number(was));
        add(super::MISSING, &[], what, &|f| {
            if let Some(all) = f["dimensions"].as_array_mut() {
                all.remove(i);
            }
        });
        if its != "length" {
            let other = if its == "radius" {
                "diameter"
            } else {
                "radius"
            };
            let what = format!("{i}: {other} {}", number(was));
            add("radius or diameter", &[i], what, &|f| {
                f["dimensions"][i]["kind"] = json!(other);
                set(f, i, was);
            });
            let count = right["dimensions"][i]["count"].as_u64().unwrap_or(1);
            let less = (count > 2).then(|| count - 1);
            for new in [count + 1].into_iter().chain(less) {
                let what = format!("{i}: {new}X for {count}X");
                add("a wrong count", &[i], what, &|f| {
                    f["dimensions"][i]["count"] = json!(new);
                });
            }
        }
        // The next one of its kind with another number: the two numbers stand at each other's line.
        let other = |k: &&usize| **k > i && kind(right, **k) == its && value(right, **k) != was;
        if let Some(&k) = sizes.iter().find(other) {
            let new = value(right, k);
            let what = format!("{i} and {k}: {} and {}", number(was), number(new));
            add("at the neighbour's line", &[i, k], what, &|f| {
                set(f, i, new);
                set(f, k, was);
            });
        }
        let k = sizes[chance.of(sizes.len())];
        if k != i {
            let [a, b] = [i, k].map(|n| other_digit(value(right, n), &mut chance));
            let what = format!("{i} and {k}: {} and {}", number(a), number(b));
            add("two at once", &[i, k], what, &|f| {
                set(f, i, a);
                set(f, k, b);
            });
        }
    }
    out
}
