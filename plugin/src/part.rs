//! What the panel says about the part before and after it is built, and what has to be right before.
//! Provenance: original code.

use crate::build::Stop;
use crate::build::advice::why;
use crate::build::plan::Plan;
use crate::build::sheet::{Marked, Sheet};
use crate::build::sides::READ;
use crate::kept::Kept;
use crate::measure::tidy;
use crate::row::Row;
use crate::{found, short, tolerated};
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// What the plugin found out about the part when the file was opened.
#[derive(Serialize, Deserialize)]
pub enum Part {
    Can(Box<Plan>),
    Cannot(Stop),
}

/// Calls to SolidCraft that a click makes besides those for the sizes and the steps: the design, the table,
/// the names of the bodies, the measures and the section.
const BESIDES: usize = 32;
/// What SolidCraft gives a plugin for one click (docs/plugins.md, limits, v0.68.0).
const MOST_CALLS: usize = 256;

/// How a size is called in a text for the person.
pub fn called(rows: &[Row], i: usize) -> String {
    match rows.get(i) {
        Some(r) if r.name.is_empty() => r.size.clone(),
        Some(r) if r.unfit => format!(
            "{} ({}, as you have it in the design, which is not between the core and the outside of the thread)",
            r.name, r.design
        ),
        Some(r) if r.changed => format!("{} ({}, as you have it in the design)", r.name, r.design),
        Some(r) => format!("{} ({})", r.name, r.size),
        None => format!("size {}", i + 1),
    }
}

/// `3 sizes`, `1 size`.
pub fn sizes(n: usize) -> String {
    format!("{n} {}", if n == 1 { "size" } else { "sizes" })
}

/// The sizes that the part needs and that wait for a tick or cannot get one.
pub fn waiting(plan: &Plan, rows: &[Row]) -> Vec<usize> {
    let waits = |i: &usize| rows.get(*i).is_some_and(|r| !r.ticked && !r.settled);
    plan.sizes.iter().copied().filter(waits).collect()
}

/// Why the part cannot be built now, though its plan is right: a size is not ticked and not in the design
/// as the drawing has it.
pub fn ready(plan: &Plan, rows: &[Row]) -> Result<(), String> {
    let open: Vec<&Row> = waiting(plan, rows)
        .into_iter()
        .filter_map(|i| rows.get(i))
        .collect();
    let Some(first) = open.first() else {
        return Ok(());
    };
    let names: Vec<&str> = open.iter().map(|r| r.name.as_str()).collect();
    let text = short(&names.join(", "), 120);
    Err(if first.call.is_some() {
        format!(
            "The part needs {} that {} not ticked: {text}. Read the last column, and tick what is right.",
            sizes(open.len()),
            if open.len() == 1 { "is" } else { "are" },
        )
    } else {
        format!("The part needs {text}. Read the last column there.")
    })
}

/// The lines in the panel about the part: what will be built and what not, or why nothing can be.
pub fn lines(kept: &Kept, rows: &[Row]) -> Vec<String> {
    let name = |i: usize| called(rows, i);
    let plan = match &kept.part {
        Part::Cannot(stop) => return vec![why(stop, &name)],
        Part::Can(plan) => plan,
    };
    let mut out: Vec<String> = plan.told(&name).into();
    out.push(tolerated::before(kept, plan, rows));
    out.retain(|t| !t.is_empty());
    out.push(match (&kept.built, ready(plan, rows)) {
        (Some(body), _) => format!("It is built: \"{body}\"."),
        (None, Ok(())) => "Press Build the part when this is what you want.".into(),
        (None, Err(why)) => why,
    });
    out
}

/// Whether one click has room for so many calls for sizes and for the plan; else what to do.
pub fn room(plan: &Plan, for_sizes: usize) -> Result<(), String> {
    let steps = plan.steps.len() + plan.sheet.views.len() + BESIDES;
    if steps > MOST_CALLS {
        return Err(format!(
            "The part cannot be built: it needs {steps} calls, and SolidCraft gives a plugin {MOST_CALLS} for one click."
        ));
    }
    if steps + for_sizes > MOST_CALLS {
        return Err(
            "This is too much for one click. Press Make parameters first, then Build the part."
                .into(),
        );
    }
    Ok(())
}

/// The text with the signs that the name of a body can have.
pub fn plain(text: &str) -> String {
    let sign = |c: char| {
        if c.is_alphanumeric() || " ,.-_()".contains(c) {
            c
        } else {
            '_'
        }
    };
    text.chars().map(sign).collect()
}

