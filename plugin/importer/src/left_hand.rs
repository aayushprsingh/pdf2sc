//! Left-hand threads (#301). SolidCraft can put a thread on the wall of a hole that changes nothing about its shape and says which
//! way it winds: a left-hand thread gets one. Where that is not possible, its hole or its shaft is made as it is, and marked.
//! Provenance: original code; the fields are those that SolidCraft 0.76.0 writes itself after its command `solid.thread`.

use crate::ask::Question;
use crate::compare::Host;
use crate::cutters::on_part;
use crate::model::{Curve, Feature, How};
use crate::part::{Built, Params};
use crate::solid::{P3, Solid, others};
use pdf2sc_plugin::build::hand::is_left;
use pdf2sc_plugin::build::num::sizes_in;
use pdf2sc_plugin::build::threads::{Thread, thread};
use pdf2sc_plugin::file::{About, File, Kind};
use pdf2sc_plugin::kept::Size;
use pdf2sc_plugin::row::Row;
use pdf2sc_plugin::{CHECK, short};
use serde_json::{Value, json};

/// mm: beside the wall of a hole, on both sides of it.
const BESIDE: f64 = 0.01;
/// A share of the size: a shaft for a thread is as wide as it, or turned a little smaller.
const NEAR: f64 = 0.02;

/// A left-hand thread of the drawing.
#[derive(Clone, Debug)]
pub struct Left {
    /// `M10x1.5`, or the whole note when only that is known.
    name: String,
    /// What SolidCraft calls it, `1/2-13 UNC`, when the note says enough for that.
    called: Option<String>,
    /// The size of its hole or its shaft, by its number, and as the drawing has it. None: nobody knows which one it is.
    at: Option<(usize, String)>,
    /// It is in a hole, and goes as far as that.
    whole: bool,
}

/// The name that SolidCraft has for a thread: `M10x1.5`, and in inches with the series that the note names. Without a series it takes
/// none, and which one is meant is not for us to say.
fn called(name: &str, note: &str) -> Option<String> {
    if name.starts_with('M') {
        return Some(name.into());
    }
    let words = note.to_ascii_uppercase();
    let series = words
        .split(|c: char| !c.is_ascii_alphanumeric())
        .find_map(|word| match word {
            "UNC" | "NC" => Some("UNC"),
            "UNF" | "NF" => Some("UNF"),
            "UNEF" => Some("UNEF"),
            "UN" => Some("UN"),
            _ => None,
        })?;
    Some(format!("{name} {series}"))
}

/// What the note of a thread says of the size that it stands at: its name, from and to how many mm, and whether it goes as far as
/// its hole. None: that is not known.
fn said(note: &str, unit: pdf2sc_plugin::file::Unit) -> Option<(String, [f64; 2], bool)> {
    Some(match thread(note, unit) {
        Thread::Hole(t) | Thread::NoDrill(t) => {
            let whole = !t.deep.is_some_and(|d| d.of_drill);
            (t.name, [(1.0 - NEAR) * t.core, t.major], whole)
        }
        Thread::Outside(wide) => (
            short(note, 24),
            [(1.0 - NEAR) * wide, (1.0 + NEAR) * wide],
            false,
        ),
        Thread::Open(..) => return None,
    })
}

/// The left-hand threads that the notes of the file name, each with its size on the part.
pub fn lefts(file: &File, sizes: &[Size], rows: &[Row], params: &Params) -> Vec<Left> {
    let unit = file.drawing.unit.unwrap_or(pdf2sc_plugin::file::Unit::Mm);
    let is_there = |i: &usize| params.names[*i].is_some();
    let its = |i: usize| (i, rows[i].size.clone());
    let drilled: Vec<usize> = (0..sizes.len())
        .filter(|i| sizes[*i].tap.as_ref().is_some_and(|t| t.left))
        .filter(is_there)
        .collect();
    let mut out = Vec::new();
    for d in &file.dimensions {
        let text = d.text.as_deref().filter(|_| d.about == Some(About::Thread));
        let Some(note) = text.filter(|t| is_left(t)) else {
            continue;
        };
        let Some((name, range, whole)) = said(note, unit) else {
            out.push(Left {
                name: short(note, 24),
                called: None,
                at: None,
                whole: false,
            });
            continue;
        };
        let called = called(&name, note);
        let own = |i: &&usize| sizes[**i].tap.as_ref().is_some_and(|t| t.name == name);
        let mut found: Vec<usize> = drilled.iter().filter(own).copied().collect();
        if found.is_empty() {
            // It stands at a hole or a shaft that has a size of its own.
            let fits = |i: &usize| {
                let mm = params.values[*i];
                sizes[*i].kind == Kind::Diameter && mm >= range[0] && mm <= range[1]
            };
            let all = (0..sizes.len()).filter(is_there).filter(fits);
            found = all.collect();
            if found.len() > 1 {
                found.clear();
            }
        }
        if found.is_empty() {
            out.push(Left {
                name: name.clone(),
                called: called.clone(),
                at: None,
                whole,
            });
        }
        out.extend(found.into_iter().map(|i| Left {
            name: name.clone(),
            called: called.clone(),
            at: Some(its(i)),
            whole,
        }));
    }
    out
}

