//! Parts that the design has already and that use the same parameters: a new value changes them too (#54). SolidCraft
//! does not say where a parameter is used. So before a click the names of the bodies and the comments of the parameters
//! say it, and afterwards what SolidCraft measures of each body.
//! Provenance: original code; the measures are those of SolidCraft's `inspect.measure`.

use crate::design::Parameter;
use crate::kept::Kept;
use crate::part::{Part, plain};
use crate::row::{Call, Row, written};
use crate::short;
use serde_json::Value;

/// More bodies than this are not measured: one reply of SolidCraft holds at most 1 MiB.
pub const MOST: usize = 500;

fn is_change(call: &Call) -> bool {
    call.command == "parameters.change" && call.value.is_some()
}

/// Whether one of these calls gives a parameter another value.
pub fn changes(calls: &[Call]) -> bool {
    calls.iter().any(is_change)
}

/// Whether the body has the name that the plugin gives to a part from the drawing of this parameter.
fn is_from(body: &str, p: &Parameter) -> bool {
    let Some(mark) = p.mark() else {
        return false;
    };
    let facts = plain(mark.facts);
    let has = |from: &str| {
        let hash = from.strip_prefix("drawing ").filter(|h| h.len() == 8);
        !from.is_empty()
            && (facts.ends_with(&format!("from {from}"))
                || hash.is_some_and(|h| mark.hash.starts_with(h)))
    };
    body.match_indices("from ").any(|(at, word)| {
        let from = &body[at + word.len()..];
        // The second part from one drawing has a number behind its name.
        let bare = from.trim_end_matches(|c: char| c.is_ascii_digit());
        has(from) || (bare.len() < from.len() && has(bare.trim_end()))
    })
}

fn parameter<'a>(design: &'a [Parameter], name: &str) -> Option<&'a Parameter> {
    design.iter().find(|p| p.name == name)
}

/// The bodies that were built from the drawing of one of these parameters.
fn known<'a>(bodies: &'a [String], from: &[&Parameter]) -> Vec<&'a str> {
    let mine = |b: &&String| from.iter().any(|p| is_from(b, p));
    bodies.iter().filter(mine).map(String::as_str).collect()
}

fn quoted(names: &[&str]) -> String {
    let all: Vec<String> = names.iter().map(|n| format!("\"{n}\"")).collect();
    short(&all.join(", "), 300)
}

/// The parts from the same drawing that share a size with the one that can be built now. `bodies`: those of the design.
fn shared<'a>(
    kept: &Kept,
    rows: &[Row],
    design: &[Parameter],
    bodies: &'a [String],
) -> Vec<&'a str> {
    let Part::Can(plan) = &kept.part else {
        return Vec::new();
    };
    let used = |i: &usize| parameter(design, rows.get(*i)?.leads.as_deref()?);
    let used: Vec<&Parameter> = plan.sizes.iter().filter_map(used).collect();
    known(bodies, &used)
}

/// What stands above the table: which parts of the design the ticks change too, or which ones will share their sizes
/// with the new one. Empty when there is no such part.
pub fn before(kept: &Kept, rows: &[Row], design: &[Parameter], bodies: &[String]) -> String {
    if bodies.is_empty() {
        return String::new();
    }
    let change = |r: &Row| {
        let call = r.call.as_ref().filter(|c| r.ticked && is_change(c))?;
        let p = parameter(design, call.args["name"].as_str()?)?;
        let new = call.args["expression"].as_str()?;
        Some((p, format!("{} ({}, then {new})", p.name, written(p, None))))
    };
    let (changed, texts): (Vec<&Parameter>, Vec<String>) = rows.iter().filter_map(change).unzip();
    if changed.is_empty() {
        let built = |b: &String| kept.built.as_ref() == Some(b);
        if bodies.iter().any(built) {
            return String::new(); // it is not built twice
        }
        return sharing(kept, rows, design, bodies).trim_start().into();
    }
    let texts = short(&texts.join(", "), 300);
    let who = match known(bodies, &changed)[..] {
        [] => "every part of the design that uses a ticked size changes too".into(),
        ref old => format!(
            "the design has {} from these sizes, and the ticks change that too",
            quoted(old)
        ),
    };
    format!(
        "Look first: {who}: {texts}. To keep it as it is, open the file in a new design and build the new part there."
    )
}

/// That a part from before has the same sizes as the new one; empty when none has.
pub fn sharing(kept: &Kept, rows: &[Row], design: &[Parameter], bodies: &[String]) -> String {
    match shared(kept, rows, design, bodies)[..] {
        [] => String::new(),
        ref old => format!(
            " The design has {} from the same sizes: change one later, and both parts change.",
            quoted(old)
        ),
    }
}

/// Whether two measures are the same but for the last digits.
fn same(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Array(a), Value::Array(b)) => {
            a.len() == b.len() && a.iter().zip(b).all(|(a, b)| same(a, b))
        }
        (Value::Object(a), Value::Object(b)) => {
            a.len() == b.len() && a.iter().all(|(k, v)| b.get(k).is_some_and(|w| same(v, w)))
        }
        _ => match (a.as_f64(), b.as_f64()) {
            (Some(a), Some(b)) => (a - b).abs() <= 1e-7 * a.abs().max(b.abs()).max(1.0),
            _ => a == b,
        },
    }
}

/// The names of the bodies of `was` that are not so in `now`.
fn unlike<'a>(was: &'a Value, now: &Value) -> Vec<&'a str> {
    let list = |v: &'a Value| v.get("bodies").and_then(Value::as_array);
    let empty = Vec::new();
    let now = now
        .get("bodies")
        .and_then(Value::as_array)
        .unwrap_or(&empty);
    let as_it_was = |old: &Value| {
        now.iter().any(|new| {
            let keys = ["name", "volume_mm3", "area_mm2", "center_of_mass", "bbox"];
            keys.iter().all(|k| same(&old[*k], &new[*k]))
        })
    };
    let other = list(was).into_iter().flatten().filter(|b| !as_it_was(b));
    other.filter_map(|b| b["name"].as_str()).collect()
}

/// What the result says about the parts from before, when a size has got another value. `design` and `bodies`: as they
/// were; `was` and `now`: what SolidCraft measured of all bodies, null when there were too many.
pub fn after(
    calls: &[Call],
    design: &[Parameter],
    bodies: &[String],
    was: &Value,
    now: &Value,
) -> String {
    if !changes(calls) || bodies.is_empty() {
        return String::new();
    }
    if was.is_null() || now.is_null() {
        return " The design has too many parts to measure them all: look which ones use the changed sizes, they changed too."
            .into();
    }
    let changed = unlike(was, now);
    let calls = calls.iter().filter(|c| is_change(c));
    let from: Vec<&Parameter> = calls
        .filter_map(|c| parameter(design, c.args["name"].as_str()?))
        .collect();
    let mut open = known(bodies, &from);
    open.retain(|b| !changed.contains(b));
    let mut out = String::new();
    if !changed.is_empty() {
        out += &format!(
            " These parts of the design used the changed sizes and changed too: {}.",
            quoted(&changed)
        );
    }
    if !open.is_empty() {
        out += &format!(
            " Look at {} too: it is from the same drawing, and a hole in it can have moved.",
            quoted(&open)
        );
    }
    if out.is_empty() {
        out = " The other parts are measured as before.".into();
    }
    out
}