/// The name of the new body: which part, and which drawing it was made from. `used`: the bodies of the design.
pub fn body_name(kept: &Kept, used: &[String]) -> String {
    let from = if kept.drawing.is_empty() {
        format!("drawing {}", &kept.hash[..kept.hash.len().min(8)])
    } else {
        kept.drawing.clone()
    };
    let name = match &kept.title {
        Some(title) if *title != from => format!("{title}, from {from}"),
        _ => format!("Part from {from}"),
    };
    let name = short(&plain(&name), 80);
    let free = |n: &String| !used.contains(n);
    let more = (2..).map(|n| format!("{name} {n}"));
    std::iter::once(name.clone())
        .chain(more)
        .find(free)
        .unwrap_or(name)
}

/// The names in the design of the sizes that the steps need, by their numbers in the file.
pub fn parameters(kept: &Kept, design: &[crate::design::Parameter]) -> Vec<Option<String>> {
    let ours = |s| match found::find(kept, s, design) {
        found::Found::Ours(p) | found::Found::Maybe(p) => Some(p.name.clone()),
        _ => None,
    };
    kept.sizes.iter().map(ours).collect()
}

/// What the built part is compared with. The size that was only assumed is the one of the design: the person may have
/// changed it there.
pub fn sheet(kept: &Kept, plan: &Plan, design: &[crate::design::Parameter]) -> Sheet {
    let mut out = plan.sheet.clone();
    for mark in &mut out.sizes {
        let Some(size) = kept.sizes.get(mark.size()).filter(|s| s.assumed()) else {
            continue;
        };
        let value = match found::find(kept, size, design) {
            found::Found::Ours(p) | found::Found::Maybe(p) => p.value,
            _ => None,
        };
        if let (Marked::Round(_, radius, ..) | Marked::Side(_, radius, _), Some(value)) =
            (mark, value)
        {
            *radius = value / 2.0;
        }
    }
    out
}

/// `120 x 80 x 10 mm`, from left to right, up and from front to back, and the volume, from the one body of `inspect.measure`.
fn measure(body: &Value) -> Option<String> {
    let end = |k: &str| -> Option<Vec<f64>> {
        let all = body.get("bbox")?.get(k)?.as_array()?;
        all.iter().map(Value::as_f64).collect()
    };
    let (low, high) = (end("min")?, end("max")?);
    let side = |k: usize| Some(tidy(high.get(k)? - low.get(k)?, 3));
    let long = READ.into_iter().map(side).collect::<Option<Vec<_>>>()?;
    let volume = body.get("volume_mm3")?.as_f64().filter(|v| *v > 0.0)?;
    Some(format!(
        "{} mm, {} cm³",
        long.join(" x "),
        tidy(volume / 1000.0, 3)
    ))
}

/// The result in words. `body`: what SolidCraft measures of it.
pub fn result(
    kept: &Kept,
    plan: &Plan,
    rows: &[Row],
    name: &str,
    body: &Value,
    made: usize,
) -> Option<String> {
    let from = if kept.drawing.is_empty() {
        "the drawing".into()
    } else {
        format!("the drawing {}", kept.drawing)
    };
    let mut out = format!(
        "Built from {from}: \"{name}\", a {}, one body of {}.",
        plan.kind,
        measure(body)?
    );
    if made > 0 {
        out += &format!(" {} made or changed.", sizes(made));
    }
    let compared: Vec<usize> = plan.sheet.sizes.iter().map(|m| m.size()).collect();
    let left = plan.sizes.iter().filter(|i| !compared.contains(i));
    let left: Vec<String> = left.map(|i| called(rows, *i)).collect();
    out += &format!(
        " Measured afterwards: {} compared by number and right, {}",
        sizes(compared.len()),
        if plan.sheet.no_witness {
            "and no view with its lines, as the sheet is not to scale".into()
        } else if plan.otherwise.is_empty() {
            "and each view looks like the drawing".into()
        } else {
            let all: Vec<String> = plan.otherwise.iter().map(|i| called(rows, *i)).collect();
            format!(
                "but the drawing shows {} in another size: look whether the number was read right",
                all.join(", ")
            )
        }
    );
    out += &if plan.over.is_empty() {
        ".".into()
    } else {
        let over = plan.over.join("; ");
        let but = if plan.otherwise.is_empty() {
            ", but for what was"
        } else {
            ". Also"
        };
        format!("{but} passed over: {over}. Look at them on the drawing.")
    };
    if !plan.assumed.is_empty() {
        out += &format!(" {}", plan.told(&|i| called(rows, i))[1]);
    }
    if !left.is_empty() {
        let all = short(&left.join(", "), 200);
        out += &if plan.sheet.no_witness {
            format!(" Not compared: {all}.")
        } else {
            format!(" Compared only by the lines of the drawing: {all}.")
        };
    }
    out += &tolerated::after(kept, plan, rows);
    Some(out + " Change a parameter and the part follows. One Undo takes all of it back.")
}