/// A place on the wall of a round hole, at the middle of its longest part.
fn wall(solid: &Solid, axis: usize, centre: [f64; 2], radius: f64) -> Option<P3> {
    let [a, b] = others(axis);
    let at = |angle: f64, far: f64| {
        let mut p = [0.0; 3];
        p[a] = centre[0] + far * angle.cos();
        p[b] = centre[1] + far * angle.sin();
        p
    };
    // Not along an axis, where another cut can end just there.
    [0.7, 2.3, 3.9, 5.4].into_iter().find_map(|angle| {
        let spans = solid.along(at(angle, radius + BESIDE), axis);
        let long = |s: &[f64; 2]| s[1] - s[0];
        let span = spans
            .into_iter()
            .max_by(|s, t| long(s).total_cmp(&long(t)))?;
        let middle = f64::midpoint(span[0], span[1]);
        let mut inside = at(angle, radius - BESIDE);
        inside[axis] = middle;
        let mut on = at(angle, radius);
        on[axis] = middle;
        (!solid.has(inside)).then_some(on)
    })
}

/// The threads for these holes as features of the design. `first`: the id of the first feature; each has a sketch and a solid
/// (features.rs). None when one of them has no wall that is known.
fn features(built: &Built, holes: &[&Left], first: u64) -> Option<Vec<Value>> {
    let mut out = Vec::new();
    for left in holes {
        let size = left.at.as_ref()?.0;
        let before = out.len();
        for (n, f) in built.features.iter().enumerate() {
            if f.how != How::Cut {
                continue;
            }
            for (k, face) in circles(f, size, built.params.values[size]) {
                let on = wall(&built.solid, f.axis, face, built.params.values[size] / 2.0)?;
                let id = first + 2 * built.features.len() as u64 + out.len() as u64;
                let mut thread = json!({
                    "id": id, "name": format!("Left-hand thread {}", left.name), "type": "thread", "designation": left.called,
                    "face": on, "face_names": [format!("F{}:side:c{}", first + 2 * n as u64 + 1, k + 1)], "hand": "left",
                });
                // Not written: SolidCraft takes it for a metric one.
                let series = left.called.as_deref().and_then(|c| c.split_once(' '));
                if let Some((_, series)) = series {
                    thread["series"] = json!(series.to_ascii_lowercase());
                }
                out.push(thread);
            }
        }
        if out.len() == before {
            return None;
        }
    }
    Some(out)
}

/// The circles of a cut that have this size as their diameter, by their number.
fn circles(f: &Feature, size: usize, wide: f64) -> Vec<(usize, [f64; 2])> {
    let is = |c: &Curve| match c {
        Curve::Circle { centre, diameter } => {
            let own = sizes_in(&diameter.text).eq([size]) && diameter.value == wide;
            own.then(|| on_part(f.axis, centre))
        }
        _ => None,
    };
    let all = f.curves.iter().enumerate();
    all.filter_map(|(k, c)| Some((k, is(c)?))).collect()
}

impl Left {
    /// SolidCraft can perhaps make it: its hole, its length and its name are known.
    fn can(&self) -> bool {
        self.whole && self.at.is_some() && self.called.is_some()
    }

    /// A row about a thread that SolidCraft has as the drawing says it.
    fn made(&self) -> [String; 2] {
        [
            format!("The thread {} is left-hand, in the design too", self.name),
            "SolidCraft shows it on the wall of its hole. It cuts nothing: the hole has the size of the drill.".into(),
        ]
    }
}

/// What came of the left-hand threads: the features for them, and the rows of the report about them.
#[derive(Default)]
pub struct Made {
    pub features: Vec<Value>,
    pub made: Vec<[String; 2]>,
    /// Those that nobody can find on the part.
    pub lost: Vec<[String; 2]>,
}

