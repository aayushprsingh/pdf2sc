//! What one text says about the tolerances of all sizes. It is taken as a whole or not at all: one word that is not known here, and
//! the drawing asks.
//! Provenance: port of `statement` in `web/page/read-general.js`, of this repository; how such notes are written: the sources in
//! `docs/decisions/56-general-tolerance.md`.

use super::Unit;
use super::letters::tidy;
use super::pattern::{Found, Pattern, patterns};
use super::value::{Tolerance, tolerance};
use std::sync::Arc;

const N: &str = r"(?:(?:\d+ )?\d+ ?/ ?\d+|\d+[.,]\d+|\d+|[.,]\d+)";
const DIN: &str = r"(?:DIN ?)?(?:EN ?)?ISO ?";
const YEAR: &str = r"(?:19|20)\d\d";

/// Letters of a text that are read.
pub const LONG: usize = 500;

patterns! {
    VALUE = any_case(r#"(?<value>± ?{N}|\+ ?{N} ?/? ?- ?{N}|- ?{N} ?/? ?\+ ?{N})(?<unit> ?(?:°|DEG(?:REES?)?\b\.?|MM\b|INCH(?:ES)?\b|IN\b\.?|"|'))?(?: ?(?<minutes>\d{{1,2}}) ?')?"#);
    /// ISO 2768 (machined, sheet metal) and ISO 13920 (welded), with the class behind the name: ISO 2768-mK, ISO 13920-BE.
    STANDARD = any_case(r"{DIN}(2768|13920)(?: ?- ?([12])(?!\d))?(?: ?: ?{YEAR})?(?: ?[- ] ?([A-Z]{{1,2}}))?(?![A-Z\d])");
    MACHINED = any_case(r"^[fmcv][HKL]?$");
    WELDED = any_case(r"^[A-D][E-H]?$");
    /// How a drawing is to be read: no tolerance stands in it.
    RULES = any_case(r"(?:(?:ASME|ANSI) ?Y ?14\.\d+(?: ?M)?(?: ?- ?{YEAR})?|{DIN}(?:8015|1101)(?: ?: ?{YEAR})?)(?![A-Z\d])");
    WORDY = any_case(r"(ONE|TWO|THREE|FOUR|[1-4])[ -]?(?:PLACES?|PLCS?\b\.?|PL\b\.?)(?:[ -]?(?:DECIMALS?|DEC\b\.?))?(?![A-Z])");
    DOTTED = any_case(r"(?:X{{1,3}}|0|#)?[.,](X{{1,5}}|0{{1,5}}|#{{1,5}})(?![\dX#])( ?°)?");
    WHOLE = any_case(r"X[.,]?( ?°)?(?![A-Z\d.,])");
    WORD = any_case(r"[A-ZÄÖÜß]+");
    /// Not the point of .XX.
    SKIP = any_case(r"(?:[\s:;=()/|*&-]|[.,](?![X\d#]))+");
    FRACTIONS = new(r"^FRAC(?:TION(?:S|AL)?|S)?$");
    DECIMALS = new(r"^DEC(?:IMALS?)?$");
    ANGLES = any_case(r"^(?:ANG(?:LES?|ULAR)?|WINKEL(?:MA(?:SS|ß)E)?)$");
    LENGTHS = any_case(r"^(?:LINEAR|LENGTHS?|LÄNGEN(?:MA(?:SS|ß)E)?)$");
    SPEAKS = any_case(r"^(?:TOLERANCES?|TOLS?|(?:ALLGEMEIN|FREIMA(?:SS|ß))?TOLERANZ(?:EN)?)$");
    UNLESS = new(r"^(?:UNLESS|OTHERWISE|IF|WENN|SOFERN|FALLS|OHNE)$");
    TURNED = new(r"°|DEG|'");
    IN_MM = new(r"MM");
    IN_INCH = new(r#"IN|""#);
    WHOLE_DEGREES = new(r"^± ?\d+$");
    NUMBER_OF_NOTE = new(r"^\d{{1,2}}[.)] ");
}

/// Words that say nothing against it.
const FILLER: &str = " SPECIFIED NOTED STATED GIVEN SHOWN INDICATED NOT WHERE ALL GENERAL STANDARD ON FOR OF ARE IS TO BE AS FOLLOWS \
    FOLLOWING THE AND DIMENSIONS DIMENSION DIMS DIM SIZES IN INCHES INCH MM MILLIMETERS MILLIMETRES UNTOLERANCED WITHOUT PER ACC \
    ACCORDING APPLY INTERPRET DIMENSIONING TOLERANCING DRAWING DEGREES NACH FÜR ALLE MASSE NICHT ANDERS ANGEGEBEN \
    TOLERANZANGABE TOLERIERTE TOLERIERUNG ANGABEN IST SIND ";

/// Which sizes a general tolerance is for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum For {
    /// Each length.
    All,
    /// Those with this number of decimals, or with any.
    Decimals(Option<usize>),
    Fractions,
    Angles,
}

/// A general tolerance with the sizes that it is for.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rule {
    pub of: For,
    pub tolerance: Tolerance,
}

