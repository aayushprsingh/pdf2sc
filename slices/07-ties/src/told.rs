//! A sheet as plain lines of text, for the command line tool and the tests: what the slices before this one found, one fact
//! in each line. The tool that scores the slice writes the true answers of the labels in this form.
//!
//! ```text
//! view <left> <top> <right> <bottom> <part> [the views in line with it ...]
//! line <x> <y> <x> <y> <thick|thin|dashed|chain>
//! round <x> <y> <radius> <pen> <whole|piece>
//! shape <closed|open> <filled|stroked> <x> <y> <x> <y> ...
//! said <points of the page for one unit>
//! number <left> <top> <right> <bottom> <turn> <sort> <value or -> <count> <the words>
//! ```
//! Provenance: original code. A broken line ends with a sentence that names it.

use crate::doubt::Doubt;
use crate::drawn::{Line, Number, Pen, Refusal, Round, Shape, Sheet};
use pdf2sc_sheet::{Area, Claim, Holds, Reading, Sort, View, Views};

/// No file of a sheet has more lines.
const MOST_ROWS: usize = 400_000;

fn pen(word: &str) -> Option<Pen> {
    Some(match word {
        "thick" => Pen::Thick,
        "thin" => Pen::Thin,
        "dashed" => Pen::Dashed,
        "chain" => Pen::Chain,
        _ => return None,
    })
}

fn sort(word: &str) -> Option<Sort> {
    Some(match word {
        "length" => Sort::Length,
        "diameter" => Sort::Diameter,
        "radius" => Sort::Radius,
        "angle" => Sort::Angle,
        "thread" => Sort::Thread,
        "depth" => Sort::Depth,
        "chamfer" => Sort::Chamfer,
        "other" => Sort::Other,
        _ => return None,
    })
}

fn numbers(words: &[&str]) -> Option<Vec<f64>> {
    words
        .iter()
        .map(|w| w.parse::<f64>().ok().filter(|n| n.is_finite()))
        .collect()
}

/// One line of the text into the sheet. None: it is broken.
fn row(sheet: &mut Sheet<Doubt>, line: &str) -> Option<()> {
    let words: Vec<&str> = line.split_whitespace().collect();
    let (what, rest) = words.split_first()?;
    match *what {
        "view" => {
            let n = numbers(rest.get(..4)?)?;
            let part = rest.get(4)?.parse().ok()?;
            let in_line = rest[5..]
                .iter()
                .map(|w| w.parse().ok())
                .collect::<Option<Vec<usize>>>()?;
            sheet.views.views.push(Claim::only(View {
                area: Area::of([n[0], n[1], n[2], n[3]]),
                part,
                in_line,
            }));
        }
        "line" => {
            let n = numbers(rest.get(..4)?)?;
            sheet.drawn.lines.push(Line {
                from: [n[0], n[1]],
                to: [n[2], n[3]],
                pen: pen(rest.get(4)?)?,
            });
        }
        "round" => {
            let n = numbers(rest.get(..3)?)?;
            sheet.drawn.rounds.push(Round {
                middle: [n[0], n[1]],
                radius: n[2],
                pen: pen(rest.get(3)?)?,
                whole: *rest.get(4)? == "whole",
            });
        }
        "shape" => {
            let n = numbers(rest.get(2..)?)?;
            if n.len() % 2 != 0 || n.is_empty() {
                return None;
            }
            sheet.drawn.shapes.push(Shape {
                points: n.chunks(2).map(|p| [p[0], p[1]]).collect(),
                closed: rest[0] == "closed",
                filled: rest[1] == "filled",
            });
        }
        "said" => sheet.said.push(numbers(rest.get(..1)?)?[0]),
        "number" => {
            let n = numbers(rest.get(..5)?)?;
            let value = match *rest.get(6)? {
                "-" => None,
                word => Some(numbers(&[word])?[0]),
            };
            let reading = Reading {
                run: sheet.numbers.len(),
                sort: sort(rest.get(5)?)?,
                text: rest.get(8..)?.join(" "),
                value,
                limits: None,
                count: rest.get(7)?.parse().ok()?,
                counted: false,
                reference: false,
                unit: None,
                holds: Holds::Here,
            };
            sheet.numbers.push(Claim::only(Number {
                reading,
                area: Area::of([n[0], n[1], n[2], n[3]]),
                turn: n[4],
            }));
        }
        _ => return None,
    }
    Some(())
}

/// Reads a sheet from its text. A line that is empty or begins with `#` says nothing.
pub fn sheet(text: &str) -> Result<Sheet<Doubt>, Refusal> {
    let mut out = Sheet {
        drawn: Default::default(),
        numbers: Vec::new(),
        views: Views {
            views: Vec::new(),
            fit: Vec::new(),
        },
        said: Vec::new(),
    };
    for (i, line) in text.lines().enumerate() {
        if i >= MOST_ROWS {
            return Err(Refusal(
                "The file has more lines than this program takes. It was not read.".into(),
            ));
        }
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if row(&mut out, line).is_none() {
            let shown: String = line.chars().take(60).collect();
            return Err(Refusal(format!(
                "Line {} of the file is broken: \"{shown}\". It was not read.",
                i + 1
            )));
        }
    }
    Ok(out)
}