/// The threads that SolidCraft can make. `works`: whether it builds the part with these features, and then has so many left-hand
/// threads. Every other one is marked at its size.
pub fn make(
    built: &mut Built,
    first: u64,
    mut works: impl FnMut(&Built, &[Value]) -> Result<(), String>,
) -> Made {
    let all = std::mem::take(&mut built.lefts);
    let mut out = Made::default();
    if all.is_empty() {
        return out;
    }
    let holes: Vec<&Left> = all.iter().filter(|l| l.can()).collect();
    let threads =
        features(built, &holes, first).ok_or("the wall of its hole is not known".to_string());
    let threads = threads.and_then(|t| works(built, &t).map(|()| t));
    let is_made = threads.is_ok() && !holes.is_empty();
    // Why there is none, for a hole that could have one.
    let mut why = String::new();
    match threads {
        Ok(features) => out.features = features,
        Err(its) => why = format!(" SolidCraft does not show it: {its}."),
    }
    for left in &all {
        match &left.at {
            Some(_) if is_made && left.can() => {
                let row = left.made();
                if !out.made.contains(&row) {
                    out.made.push(row);
                }
            }
            Some((size, text)) => {
                let why = if left.can() { why.as_str() } else { "" };
                built.params.ask(*size, text, &question(&left.name, why));
            }
            None => out.lost.push([
                format!("The left-hand thread {}: check this", short(&left.name, 24)),
                "It is not known at which hole or shaft of the part it is, and nothing in the design is left-hand.".into(),
            ]),
        }
    }
    built.lefts = all;
    out
}

fn question(name: &str, why: &str) -> Question {
    let whole = format!(
        "Left-hand thread {name}: check this. Only its hole or its shaft is made, and nothing else in the design says that it is left-hand.{why}"
    );
    Question::new("left-hand thread: check this", whole)
}

impl Params {
    /// Marks a size that is a parameter already.
    pub fn ask(&mut self, size: usize, text: &str, question: &Question) {
        let name = self.names[size].clone().unwrap_or_default();
        let Some(its) = self.all.iter_mut().find(|p| p["name"] == name.as_str()) else {
            return;
        };
        let comment = its["comment"].as_str().unwrap_or_default();
        let comment = comment.strip_prefix(CHECK).unwrap_or(comment);
        its["comment"] = json!(format!("{CHECK}{} {comment}", question.whole));
        self.asked
            .entry(size)
            .or_default()
            .push(question.whole.clone());
        self.checks.push(crate::part::Check {
            size: text.into(),
            name,
            ask: question.short.clone(),
            whole: question.whole.clone(),
        });
    }
}

/// Whether SolidCraft made these features in the design that it was given last. It says of each only whether it has a fault: an
/// importer may not ask it about threads. That they are left-hand is seen in `tests/charts/whole`.
pub fn has(host: &mut dyn Host, threads: &[Value]) -> Result<(), String> {
    let reply = host.run("document.inspect", &json!({}))?;
    let steps = reply["timeline"].as_array().map_or(&[][..], Vec::as_slice);
    let is_made = |t: &Value| {
        let step = steps.iter().find(|s| s["id"] == t["id"]);
        step.is_some_and(|s| {
            s["type"] == "ThreadFeature" && s["error"].is_null() && s["warning"].is_null()
        })
    };
    if threads.iter().all(is_made) {
        Ok(())
    } else {
        Err("it did not make the thread".into())
    }
}

#[cfg(test)]
mod tests {
    use super::{called, said};
    use pdf2sc_plugin::file::Unit;

    #[test]
    fn a_thread_has_the_name_that_solidcraft_has_for_it() {
        for (name, note, right) in [
            ("M10x1.5", "M10 LH", Some("M10x1.5")),
            ("1/2-13", "1/2-13 UNC-2B LH", Some("1/2-13 UNC")),
            ("1/4-28", "1/4-28NF LH", None),
            ("1/4-28", "1/4-28 NF LH", Some("1/4-28 UNF")),
            ("1/2-13", "1/2-13 LH", None),
        ] {
            assert_eq!(called(name, note).as_deref(), right, "{note}");
        }
    }

    /// How far a thread goes is known when it goes as far as its hole.
    #[test]
    fn a_shaft_and_a_drill_with_its_own_depth_are_not_whole() {
        for (note, right) in [
            ("M10 LH THRU", true),
            ("M8 LH 14 DEEP, DRILL 19 DEEP", false),
            ("M20 x 1.5 - 6g LH", false),
        ] {
            let whole = said(note, Unit::Mm).map(|(_, _, whole)| whole);
            assert_eq!(whole, Some(right), "{note}");
        }
    }
}
