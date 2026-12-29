//! The maker: it puts values into the forms of forms.txt. What a row must mean comes from the values that it put in, never from the
//! reader. The same seed gives the same rows.
//! Provenance: original code; the numbers that look random: SplitMix64, prng.di.unimi.it/splitmix64.c, in the public domain.

use crate::table::{Row, Sheet, lines, row};
use crate::values::value;
use std::collections::HashMap;

/// Rows of one form on one kind of sheet, at most: new kinds count, not many of one kind.
const MOST: usize = 20;
const SEED: u64 = 301;

struct Random(u64);

impl Random {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    fn below(&mut self, n: usize) -> usize {
        (self.next() % n.max(1) as u64) as usize
    }
}

/// A piece of a form.
enum Piece {
    Text(String),
    Either(Vec<String>),
    Value(char),
}

fn pieces(form: &str) -> Vec<Piece> {
    let mut out = Vec::new();
    let mut rest = form;
    while let Some(at) = rest.find(['{', '_']) {
        out.push(Piece::Text(rest[..at].into()));
        if rest[at..].starts_with('_') {
            out.push(Piece::Either(vec![" ".into(), String::new()]));
            rest = &rest[at + 1..];
            continue;
        }
        let end = rest[at..].find('}').map_or(rest.len(), |n| at + n);
        let inner = &rest[at + 1..end];
        let mut letters = inner.chars();
        out.push(match (letters.next(), letters.next()) {
            (Some(one), None) => Piece::Value(one),
            _ => Piece::Either(inner.split(';').map(String::from).collect()),
        });
        rest = rest.get(end + 1..).unwrap_or_default();
    }
    out.push(Piece::Text(rest.into()));
    out
}

/// The letters whose values belong together get one turn.
fn turn_of(letter: char) -> char {
    match letter {
        'G' => 'g',
        'L' => 'l',
        'V' => 'v',
        _ => letter,
    }
}

struct Form<'a> {
    text: &'a str,
    means: &'a str,
    sheet: Sheet,
}

impl Form<'_> {
    /// The text and its meaning for one choice of words; None when a letter has no value.
    fn filled(
        &self,
        pieces: &[Piece],
        mut code: usize,
        random: &mut Random,
    ) -> Option<[String; 2]> {
        let mut turns: HashMap<char, usize> = HashMap::new();
        let mut means = self.means.to_string();
        let mut text = String::new();
        for piece in pieces {
            match piece {
                Piece::Text(t) => text += t,
                Piece::Either(all) => {
                    text += &all[code % all.len()];
                    code /= all.len();
                }
                Piece::Value(letter) => {
                    let turn = *turns
                        .entry(turn_of(*letter))
                        .or_insert_with(|| random.below(10_000));
                    let v = value(*letter, self.sheet, turn)?;
                    // The number that a word says is the count.
                    let name = if *letter == 'w' { 'n' } else { *letter };
                    means = means.replace(&format!("{{{name}}}"), &v.means);
                    text += &v.text;
                }
            }
        }
        // Sign or word in front of a size of any kind.
        if means.contains("any") {
            // R before a number, or before a letter that stands for a digit; not the one of REF.
            let radius = |t: &str| {
                t.split('R')
                    .skip(1)
                    .any(|t| t.starts_with(|c: char| c.is_ascii_digit() || ".,OlISB".contains(c)))
            };
            let kind = match text.as_str() {
                t if t.contains('Ø') || t.contains("DIA") || t.contains("DRILL") => "dia",
                t if radius(t) => "rad",
                _ => "len",
            };
            means = means.replace("any", kind);
        }
        Some([text, means])
    }
}

/// All rows of one file of forms, or what is wrong with it.
pub fn made(file: &str, name: &str) -> Result<Vec<Row>, String> {
    let mut out = Vec::new();
    for (line, form) in lines(file) {
        let from = format!("{name}:{line}");
        let columns: Vec<&str> = form.split('|').map(str::trim).collect();
        let [text, unit, what, means, answer, why] = columns[..] else {
            return Err(format!(
                "{from}: {} columns, and 6 are needed",
                columns.len()
            ));
        };
        let sheets: &[Sheet] = match unit {
            "both" => &[Sheet::Inch, Sheet::Mm],
            "inch" => &[Sheet::Inch],
            "mm" => &[Sheet::Mm],
            _ => return Err(format!("{from}: no such unit: {unit}")),
        };
        let pieces = pieces(text);
        let ways: usize = pieces
            .iter()
            .map(|p| match p {
                Piece::Either(all) => all.len(),
                _ => 1,
            })
            .product();
        let has_value = pieces.iter().any(|p| matches!(p, Piece::Value(_)));
        for sheet in sheets {
            // Each form has numbers of its own, so that a new one changes no other: they come from its text.
            let own = text
                .bytes()
                .fold(SEED, |n, b| n.wrapping_mul(31).wrapping_add(b.into()));
            let mut random = Random(own ^ *sheet as u64);
            let form = Form {
                text,
                means,
                sheet: *sheet,
            };
            let want = if has_value {
                (3 * ways).clamp(6, MOST)
            } else {
                ways.min(MOST)
            };
            // Every way once before one comes again: a step without a common part with their number.
            let first = random.below(ways);
            let mut step = random.below(ways) | 1;
            while common(step, ways) > 1 {
                step += 2;
            }
            for i in 0..want {
                let code = (first + i * step) % ways;
                let Some([text, means]) = form.filled(&pieces, code, &mut random) else {
                    return Err(format!("{from}: no value for a letter of {}", form.text));
                };
                let line = format!("{text} | {sheet} | {what} | {means} | {answer} | {why}");
                out.push(row(&line, &from).map_err(|e| format!("{from}: {e}: {line}"))?);
            }
        }
    }
    Ok(out)
}

fn common(a: usize, b: usize) -> usize {
    if b == 0 { a } else { common(b, a % b) }
}
