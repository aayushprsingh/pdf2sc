//! What the person typed into the form that SolidCraft shows before it opens the drawing (#188), put to the sizes that were read.
//! An answer that is not needed is not used, and that is said. An answer that is missing is the reason why there is no part.
//! Provenance: original code; which answer is missing, `plugin/src/answers.rs` says.

use crate::ask::Question;
use crate::measured::measured;
use crate::one_plate::{Edge, one_plate, says_thickness};
use crate::part::{Built, Why, refusal};
use crate::sizes::Read;
use crate::thick::in_order;
use pdf2sc_plugin::answers::{ONE_VIEW, centered, has_thickness, missing, thick};
use pdf2sc_plugin::assume::assume;
use pdf2sc_plugin::build::all_through::HAS_FLOOR;
use pdf2sc_plugin::build::bites::AS_THE_EDGE;
use pdf2sc_plugin::build::floors::{AS_DEEP, DEEPER, NOT_SHOWN, TOO_DEEP};
use pdf2sc_plugin::build::look_odd::Yes;
use pdf2sc_plugin::build::num::sizes_in;
use pdf2sc_plugin::build::places::AGREE;
use pdf2sc_plugin::build::plan::{Which, plan_with};
use pdf2sc_plugin::build::thread_depth::CAN_BE_DEEPER;
use pdf2sc_plugin::build::turned_reading::NO_SIGN;
use pdf2sc_plugin::build::unseen::ONLY_END;
use pdf2sc_plugin::file::{File, Kind, Unit};
use pdf2sc_plugin::measure::tidy;
use pdf2sc_plugin::short;
use pdf2sc_reader::sizes::Aside;
use serde_json::Value;

/// The reasons of the importer itself (reasons.txt).
const MIDDLE: &str = "places that are only drawn in the middle";
const BELOW: &str = "a thickness below zero";
const NOTHING: &str = "a thickness of next to nothing";
const BEYOND: &str = "a thickness beyond any size";
/// No size of a file is larger, in the unit of the drawing (plugin/src/rules.rs).
const LARGEST: f64 = 1e6;
const BOTH: &str = "only one view, and places that are only drawn in the middle";
/// Letters of a text of the sheet in a row.
const TEXT: usize = 24;
/// Texts about the thickness that have a row of their own. The notes stand among the others in the report too.
const NOTES: usize = 5;

/// The answers, as the form has them. SolidCraft gives a length in mm, whatever unit the person typed.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Answers {
    /// None also for 0, which an empty field may give. One below zero is refused when the part needs it.
    pub thickness: Option<f64>,
    /// What is drawn in the middle is meant to be there.
    pub middle: bool,
    /// It is one flat plate, cut right through.
    pub plate: bool,
    /// What no text gives is to be measured on the lines.
    pub measure: bool,
    /// One line that does not fit the others is no reason to build nothing.
    pub despite: bool,
}

impl Answers {
    /// SolidCraft 0.76.0 sorts the fields by these names as soon as a file is chosen, whatever order plugin.json declares: so the
    /// names are such that the order is right.
    pub fn new(options: &Value) -> Self {
        let ticked = |name: &str| options.get(name).and_then(Value::as_bool) == Some(true);
        let thickness = options.get("how_thick").and_then(Value::as_f64);
        Answers {
            thickness: thickness.filter(|mm| mm.is_finite() && *mm != 0.0),
            middle: ticked("middle"),
            plate: ticked("is_flat_plate"),
            measure: ticked("measure"),
            despite: ticked("odd_line"),
        }
    }

    /// The row for the tick about one line when no line was the matter. `made`: the part, when there is one.
    pub fn despite_unused(&self, made: Option<&Built>) -> Option<[String; 2]> {
        let why = match made {
            Some(built) if built.odd.is_some() => return None,
            Some(_) => "The part does not need this tick: no line speaks against it.",
            None => "There is another reason why there is no part.",
        };
        let row = "\"Build it though one line does not fit\" is ticked, and was not used";
        self.despite.then(|| [row.into(), why.into()])
    }
}