#[derive(Clone, Debug, Default)]
pub struct Statement {
    pub rules: Vec<Rule>,
    pub standard: Option<String>,
    /// What it names without a value behind it.
    pub label: Option<For>,
    /// A value that belongs to nothing in this text, and whether it is in degrees.
    pub free: Option<(Tolerance, bool)>,
    pub speaks: bool,
    pub unless: bool,
    /// It says how the drawing is to be read.
    pub reads: bool,
    pub angular: bool,
    /// Of each value whether it is in degrees.
    pub turns: Vec<bool>,
    /// How many parts of it are not known here.
    pub unknown: usize,
    pub units: Vec<Unit>,
    subject: Option<For>,
}

/// The two limits of a value; ±30' and ±0° 30' in degrees.
fn limits(value: &str, unit: &str, minutes: Option<f64>, angle: bool) -> Option<Tolerance> {
    let read = tolerance(value, None)?;
    let each = |f: &dyn Fn(f64) -> f64| Tolerance {
        upper: f(read.upper),
        lower: f(read.lower),
    };
    if unit.contains('\'') {
        return (angle && minutes.is_none()).then(|| each(&|n| n / 60.0));
    }
    let Some(minutes) = minutes else {
        return Some(read);
    };
    let more = minutes / 60.0;
    (angle && WHOLE_DEGREES.is(value) && more < 1.0).then_some(Tolerance {
        upper: read.upper + more,
        lower: read.lower - more,
    })
}

impl Statement {
    fn unit(&mut self, unit: Unit) {
        if !self.units.contains(&unit) {
            self.units.push(unit);
        }
    }

    fn name(&mut self, what: For) {
        // DECIMALS .XX and LINEAR .XX are one name; DECIMALS AND FRACTIONS are two for one value.
        let goes_on = matches!(what, For::Decimals(_))
            && matches!(self.subject, Some(For::Decimals(None) | For::All));
        if self.subject.is_some() && !goes_on {
            self.unknown += 1;
        }
        self.angular |= what == For::Angles;
        self.subject = Some(what);
    }

    fn value(&mut self, m: &Found) {
        let own = m.named("unit").unwrap_or_default().to_uppercase();
        let turned = TURNED.is(&own);
        self.turns.push(turned);
        let what = self.subject.unwrap_or(match turned {
            true => For::Angles,
            false => For::All,
        });
        let angle = what == For::Angles;
        let unit = match () {
            () if IN_MM.is(&own) => Some(Unit::Mm),
            () if IN_INCH.is(&own) => Some(Unit::Inch),
            () => None,
        };
        if let Some(unit) = unit {
            self.unit(unit);
        }
        let minutes = m.named("minutes").and_then(|n| n.parse().ok());
        let value = m.named("value").unwrap_or_default();
        let fair = !(turned && !angle || unit.is_some() && angle);
        match limits(&value, &own, minutes, angle).filter(|_| fair) {
            None => self.unknown += 1,
            Some(tolerance) if self.subject.is_some() || self.speaks || self.unless => {
                self.rules.push(Rule {
                    of: what,
                    tolerance,
                });
            }
            Some(_) if self.free.is_some() => self.unknown += 1,
            Some(tolerance) => self.free = Some((tolerance, turned)),
        }
        self.subject = None;
    }

    fn standard(&mut self, m: &Found) {
        let number = m.group(1).unwrap_or_default();
        let machined = number == "2768";
        let kind = m.group(3);
        let is_known = |k: &String| match machined {
            true => MACHINED.is(k),
            false => WELDED.is(k),
        };
        let second = m.group(2).as_deref() == Some("2");
        if self.standard.is_some() || second || kind.is_none() || !kind.iter().all(is_known) {
            self.unknown += 1;
            return;
        }
        let class = kind.map_or(String::new(), |k| {
            let up = k.to_uppercase();
            let mut letters = up.chars();
            match letters.next().filter(|_| machined) {
                Some(first) => format!("-{}{}", first.to_ascii_lowercase(), letters.as_str()),
                None => format!("-{up}"),
            }
        });
        self.standard = Some(format!("ISO {number}{class}"));
    }

