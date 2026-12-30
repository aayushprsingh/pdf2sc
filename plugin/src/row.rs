//! One row of the table: a size of the file beside what the open design has, everything that the person
//! should know about it, and what a tick would do.
//! Provenance: original code.

use crate::design::Parameter;
use crate::doubts::{doubts, refused};
use crate::file::{Kind, Unit};
use crate::found::{Found, copies, find, lost, twin};
use crate::holds::Whole;
use crate::kept::{Kept, Size};
use crate::measure::tidy;
use crate::{comment, number, short};
use serde_json::{Value, json};
use std::hash::{DefaultHasher, Hash, Hasher};

/// One call to SolidCraft that a tick stands for.
#[derive(Clone, Debug, PartialEq)]
pub struct Call {
    pub command: &'static str,
    pub args: Value,
    /// The value that SolidCraft must give back, in mm or degrees.
    pub value: Option<f64>,
}

#[derive(Default)]
pub struct Row {
    pub id: String,
    pub name: String,
    pub size: String,
    pub design: String,
    pub remark: String,
    pub ticked: bool,
    /// What Make parameters does when it is ticked; none when it cannot be ticked.
    pub call: Option<Call>,
    /// Something is open: it is never ticked by itself.
    pub ask: bool,
    /// The design has this size already, from this mark.
    pub settled: bool,
    /// The design may have it already, exactly so, but no key proves it.
    pub unsure: bool,
    /// It was assumed, and the person has another value in the design, which is the one to build with.
    pub changed: bool,
    /// And that one is not between the core and the outside of its thread.
    pub unfit: bool,
    /// It is in the design and not in the file.
    pub gone: bool,
    /// Its name is not the one that the file gives it.
    pub renamed: bool,
    /// The parameter that the row speaks about.
    pub leads: Option<String>,
}

impl Row {
    /// What a tick is for: when this has changed, the person has to look again.
    pub fn seen(&self) -> u64 {
        let mut all = DefaultHasher::new();
        (&self.name, &self.size, &self.design, &self.remark).hash(&mut all);
        let call = self.call.as_ref();
        call.map(|c| (c.command, c.args.to_string())).hash(&mut all);
        all.finish()
    }

    pub fn is_new(&self) -> bool {
        self.call
            .as_ref()
            .is_some_and(|c| c.command == "parameters.add")
    }
}

/// The number of an expression that is no more than a number and its unit, and that unit.
fn plain(p: &Parameter) -> Option<&str> {
    let text = p.expression.trim();
    let number = text.trim_end_matches(|c: char| c.is_alphabetic() || c == '°');
    number::is_plain(number.trim_end()).then(|| &text[number.len()..])
}

/// How the design writes the parameter's value; behind a formula or another unit stands what it is.
pub fn written(p: &Parameter, unit: Option<Unit>) -> String {
    let text = p.expression.trim();
    let its = plain(p).map(|u| if u.is_empty() { &p.unit } else { u });
    let shown = if plain(p) == Some("") {
        format!("{text} {}", p.unit)
    } else {
        short(text, 60)
    };
    let usual = if p.is_angle() { Unit::Degree } else { Unit::Mm };
    let unit = unit
        .filter(|u| (*u == Unit::Degree) == p.is_angle())
        .unwrap_or(usual);
    match p.value {
        _ if its == Some(unit.sign()) => shown,
        Some(v) => format!("{shown} = {} {}", tidy(v / unit.factor(), 9), unit.sign()),
        None => format!("{shown} (SolidCraft has no value for it)"),
    }
}

/// What stands on the drawing, with its tolerance.
fn shown(size: &Size) -> String {
    let text = size.text.as_deref().unwrap_or("?");
    let (Some(value), Some(unit)) = (size.value, size.unit) else {
        return text.into();
    };
    // As the sheet writes it: `6 mm` on a sheet in inches. A number that only the file has is cut after four decimals.
    let plain = match number::size(text, value, size.kind, unit) {
        Ok(read) if read.as_written => read.expression,
        _ => format!("{} {}", tidy(value, 4), unit.sign()),
    };
    let sign = match size.kind {
        Kind::Diameter => "Ø",
        Kind::Radius => "R",
        _ => "",
    };
    let tolerance = size
        .tolerance
        .map_or(String::new(), |t| format!(" {}", comment::tolerance(t)));
    let deep = if size.deep { " deep" } else { "" };
    format!("{sign}{plain}{tolerance}{deep}")
}