/// `10 mm`, or `0.375 in` on a sheet in inches. One that no part has is written short: `1.000e300 mm`.
pub fn long(mm: f64, file: &File) -> String {
    let unit = file.drawing.unit.unwrap_or(Unit::Mm);
    let long = mm / unit.factor();
    let number = if (1e-3..1e6).contains(&long.abs()) {
        tidy(long, 4)
    } else {
        format!("{long:.3e}")
    };
    format!("{number} {}", unit.sign())
}

/// The row for a typed thickness that changes nothing. `enough`: the sizes give a part without it.
fn not_used(mm: f64, file: &File, enough: bool) -> [String; 2] {
    let why = if has_thickness(file) {
        "The sizes have a thickness already, and that one counts. When it is wrong, correct it on the web page."
    } else if enough {
        "The part does not need it: the drawing shows its shape without it. Compare the two."
    } else {
        "There is another reason why there is no part."
    };
    let its = long(mm, file);
    [
        format!("The thickness that you typed, {its}, was not used"),
        why.into(),
    ]
}

/// The row for a typed thickness when the report asks for a tick first: the form is empty the next time.
fn again(mm: f64, file: &File) -> [String; 2] {
    if has_thickness(file) {
        return not_used(mm, file, false);
    }
    let its = long(mm, file);
    [
        format!("The thickness that you typed, {its}: type it again with the tick"),
        "No part was built, so it was not used yet.".into(),
    ]
}

/// The question about each of these sizes.
fn called(file: &File, sizes: &[usize]) -> String {
    let one = |i: &usize| {
        let d = file.dimensions.get(*i)?;
        let what = match d.kind {
            Kind::Diameter => "The hole",
            Kind::Radius => "The round",
            _ => "The distance",
        };
        let size = short(d.text.as_deref()?, TEXT);
        Some(format!("{what} {size}: is it meant to be in the middle?"))
    };
    let all: Vec<String> = sizes.iter().filter_map(one).collect();
    all.join(" ")
}

/// One view cannot show how deep a hole is. The part has it through, and the person is asked. So also when its depth is just
/// the thickness: a drawing hardly says a depth then. And when only the view of its end shows it (#201).
fn through(read: &mut Read) {
    let Ok(plan) = plan_with(&read.file, Which::None) else {
        return;
    };
    for text in &plan.assumed {
        if text.ends_with(CAN_BE_DEEPER) {
            // The hole and its depth, which is a size of its own.
            for i in sizes_in(text) {
                let whole = "The note of the thread gives one depth. The drill often goes deeper than the thread.";
                let ask = Question::new("is the hole deeper?", whole);
                read.doubts.entry(i).or_default().push(ask);
            }
            continue;
        }
        let mut ask = "does it go through?";
        let whole = if text.ends_with(NOT_SHOWN) {
            "Nothing beside its size says how deep it is, and one view cannot show it."
        } else if text.ends_with(ONLY_END) {
            "Nothing beside its size says how deep it is, and only the view of its end shows it for sure."
        } else if text.ends_with(AS_DEEP) {
            "Its depth is the thickness of the part. Compare both with the drawing."
        } else if text.contains(HAS_FLOOR) {
            "The drawing shows its floor, and the note ALL HOLES THROUGH says that it goes through."
        } else if text.ends_with(NO_SIGN) {
            ask = "is it a diameter?";
            "No sign for a diameter was read beside it. It goes across the middle of the part from edge to edge."
        } else if text.ends_with(AS_THE_EDGE) {
            ask = "is it as deep as its edge?";
            "No text says how deep this round is. It was cut as deep as the edge that it lies in."
        } else {
            continue;
        };
        if let Some(i) = sizes_in(text).next() {
            let ask = Question::new(ask, whole);
            read.doubts.entry(i).or_default().push(ask);
        }
    }
}