    fn word(&mut self, said: &str) {
        let up = said.to_uppercase();
        let subjects: [(&Pattern, For); 4] = [
            (&FRACTIONS, For::Fractions),
            (&DECIMALS, For::Decimals(None)),
            (&ANGLES, For::Angles),
            (&LENGTHS, For::All),
        ];
        if let Some((_, what)) = subjects.iter().find(|(p, _)| p.is(&up)) {
            self.name(*what);
        } else if SPEAKS.is(&up) {
            self.speaks = true;
        } else if UNLESS.is(&up) {
            self.unless = true;
        } else if !FILLER.contains(&format!(" {up} ")) {
            self.unknown += 1;
        }
        match up.as_str() {
            "MM" | "MILLIMETERS" | "MILLIMETRES" => self.unit(Unit::Mm),
            "INCH" | "INCHES" => self.unit(Unit::Inch),
            _ => {}
        }
    }

    /// What is not a rule yet when the text is at its end.
    fn end(mut self) -> Self {
        // The words can also stand behind the value: ±0.2 IF NOT GIVEN.
        if (self.speaks || self.unless)
            && let Some((tolerance, turned)) = self.free.take()
        {
            let of = if turned { For::Angles } else { For::All };
            self.rules.push(Rule { of, tolerance });
        }
        let says = !self.rules.is_empty() || self.standard.is_some();
        match self.subject {
            Some(_) if says || self.free.is_some() => self.unknown += 1,
            Some(what) => self.label = Some(what),
            None if self.speaks && !says && !self.reads => self.label = Some(For::All),
            None => {}
        }
        self
    }
}

fn places(word: &str) -> usize {
    match word.to_uppercase().as_str() {
        "ONE" => 1,
        "TWO" => 2,
        "THREE" => 3,
        "FOUR" => 4,
        n => n.parse().unwrap_or(0),
    }
}

pub fn statement(given: &str) -> Statement {
    let text: Arc<[char]> = NUMBER_OF_NOTE
        .without(&tidy(given))
        .chars()
        .take(LONG)
        .collect();
    let mut out = Statement::default();
    let mut at = 0;
    while at < text.len() {
        let mut take = |pattern: &Pattern| {
            let found = pattern.at(&text, at).filter(|m| m.end() > at)?;
            at = found.end();
            Some(found)
        };
        if let Some(m) = take(&VALUE) {
            out.value(&m);
        } else if let Some(m) = take(&STANDARD) {
            out.standard(&m);
        } else if take(&RULES).is_some() {
            out.reads = true;
        } else if let Some(m) = take(&WORDY) {
            out.name(For::Decimals(m.group(1).map(|n| places(&n))));
        } else if let Some(m) = take(&DOTTED) {
            let long = m.group(1).map(|x| x.len());
            out.name(match m.group(2) {
                Some(_) => For::Angles,
                None => For::Decimals(long),
            });
        } else if take(&SKIP).is_some() {
            continue;
        } else if let Some(m) = take(&WHOLE) {
            out.name(match m.group(1) {
                Some(_) => For::Angles,
                None => For::Decimals(Some(0)),
            });
        } else if let Some(m) = take(&WORD) {
            out.word(&m.all());
        } else {
            out.unknown += 1;
            let rest = text[at..].iter().position(|c| c.is_whitespace());
            at = rest.map_or(text.len(), |n| at + n.max(1));
        }
    }
    out.end()
}

#[cfg(test)]
mod tests {
    use super::{For, statement};

    fn rules(text: &str) -> Vec<(For, f64, f64)> {
        let s = statement(text);
        assert_eq!(s.unknown, 0, "{text}: {s:?}");
        let one = |r: &super::Rule| (r.of, r.tolerance.upper, r.tolerance.lower);
        s.rules.iter().map(one).collect()
    }

    #[test]
    fn a_note_about_all_sizes_gives_its_values() {
        assert_eq!(
            rules("TOLERANCES: .XX ±.01 .XXX ±.005 ANGLES ±0° 30'"),
            [
                (For::Decimals(Some(2)), 0.01, -0.01),
                (For::Decimals(Some(3)), 0.005, -0.005),
                (For::Angles, 0.5, -0.5)
            ]
        );
        assert_eq!(rules("±0.2 IF NOT GIVEN"), [(For::All, 0.2, -0.2)]);
        assert_eq!(
            rules("UNLESS OTHERWISE SPECIFIED FRACTIONS ±1/64"),
            [(For::Fractions, 1.0 / 64.0, -1.0 / 64.0)]
        );
        let standard = |text: &str| statement(text).standard;
        assert_eq!(standard("DIN ISO 2768-mK").as_deref(), Some("ISO 2768-mK"));
        assert_eq!(standard("ISO 13920-be").as_deref(), Some("ISO 13920-BE"));
    }

    #[test]
    fn a_word_that_is_not_known_is_counted() {
        for text in [
            "HOLE TOLERANCE ±.002",
            "ISO 2768-2-K",
            "ISO 2768",
            "DECIMALS AND FRACTIONS ±.01",
        ] {
            assert!(statement(text).unknown > 0, "{text}");
        }
        assert_eq!(statement(".XX").label, Some(For::Decimals(Some(2))));
    }
}
