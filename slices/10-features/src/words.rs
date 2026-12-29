//! What the note at a hole says beyond its one value: THRU, a depth, a counterbore, a countersink, a spotface, a thread with its
//! pitch, its depth and its drill, the far side, left-hand, a bolt circle. `sheet::Reading` has one value and no place for these,
//! so they are read from its text here; they belong to slice 4 when the seam has fields for them. A word that is not known
//! is said, never passed over: the feature gets a doubt.
//! Provenance: original code. The forms of the notes are those of docs/standards/RULES.md (branch issue-301-rules): rules 62,
//! 72, 73, 79, 171, 174 and 183, and HARM.md 8, 10, 12 and 13.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mouth {
    Counterbore,
    Countersink,
    Spotface,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Thread {
    /// As it is written: `M8`, `.190-32 UNF`.
    pub name: String,
    /// In the unit in which it is written.
    pub nominal: Option<f64>,
    pub pitch: Option<f64>,
    /// How deep the full thread goes.
    pub deep: Option<f64>,
    pub left_hand: bool,
}

/// One row of a note: the hole, or one of its mouths. All numbers are as they are written, in the unit of the note.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Row {
    pub mouth: Option<Mouth>,
    pub diameter: Option<f64>,
    pub deep: Option<f64>,
    pub through: bool,
    /// DO NOT BREAK THRU, NOT THRU, BLIND: it ends in the part, whatever else the row says.
    pub blind: bool,
    /// The whole angle of a countersink, in degrees.
    pub angle: Option<f64>,
    pub thread: Option<Thread>,
    pub far_side: bool,
    /// The round is a circle on which holes stand, and no hole.
    pub circle: bool,
    /// A word of it is not known.
    pub unknown: bool,
}

#[derive(Clone, Debug, PartialEq)]
enum Token {
    Number(f64),
    Word(String),
    Sign(char),
}

fn tokens(text: &str) -> Vec<Token> {
    let letters: Vec<char> = text.to_uppercase().chars().collect();
    let (mut out, mut i) = (Vec::new(), 0);
    while i < letters.len() {
        let c = letters[i];
        let digit_next = letters.get(i + 1).is_some_and(char::is_ascii_digit);
        if c.is_ascii_digit() || (matches!(c, '.' | ',') && digit_next) {
            let from = i;
            while i < letters.len()
                && (letters[i].is_ascii_digit() || matches!(letters[i], '.' | ','))
            {
                i += 1;
            }
            let said: String = letters[from..i]
                .iter()
                .map(|c| if *c == ',' { '.' } else { *c })
                .collect();
            match said.trim_end_matches('.').parse() {
                Ok(n) => out.push(Token::Number(n)),
                Err(_) => out.push(Token::Word(said)),
            }
        } else if matches!(c, 'Ø' | '⌀') {
            // The sign of a diameter is a letter of some alphabets, and a sign here.
            out.push(Token::Sign('Ø'));
            i += 1;
        } else if c.is_alphabetic() {
            let from = i;
            while i < letters.len()
                && (letters[i].is_alphabetic() && letters[i] != 'Ø'
                    || matches!(letters[i], '\'' | '.'))
            {
                i += 1;
            }
            let word: String = letters[from..i]
                .iter()
                .filter(|c| c.is_alphabetic())
                .collect();
            out.push(Token::Word(word));
        } else {
            if !c.is_whitespace() {
                out.push(Token::Sign(c));
            }
            i += 1;
        }
    }
    out
}

/// Words that count, place or limit, and say nothing about the shape of the hole.
const QUIET: [&str; 22] = [
    "X", "PLCS", "PLACES", "PL", "PLC", "HOLES", "HOLE", "TYP", "EQ", "SP", "EQUALLY", "SPACED",
    "ON", "ALL", "REF", "NEAR", "RH", "DIA", "R", "MM", "IN", "INCH",
];
const SERIES: [&str; 6] = ["UNC", "UNF", "UNEF", "UNS", "UN", "NPT"];

fn number(all: &[Token], i: usize) -> Option<f64> {
    match all.get(i) {
        Some(Token::Number(n)) => Some(*n),
        _ => None,
    }
}

fn word(all: &[Token], i: usize) -> Option<&str> {
    match all.get(i) {
        Some(Token::Word(w)) => Some(w),
        _ => None,
    }
}