/// The change that makes `p` this size: none when it is so already, an error when it cannot be one.
fn change(
    p: &Parameter,
    read: &number::Size,
    value: f64,
    unit: Unit,
    mark: &str,
) -> Result<Option<Call>, ()> {
    let fits = if unit == Unit::Degree {
        p.is_angle()
    } else {
        p.is_length()
    };
    if !fits {
        return Err(());
    }
    let comment = comment::put(p.comment(), mark);
    let near = |v: f64| (v - value).abs() <= 1e-9 * value;
    Ok(if !p.value.is_some_and(near) {
        Some(Call {
            command: "parameters.change",
            args: json!({"name": p.name, "expression": read.expression, "unit": unit.sign(), "comment": comment}),
            value: Some(value),
        })
    } else if comment != p.comment() {
        Some(Call {
            command: "parameters.change",
            args: json!({"name": p.name, "comment": comment}),
            value: None,
        })
    } else {
        None
    })
}

/// What the tick would replace, so that nothing in the design gets lost unseen.
fn replaced(p: &Parameter, call: &Call, mark: &str) -> String {
    let mut out = String::new();
    if call.value.is_some() && plain(p).is_none() {
        out += " The design has a formula there, and the tick replaces it.";
    }
    if let Some(old) = p.mark().filter(|m| m.text != mark) {
        out += &format!(" Its comment says now: {}.", short(old.facts, 160));
    }
    out
}

/// The row of a size that has a number and is confirmed.
fn offer(row: &mut Row, found: &Found, size: &Size, read: &number::Size, mark: &str) -> String {
    let (Some(value), Some(unit)) = (size.value, size.unit) else {
        return String::new();
    };
    let value = value * unit.factor();
    let p = match found {
        Found::Nothing => {
            row.call = Some(Call {
                command: "parameters.add",
                args: json!({"name": row.name, "expression": read.expression, "unit": unit.sign(), "comment": mark}),
                value: Some(value),
            });
            return String::new();
        }
        Found::Taken(_) => {
            return "The design uses this name for something else. Click the row and press Rename."
                .into();
        }
        Found::Ours(p) | Found::Maybe(p) | Found::Elsewhere(p, _) => p,
    };
    let change = change(p, read, value, unit, mark);
    let told = match (found, &change) {
        (Found::Ours(_), Err(())) => {
            "In the design it is another kind of size. Delete it there first.".into()
        }
        (Found::Ours(_), Ok(None)) => {
            row.settled = true;
            "In the design already.".into()
        }
        (Found::Ours(_), Ok(Some(c))) if c.value.is_some() && size.assumed() => {
            (row.settled, row.changed) = (true, true);
            row.unfit = !p.value.is_some_and(|v| size.fits(v));
            let unfit = if row.unfit {
                " It is not between the core and the outside of the thread: look at it again."
            } else {
                ""
            };
            format!(
                "You have another drill in the design, and the part gets that one.{unfit} Tick it to go back to the usual one."
            )
        }
        (Found::Ours(_), Ok(Some(c))) if c.value.is_some() => {
            "Different in the design. Tick it to change it.".into()
        }
        (Found::Ours(_), Ok(Some(_))) => {
            "Same size, but its comment in the design is different. Tick it to renew the comment."
                .into()
        }
        (_, change) => {
            row.ask = true;
            row.unsure = matches!(change, Ok(None));
            let who = match found {
                Found::Elsewhere(_, origin) => format!("The design has {} {origin}.", p.name),
                _ => format!(
                    "{} in the design may be this size, but it has no lasting mark that proves it.",
                    p.name
                ),
            };
            let then = match change {
                Err(()) => "It is another kind of size.".to_string(),
                Ok(None) => "If it is the same size, there is nothing to do.".into(),
                Ok(Some(c)) if c.value.is_some() => format!(
                    "Tick this only if it is the same size: then {} becomes {}.",
                    p.name, read.expression
                ),
                Ok(Some(_)) => "It has the same number. Tick this only if it is the same size: then its comment changes."
                    .into(),
            };
            format!("{who} {then} For a new size press Rename and give it a name of its own.")
        }
    };
    row.call = change.ok().flatten();
    let lost = row.call.as_ref().map(|c| replaced(p, c, mark));
    told + &lost.unwrap_or_default()
}

