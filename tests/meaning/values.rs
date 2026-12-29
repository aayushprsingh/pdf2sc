//! The values that the maker puts into the forms: as they are written, and their number. Only usual ones, and none that a person
//! would have to ask about: a whole number in brackets can be a count, so the sizes in mm are large or have a point.
//! Provenance: original code. Threads: en.wikipedia.org/wiki/Unified_Thread_Standard and /ISO_metric_screw_thread; drills:
//! en.wikipedia.org/wiki/Drill_bit_sizes; hardness and roughness stand in the forms.

use crate::table::{Sheet, number};

/// A value as it is written, and what stands for it in "means".
#[derive(Clone)]
pub struct Value {
    pub text: String,
    pub means: String,
}

const DRILLS: &[(&str, &str)] = &[
    ("7", ".201"),
    ("3", ".213"),
    ("21", ".159"),
    ("25", ".1495"),
    ("29", ".136"),
    ("30", ".1285"),
    ("36", ".1065"),
    ("43", ".089"),
    ("50", ".070"),
];
const LETTERS: &[(&str, &str)] = &[
    ("F", ".257"),
    ("I", ".272"),
    ("Q", ".332"),
    ("U", ".368"),
    ("H", ".266"),
    ("X", ".397"),
];
/// The same size in inches and in mm.
const TWICE: &[(&str, &str)] = &[
    ("1.000", "25.40"),
    (".500", "12.70"),
    (".250", "6.35"),
    ("2.000", "50.80"),
    ("1.250", "31.75"),
    ("4.000", "101.60"),
    (".125", "3.175"),
    ("3.500", "88.90"),
];
const WORDS: &[(&str, &str)] = &[
    ("TWO", "2"),
    ("THREE", "3"),
    ("FOUR", "4"),
    ("SIX", "6"),
    ("EIGHT", "8"),
];

fn list(letter: char, sheet: Sheet) -> &'static [&'static str] {
    let mm = sheet == Sheet::Mm;
    match letter {
        // The size, smaller holes, larger ones, depths, chamfers.
        'd' if mm => &[
            "12.5", "0.8", "20", "40", "100", "12,5", "3.2", "63.5", "8.5", "25", "150", "0,5",
            "31.75", "20.0",
        ],
        'd' => &[
            ".250", ".375", ".500", "0.750", "1.000", "1.250", "2.1875", ".0625", "3.500", "1/4",
            "5/16", "1/2", "1 1/2", "2-3/8", "3/4", "13/64", ".5",
        ],
        'h' if mm => &["6.6", "4.5", "5.5", "3.3", "8.4", "6.0", "4,2"],
        'h' => &[
            ".266", ".201", ".406", ".250", "13/64", "1/4", "0.332", "9/32",
        ],
        'b' if mm => &["11", "15", "18.0", "20", "9.5", "14,5"],
        'b' => &[".438", ".500", "0.750", "1.125", "5/8", "7/16"],
        'p' if mm => &["6", "12", "15", "4.5", "10", "6,5"],
        'p' => &[".25", ".50", ".750", "1.00", "1/2", "3/8", "0.375"],
        'c' if mm => &["0.5", "1.5", "0.8", "2.5", "0,5"],
        'c' => &[".03", ".06", "1/16", ".125", "0.015", "1/32"],
        'n' => &["2", "3", "4", "6", "8", "10", "12"],
        'a' => &["30", "45", "60", "7.5", "15", "90", "120", "22.5"],
        'A' => &["1", "0.5", "2", "0.25"],
        'q' => &["82", "90", "100", "120"],
        't' if mm => &["0.1", "0.05", "0.2", "0,1", "0.02"],
        't' => &[".005", ".002", ".010", ".001", "0.005"],
        'u' if mm => &["0.3", "0.15", "0.08", "0,3"],
        'u' => &[".003", ".004", ".015", "0.003"],
        'i' => &[
            "1/4-20", "5/16-18", "3/8-16", "1/2-13", "5/8-11", "3/4-10", "7/16-14", "#10-24",
            "#8-32", "#6-32", "#4-40",
        ],
        'j' => &["1/4-28", "3/8-24", "1/2-20", "5/16-24", "#10-32"],
        'm' => &["M3", "M4", "M5", "M6", "M8", "M10", "M12", "M16"],
        'k' => &[
            "M6X1",
            "M8X1.25",
            "M10x1.5",
            "M12 X 1.75",
            "M5X0.8",
            "M8×1.25",
            "M16x2",
            "M10X1,5",
        ],
        'f' => &["H7", "H8", "h6", "g6", "JS7", "F7", "K6", "P7"],
        'B' => &["6", "8", "10", "12", "16", "20", "25"],
        'e' => &["1:2", "2:1", "1:5", "1:10", "5:1", "1:1"],
        's' => &[
            "4.250", "1042", "12-345", "100-250", "3/8-16", "2.500", "A-1042", "45.120", "7",
        ],
        'W' => &["2.5", ".75", "12", "0.4", "3.0", "18"],
        'y' => &[
            "12/29/26",
            "3/8/26",
            "12-29-2026",
            "2026-12-29",
            "29.12.2026",
            "3-14-42",
            "29 DEC 2026",
            "1/2/2026",
            "12.29.26",
            "DEC 29, 2026",
        ],
        _ => &[],
    }
}