/// `M8`, `M10X1.5`: the letter M with its number, and what stands behind its cross.
fn metric(all: &[Token], i: usize, row: &mut Row) -> Option<usize> {
    if word(all, i) != Some("M") {
        return None;
    }
    let nominal = number(all, i + 1)?;
    let mut thread = Thread {
        name: format!("M{nominal}"),
        nominal: Some(nominal),
        ..Thread::default()
    };
    let mut at = i + 2;
    let cross =
        |at: usize| matches!(all.get(at), Some(Token::Sign('×'))) || word(all, at) == Some("X");
    if cross(at)
        && let Some(behind) = number(all, at + 1)
    {
        at += 2;
        let stroke = matches!(all.get(at), Some(Token::Sign('/')));
        // Rule 72: small is the pitch. Rule 73: before a stroke it is the depth of the thread, and behind it the drill.
        if stroke {
            thread.deep = Some(behind);
            at += 1;
            if matches!(all.get(at), Some(Token::Sign('Ø'))) {
                row.diameter = number(all, at + 1);
                at += 2;
                if cross(at) {
                    row.deep = number(all, at + 1);
                    at += 2;
                }
            } else {
                row.deep = number(all, at);
                at += 1;
            }
        } else if behind < nominal / 4.0 {
            thread.pitch = Some(behind);
        } else if behind >= nominal {
            thread.deep = Some(behind);
        } else {
            row.unknown = true;
        }
    }
    row.thread = Some(thread);
    Some(at)
}

/// What a note says, row by row: the hole first, then each mouth. A text without a mouth is one row.
pub fn rows(text: &str) -> Vec<Row> {
    let all = tokens(text);
    let (mut out, mut row, mut i) = (Vec::new(), Row::default(), 0);
    let mouth = |out: &mut Vec<Row>, row: &mut Row, kind: Mouth| {
        if *row != Row::default() {
            out.push(std::mem::take(row));
        }
        row.mouth = Some(kind);
    };
    while i < all.len() {
        if let Some(next) = metric(&all, i, &mut row) {
            i = next;
            continue;
        }
        match &all[i] {
            Token::Sign('Ø') => {
                row.diameter = number(&all, i + 1).or(row.diameter);
                i += 1;
            }
            Token::Sign('↧') => {
                row.deep = number(&all, i + 1).or(row.deep);
                i += 1;
            }
            Token::Sign('⌴') => mouth(&mut out, &mut row, Mouth::Counterbore),
            Token::Sign('⌵') => mouth(&mut out, &mut row, Mouth::Countersink),
            Token::Number(n) => match (all.get(i + 1), word(&all, i + 1), word(&all, i + 3)) {
                (Some(Token::Sign('°')), _, _) => row.angle = Some(*n),
                (_, Some("DEEP" | "DP" | "DEPTH"), _) => row.deep = Some(*n),
                (Some(Token::Sign('-')), _, Some(series)) if SERIES.contains(&series) => {
                    let name = format!("{n}-{} {series}", number(&all, i + 2).unwrap_or(0.0));
                    row.thread = Some(Thread {
                        name,
                        nominal: Some(*n),
                        ..Thread::default()
                    });
                    i += 3;
                }
                _ => {}
            },
            Token::Word(w) => match (w.as_str(), word(&all, i + 1)) {
                ("CBORE" | "COUNTERBORE", _) => mouth(&mut out, &mut row, Mouth::Counterbore),
                ("CSK" | "CSINK" | "COUNTERSINK" | "CSKO", _) => {
                    mouth(&mut out, &mut row, Mouth::Countersink);
                    row.far_side |= w == "CSKO";
                }
                ("SF" | "SFACE" | "SPOTFACE", _) => {
                    // `⌴ SF` is one mouth, not two.
                    if row.mouth != Some(Mouth::Counterbore) || row.diameter.is_some() {
                        mouth(&mut out, &mut row, Mouth::Spotface);
                    }
                    row.mouth = Some(Mouth::Spotface);
                }
                ("DO", Some("NOT")) => {
                    row.blind = true;
                    while i < all.len() && !matches!(word(&all, i), Some("THRU" | "THROUGH")) {
                        i += 1;
                    }
                }
                ("NOT", Some("THRU" | "THROUGH")) => {
                    row.blind = true;
                    i += 1;
                }
                ("BLIND", _) => row.blind = true,
                ("THRU" | "THROUGH", _) => row.through = true,
                ("FAR", Some("SIDE")) | ("FARSIDE", _) => {
                    row.far_side = true;
                    i += usize::from(w == "FAR");
                }
                ("NEAR", Some("SIDE")) => i += 1,
                ("LH", _) | ("LEFT", Some("HAND")) => {
                    match &mut row.thread {
                        Some(thread) => thread.left_hand = true,
                        None => row.unknown = true,
                    }
                    i += usize::from(w == "LEFT");
                }
                ("BC" | "PCD", _) | ("BOLT", Some("CIRCLE")) => {
                    row.circle = true;
                    i += usize::from(w == "BOLT");
                }
                ("DEEP" | "DP" | "DEPTH", _) => row.deep = number(&all, i + 1).or(row.deep),
                (w, _) if QUIET.contains(&w) || SERIES.contains(&w) => {}
                // A class of fit or of a thread: a letter or two with a digit, as H7 or 6H; the digit is a number of its own.
                (w, _)
                    if w.len() <= 2
                        && (number(&all, i + 1).is_some()
                            || i > 0 && number(&all, i - 1).is_some()) => {}
                _ => row.unknown = true,
            },
            _ => {}
        }
        i += 1;
    }
    out.push(row);
    out
}