/// Whether the name says the words of the file: only case, and _ for a space, may differ.
fn says(name: &str, words: &str) -> bool {
    let words = words.to_lowercase();
    words.split_whitespace().collect::<Vec<_>>().join("_") == name
}

/// `gone`: the parameters of this page that the file does not have.
pub fn row(kept: &Kept, size: &Size, design: &[Parameter], gone: &[&Parameter]) -> Row {
    let found = find(kept, size, design);
    let mark = comment::mark(size, kept);
    let mut row = Row {
        id: size.id.clone(),
        size: shown(size),
        ..Row::default()
    };
    let mut remarks = Vec::new();
    if size.kind != Kind::Note {
        row.name = match &found {
            Found::Ours(p) => p.name.clone(),
            _ => size.name.clone().unwrap_or_default(),
        };
        if let Some(p) = found.parameter() {
            row.leads = Some(p.name.clone());
            let its = written(p, size.unit);
            row.design = if p.name == row.name {
                its
            } else {
                format!("{}: {its}", p.name)
            };
        }
    }
    let read = match (size.value, size.unit, &size.text) {
        (Some(value), Some(unit), Some(text)) => number::size(text, value, size.kind, unit),
        _ => Err(String::new()),
    };
    match (refused(size), &read) {
        (why, Err(wrong)) => remarks.extend(why.into_iter().chain([wrong.clone()])),
        (Some(why), Ok(_)) => remarks.push(why),
        (None, Ok(read)) => remarks.push(offer(&mut row, &found, size, read, &mark)),
    }
    if let Ok(number::Size {
        remark: Some(remark),
        ..
    }) = read
    {
        remarks.push(remark);
        row.ask = true;
    }
    row.ask |= doubts(size, &mut remarks);
    if size.kind != Kind::Note {
        if let Some(p) = twin(size, &found, design) {
            let both = if row.call.is_some() {
                " Tick this only if you want both."
            } else {
                ""
            };
            remarks.push(format!(
                "The design has {} already ({}), from another mark.{both}",
                p.name,
                written(p, size.unit)
            ));
            row.ask = true;
        } else if let Some(p) = lost(size, gone).filter(|_| row.is_new() && !size.own) {
            remarks.push(format!(
                "The design has {} ({}) from this page, and the file does not have it any more. Is this the same size, marked again? Tick this only if it is another one.",
                p.name,
                written(p, size.unit)
            ));
            row.ask = true;
        }
        if let Found::Ours(p) = found {
            let more = copies(design, p);
            if !more.is_empty() {
                remarks.push(format!(
                    "The same mark stands in the comment of {} too, and that is not changed.",
                    short(&more.join(", "), 80)
                ));
            }
        }
    }
    match (&size.general, size.unit) {
        (Some(Whole::None(why)), _) => remarks.push(format!("No general tolerance: {why}.")),
        (Some(general), Some(unit)) => {
            let text = general.text(unit).unwrap_or_default();
            remarks.push(format!("It has the {text}."));
        }
        _ => {}
    }
    if let Some(beside) = &size.beside {
        remarks.push(format!("Beside it stands \"{beside}\"."));
    }
    if let Some(words) = size.words.as_ref().filter(|w| !says(&row.name, w)) {
        remarks.push(format!("The file calls it \"{words}\"."));
        row.renamed = size.kind != Kind::Note && !matches!(found, Found::Ours(_));
    }
    remarks.retain(|r| !r.is_empty());
    row.remark = remarks.join(" ");
    row.ticked = size.ticked && row.call.is_some();
    row
}