/// Puts the answers to the sizes, or says which one is missing. `asides`: what stands on the sheet and is in no size.
/// First the rows of the report about the thickness that was typed: it has them with a part and without.
pub fn answered(
    read: Read,
    typed: Answers,
    asides: &[Aside],
) -> (Vec<[String; 2]>, Result<Read, Why>) {
    let mut read = read;
    read.file.despite = typed.despite.then_some(Yes::Any);
    let mut rows = Vec::new();
    let mut edge = Edge::default();
    let again = typed.thickness.map(|mm| again(mm, &read.file));
    let has = has_thickness(&read.file);
    let both = one_plate(read, typed).and_then(|put| {
        rows.extend(put.row);
        edge = put.edge;
        measured(put.read, typed, put.no_lines)
    });
    let mut read = match both {
        Ok((read, row)) => {
            rows.extend(row);
            read
        }
        Err(why) => {
            rows.extend(again.filter(|_| has || !says_thickness(&why)));
            return (rows, Err(why));
        }
    };
    let mut lacks = match missing(&mut read.file) {
        Ok(lacks) => lacks,
        Err(mut stop) => {
            rows.extend(typed.thickness.map(|mm| not_used(mm, &read.file, false)));
            // Nothing that was typed is in the sizes yet: the thickness is one of them, and the form cannot change it.
            if stop.rule == TOO_DEEP {
                stop.rule = DEEPER.into();
            }
            return (rows, Err(refusal(read.file, &stop)));
        }
    };
    if let Some(mm) = typed.thickness {
        if lacks.thickness && mm < 0.0 {
            return (rows, Err(Why::new(BELOW)));
        }
        // To the builder two places that are so close are one, so nothing could be compared with the drawing.
        if lacks.thickness && mm <= AGREE {
            return (rows, Err(Why::new(NOTHING)));
        }
        if lacks.thickness && mm / read.file.drawing.unit.unwrap_or(Unit::Mm).factor() > LARGEST {
            return (rows, Err(Why::new(BEYOND)));
        }
        if lacks.thickness {
            thick(&mut read.file, mm);
            lacks.thickness = false;
            let its = long(mm, &read.file);
            // It can be left over from another drawing, and the sheet is hidden: so the report always has it.
            let (row, ask) = edge.beside(mm, &read.file);
            rows.push(row);
            let last = read.file.dimensions.len() - 1;
            read.doubts.entry(last).or_default().extend(ask);
            let material = read.file.drawing.title_block.material.as_ref();
            for text in in_order(material, asides).into_iter().take(NOTES) {
                let text = short(&text, TEXT);
                rows.push([
                    format!("Check the thickness: you typed {its}, the sheet says \"{text}\""),
                    "The part gets what you typed.".into(),
                ]);
            }
        } else {
            rows.push(not_used(mm, &read.file, true));
        }
    }
    if typed.middle && !lacks.thickness {
        centered(&mut read.file, &std::mem::take(&mut lacks.middle));
    }
    let rule = match (lacks.thickness, lacks.middle.is_empty()) {
        (false, true) => {
            match assume(&mut read.file, true) {
                Err(stop) => return (rows, Err(refusal(read.file, &stop))),
                Ok(all) => {
                    for t in all {
                        let ask = Question::new(t.ask, t.whole);
                        read.doubts.entry(t.size).or_default().push(ask);
                    }
                }
            }
            through(&mut read);
            return (rows, Ok(read));
        }
        (true, true) => ONE_VIEW,
        (true, false) => BOTH,
        (false, false) => MIDDLE,
    };
    let about = match lacks.middle.as_slice() {
        [] => String::new(),
        all => called(&read.file, all),
    };
    let why = Why {
        about,
        ..Why::new(rule)
    };
    (rows, Err(why))
}
