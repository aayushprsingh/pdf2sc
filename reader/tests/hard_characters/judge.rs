//! What the letter net says of one picture, and whether that agrees with the list of known faults, `known.json`.
//! A letter reader with another door has to change only `asked`.
//! Provenance: original code. The list works as tests/sheets/known.json does.

use crate::draw::Picture;
use crate::faults::{Fault, drawn};
use pdf2sc_reader::scan::teach::{Net, SIGNS, seen};
use std::collections::BTreeMap;
use std::fmt;
use std::sync::OnceLock;

/// From here on the reader calls a sign sure, and below the second it does not read it (scan/text.rs).
const SURE: f32 = 0.97;
const LEAST: f32 = 0.5;
/// Signs that only their row can tell apart, and large and small letters of one form.
const SAME: [&str; 5] = ["0Oo", "1|Il", ".,", "xX", "sS"];

/// The best first.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Answer {
    Right,
    /// The right character, and the reader is not sure.
    RightDoubt,
    Nothing,
    WrongDoubt,
    /// Another character, and the reader is sure.
    Wrong,
}
use Answer::{Nothing, Right, RightDoubt, Wrong, WrongDoubt};

pub const ANSWERS: [Answer; 5] = [Right, RightDoubt, Nothing, WrongDoubt, Wrong];

impl fmt::Display for Answer {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(match self {
            Right => "right",
            RightDoubt => "right, with a doubt",
            Nothing => "nothing",
            WrongDoubt => "wrong, with a doubt",
            Wrong => "wrong",
        })
    }
}

fn twins(c: char) -> String {
    let same = SAME.iter().find(|s| s.contains(c));
    same.map_or_else(|| c.to_string(), ToString::to_string)
}

/// The character that the net sees, and how sure it is of it and its twins.
fn asked(p: &Picture) -> Option<(char, f32)> {
    static NET: OnceLock<Net> = OnceLock::new();
    let net = NET.get_or_init(|| Net::new().unwrap());
    let likely = net.likely(&seen([p.w, p.h], p.grey.clone(), p.line)?);
    let all = || SIGNS.chars().zip(&likely);
    let best = all().max_by(|a, b| a.1.total_cmp(b.1))?.0;
    let same = twins(best);
    let sure = all()
        .filter(|(c, _)| same.contains(*c))
        .map(|(_, v)| v)
        .sum();
    Some((best, sure))
}

pub fn answer(p: &Picture, wanted: char) -> Answer {
    match asked(p) {
        Some((c, sure)) if c != '\u{fffd}' && sure >= LEAST => {
            match (twins(wanted).contains(c), sure >= SURE) {
                (true, true) => Right,
                (true, false) => RightDoubt,
                (false, true) => Wrong,
                (false, false) => WrongDoubt,
            }
        }
        _ => Nothing,
    }
}

/// For each fault why it fails today, and what the net says of each character instead.
#[derive(Default)]
struct Known {
    why: String,
    is: BTreeMap<String, String>,
}

fn known() -> &'static BTreeMap<String, Known> {
    static KNOWN: OnceLock<BTreeMap<String, Known>> = OnceLock::new();
    KNOWN.get_or_init(|| {
        let all: serde_json::Value = serde_json::from_str(include_str!("known.json")).unwrap();
        let text = |v: &serde_json::Value| v.as_str().unwrap().to_string();
        let one = |(fault, v): (&String, &serde_json::Value)| {
            let is = v["is"].as_object().unwrap().iter();
            let is = is.map(|(c, v)| (c.clone(), text(v))).collect();
            let why = text(&v["why"]);
            (fault.clone(), Known { why, is })
        };
        all.as_object().unwrap().iter().map(one).collect()
    })
}

/// The names in the list, to see that each has its test.
pub fn listed() -> impl Iterator<Item = String> {
    let cases = |(fault, k): (&'static String, &'static Known)| {
        k.is.keys().map(move |c| format!("{fault}/{c}"))
    };
    known().iter().flat_map(cases)
}

/// The seed of the picture of a case: 1, but for those whose answer would hang on a hair (`steady` in main.rs finds them).
pub fn seed(fault: Fault, c: char) -> u64 {
    let other = OTHER_SEED.iter().find(|o| o.0 == fault && o.1 == c);
    other.map_or(1, |o| o.2)
}

const OTHER_SEED: &[(Fault, char, u64)] = &[
    (Fault::Joined, '2', 2),
    (Fault::Joined, '8', 2),
    (Fault::Crossed, '1', 2),
    (Fault::Crossed, '5', 2),
    (Fault::Crossed, '8', 2),
    (Fault::Line, '0', 3),
    (Fault::Line, 'R', 2),
    (Fault::Small, 'Ø', 2),
    (Fault::OldType, '1', 2),
    (Fault::OldType, '2', 2),
];

pub fn name(fault: Fault, c: char) -> String {
    format!("{fault:?}/{c}")
}

/// One case against the list. A sentence when they do not agree.
pub fn against(fault: Fault, c: char) -> Result<(), String> {
    let name = name(fault, c);
    let now = answer(&drawn(fault, c, seed(fault, c)), c);
    let list = "reader/tests/hard_characters/known.json";
    let of_fault = known().get(&format!("{fault:?}"));
    let listed = of_fault.and_then(|k| Some((k.is.get(&c.to_string())?, &k.why)));
    match listed {
        None if now <= RightDoubt => Ok(()),
        None => Err(format!(
            "{name}: the reader says \"{now}\", and it was right before"
        )),
        Some(_) if now <= RightDoubt => Err(format!(
            "{name}: it is {now} now. Take it out of {list}, in this pull request"
        )),
        Some((is, _)) if *is == now.to_string() => Ok(()),
        Some((is, why)) => Err(format!(
            "{name}: \"{now}\" now, and {list} says \"{is}\". {why}"
        )),
    }
}