/// One digit as a letter that a scan takes it for. `turn`: which of the digits that have such a letter.
fn slip(text: &str, turn: usize) -> String {
    let like = |c: char| match c {
        '0' => Some('O'),
        '1' if turn.is_multiple_of(2) => Some('l'),
        '1' => Some('I'),
        '5' => Some('S'),
        '8' => Some('B'),
        _ => None,
    };
    let mut out: Vec<char> = text.chars().collect();
    let at: Vec<usize> = (0..out.len()).filter(|i| like(out[*i]).is_some()).collect();
    if let Some(i) = at.get(turn % at.len().max(1)) {
        out[*i] = like(out[*i]).unwrap_or(out[*i]);
    }
    out.into_iter().collect()
}

fn pairs(all: &[(&str, &str)], turn: usize) -> Value {
    let (text, means) = all[turn % all.len()];
    let means = number(means).map_or(means.to_string(), |n| n.to_string());
    Value {
        text: text.into(),
        means,
    }
}

/// The value of a letter for this turn. The letters that belong together get the same turn: a drill and its diameter, a size in
/// two units, a word and its number.
pub fn value(letter: char, sheet: Sheet, turn: usize) -> Option<Value> {
    let other = |all: &[(&str, &str)]| {
        let text = all[turn % all.len()].1.to_string();
        let means = number(&text).unwrap_or(0.0).to_string();
        Value { text, means }
    };
    let (small, slipped) = match letter {
        'o' => ('d', true),
        'T' => ('t', true),
        'P' => ('p', true),
        'I' => ('i', true),
        _ => (letter, false),
    };
    Some(match letter {
        'g' => pairs(DRILLS, turn),
        'G' => other(DRILLS),
        'l' => pairs(LETTERS, turn),
        'L' => other(LETTERS),
        'w' => pairs(WORDS, turn),
        'v' | 'V' => {
            let (inch, mm) = TWICE[turn % TWICE.len()];
            let text = if (sheet == Sheet::Mm) == (letter == 'v') {
                mm
            } else {
                inch
            };
            let means = number(text)?.to_string();
            Value {
                text: text.into(),
                means,
            }
        }
        _ => {
            let all = list(small, sheet);
            // A digit has to be there that looks like a letter.
            let fair = |t: &&&str| !slipped || slip(t, turn) != **t;
            let all: Vec<&&str> = all.iter().filter(fair).collect();
            let own = all.get(turn % all.len().max(1))?;
            Value {
                text: if slipped {
                    slip(own, turn / all.len())
                } else {
                    own.to_string()
                },
                means: match small {
                    'i' | 'j' | 'k' | 'm' | 'e' | 'f' | 's' | 'y' => own.to_string(),
                    _ => number(own)?.to_string(),
                },
            }
        }
    })
}
