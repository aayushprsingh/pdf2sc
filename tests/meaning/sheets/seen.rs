//! The door to the reader: the texts of a row are put on an empty sheet, and for each fact of the row the reader's answer is
//! brought into one plain form. Where the reader has no function for a question, the smallest one that there is is asked;
//! docs/sheet-facts.md lists these.
//! Provenance: original code.

use crate::row::{Fact, Place, Row, Unit, number};
use pdf2sc_reader::sizes::{self, Doubt, For, Meaning, Says, Size, Why, are_several, meaning};
use pdf2sc_reader::{Page, Refusal, Text};

/// The sheet, the height of the letters, the width of one, and the way from one row to the next, in points.
const SHEET: [f64; 2] = [1200.0, 900.0];
const HIGH: f64 = 10.0;
const WIDE: f64 = 6.0;
const ROW: f64 = 14.0;

pub struct Read {
    pub meaning: Meaning,
    says: Says,
    projection: Option<&'static str>,
}

/// What the reader says to one fact.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Got {
    /// What the row says. `true`: without a mark.
    Same(bool),
    /// Something else.
    Other(bool),
    /// A question, and no value.
    Asked,
    /// It says nothing about it.
    Nothing,
}

pub struct Answer {
    pub got: Got,
    /// In words, for the person who looks why a row is red.
    pub read: String,
}

fn answer(got: Got, read: impl Into<String>) -> Answer {
    Answer {
        got,
        read: read.into(),
    }
}

/// Each group at a place of its own, far from the others and not in a row or a column with them.
fn placed(row: &Row) -> Vec<Text> {
    let mut out = Vec::new();
    for (i, group) in row.texts.iter().enumerate() {
        let (column, line) = ((i % 3) as f64, (i / 3) as f64);
        let (x, y) = (
            120.0 + 340.0 * column + 23.0 * line,
            140.0 + 190.0 * line + 47.0 * column,
        );
        let (mut top, mut low, mut end) = (y, y, x);
        for (place, text) in group {
            let width = WIDE * text.chars().count() as f64;
            let at = match place {
                Place::First => [x, y],
                Place::Below => [x, low + ROW],
                Place::Above => [x, top - ROW],
                Place::Behind => [end + 1.2 * HIGH, y],
            };
            match place {
                Place::First | Place::Behind => end = at[0] + width,
                Place::Below => low = at[1],
                Place::Above => top = at[1],
            }
            out.push(Text {
                text: text.clone(),
                at,
                along: [1.0, 0.0],
                width,
                height: HIGH,
                unsure: false,
                parts: Vec::new(),
                by_shape: Vec::new(),
            });
        }
    }
    out
}

pub fn read(row: &Row) -> Result<Read, Refusal> {
    let texts = placed(row);
    let mut page = Page::default();
    (page.width, page.height) = (SHEET[0], SHEET[1]);
    page.texts = texts.clone();
    // No unit is given: the sheet has to say it.
    let meaning = meaning(texts, None)?;
    Ok(Read {
        says: page.unit_signs(&meaning.sizes).says(),
        projection: page.projection(),
        meaning,
    })
}

fn same(a: f64, b: f64) -> bool {
    (a - b).abs() <= 1e-6 * a.abs().max(1.0)
}

/// Without a drawing no size stands at a line: this doubt is none of the text.
fn is_plain(s: &Size) -> bool {
    s.doubts.iter().all(|d| *d == Doubt::NotJoined)
}

fn taken(read: &Read) -> Vec<(&Size, bool)> {
    let all = read.meaning.sizes.sizes.iter();
    all.map(|s| (s, is_plain(s))).collect()
}

/// The sizes, each with whether it has no mark. A number among other words is a size only at a line, and then with a mark.
fn all_sizes(read: &Read) -> Vec<(&Size, bool)> {
    let loose = read.meaning.loose.iter().map(|s| (s, false));
    taken(read).into_iter().chain(loose).collect()
}

fn shown(sizes: &[(&Size, bool)]) -> String {
    let one = |(s, plain): &(&Size, bool)| {
        let value = s.value.map_or("no value".into(), |v| v.to_string());
        let doubts: Vec<_> = s
            .doubts
            .iter()
            .filter(|d| **d != Doubt::NotJoined)
            .collect();
        let mark = match (*plain, doubts.is_empty()) {
            (true, _) => String::new(),
            (false, true) => {
                ", a number among words: a size only at a line, and then marked".into()
            }
            (false, false) => format!(", marked {doubts:?}"),
        };
        format!("{:?} \"{}\" = {value} x{}{mark}", s.kind, s.text, s.count)
    };
    match sizes.is_empty() {
        true => "no size".into(),
        false => sizes.iter().map(one).collect::<Vec<_>>().join("; "),
    }
}

fn unit(read: &Read, want: Option<Unit>) -> Answer {
    let s = &read.meaning.sizes;
    let ours = |u: sizes::Unit| match u {
        sizes::Unit::Mm => Unit::Mm,
        sizes::Unit::Inch => Unit::Inch,
    };
    let (seen, sure, said) = match (s.foreign, s.unit, read.says) {
        (Some(foreign), ..) => {
            return answer(Got::Asked, format!("a unit that is not read: {foreign}"));
        }
        // Sizes in both units, and no word for one of them: the reader hands on that it chose. That is its mark.
        (None, Some(u), _) if s.both.is_some() => (
            u,
            false,
            format!("{u}, chosen of two units at each size, and handed on as a choice"),
        ),
        (None, Some(u), _) => (u, true, format!("{u}, named by the sheet ({:?})", s.by)),
        (None, None, _) if s.units.len() > 1 => {
            return answer(Got::Asked, "it names more than one unit");
        }
        (None, None, Says::Likely(u)) => (u, false, format!("{u}, likely by its signs, to check")),
        (None, None, Says::Written(u)) => (
            u,
            false,
            format!("{u}, a guess by how the numbers are written"),
        ),
        (None, None, Says::Differ) => {
            return answer(Got::Asked, "its signs for mm and inches do not agree");
        }
        (None, None, Says::TooFew) => return answer(Got::Asked, "too few signs for a unit"),
    };
    match want == Some(ours(seen)) {
        true => answer(Got::Same(sure), said),
        false => answer(Got::Other(sure), said),
    }
}

fn scale(read: &Read, want: &Fact) -> Answer {
    let s = &read.meaning.sizes;
    let sc = &s.scale;
    let is_named = s.left.iter().any(|l| l.why == Why::Scale);
    let sure = sc.unsure.is_empty();
    let open = sc.said.is_some() || !sure;
    match (sc.ratio, want) {
        (Some([paper, part]), _) => {
            let said = format!("{paper}:{part}{}", if sure { "" } else { ", not sure" });
            let is_same = matches!(want, Fact::Scale(Some([a, b])) if same(paper * b, part * a));
            answer(
                if is_same {
                    Got::Same(sure)
                } else {
                    Got::Other(sure)
                },
                said,
            )
        }
        (None, Fact::NoScale) if is_named && !open => answer(
            Got::Same(true),
            "no scale is taken, and a text is known to speak of the scale",
        ),
        (None, _) if open => answer(
            Got::Asked,
            format!(
                "no scale is taken: said {:?}, not sure {:?}",
                sc.said, sc.unsure
            ),
        ),
        (None, _) => answer(Got::Nothing, "nothing about a scale"),
    }
}

fn projection(read: &Read, want: Option<&str>) -> Answer {
    match read.projection {
        Some(way) if want == Some(way) => answer(Got::Same(true), way),
        Some(way) => answer(Got::Other(true), way),
        None => answer(Got::Asked, "no projection is named, or both"),
    }
}

/// The reader has no word for a thickness. It can only hand on a length; one length alone needs no choice, more than one do.
fn thick(read: &Read, want: &Fact) -> Answer {
    // What is not the thickness does harm only as a size that is taken, as in the table of single texts.
    let all = match want {
        Fact::NoThick => taken(read),
        _ => all_sizes(read),
    };
    let lengths: Vec<_> = all
        .iter()
        .filter(|(s, _)| s.kind == sizes::Kind::Length)
        .copied()
        .collect();
    let said = shown(&lengths);
    let valued: Vec<_> = lengths.iter().filter(|(s, _)| s.value.is_some()).collect();
    let got = match (want, &valued[..]) {
        (_, []) if !lengths.is_empty() => Got::Asked,
        (Fact::NoThick, []) => Got::Same(true),
        (_, []) => Got::Nothing,
        (Fact::Thick(Some(v)), [(s, plain)]) if s.value.is_some_and(|is| same(is, *v)) => {
            Got::Same(*plain)
        }
        (Fact::NoThick | Fact::Thick(_), [(_, plain)]) => Got::Other(*plain),
        (Fact::NoThick, more) => Got::Other(more.iter().any(|(_, plain)| *plain)),
        _ => {
            return answer(
                Got::Asked,
                format!("{said}: several lengths, and none is named as the thickness"),
            );
        }
    };
    answer(got, said)
}

fn rule_for(name: &str) -> Option<For> {
    Some(match name {
        "all" => For::All,
        "decimals" => For::Decimals(None),
        "fractions" => For::Fractions,
        "angles" => For::Angles,
        places => For::Decimals(Some(places.strip_prefix("places")?.parse().ok()?)),
    })
}

fn tolerance(read: &Read, want: &Fact) -> Answer {
    let g = &read.meaning.sizes.general;
    let sure = g.sure();
    let rules: Vec<String> = g
        .rules
        .iter()
        .map(|r| format!("{:?} +{} {}", r.of, r.tolerance.upper, r.tolerance.lower))
        .collect();
    let asks: Vec<String> = g
        .questions
        .iter()
        .map(|q| format!("\"{}\": {}", q.text, q.why))
        .collect();
    let said = format!(
        "rules [{}], standard {:?}, questions [{}]",
        rules.join("; "),
        g.standard,
        asks.join("; ")
    );
    let close = |name: &str| name.replace([' ', '-'], "").to_uppercase();
    let has_any = !g.rules.is_empty() || g.standard.is_some();
    let found = match want {
        Fact::Tol(name, [upper, lower]) => {
            let of = rule_for(name)
                .unwrap_or_else(|| panic!("\"{name}\" is no kind of general tolerance"));
            let rule = g.rules.iter().find(|r| r.of == of);
            rule.map(|r| same(r.tolerance.upper, *upper) && same(r.tolerance.lower, *lower))
        }
        Fact::Standard(name) => g.standard.as_ref().map(|s| close(s).contains(&close(name))),
        _ => has_any.then_some(false),
    };
    let got = match found {
        Some(true) => Got::Same(sure),
        Some(false) => Got::Other(sure),
        None if !g.questions.is_empty() => Got::Asked,
        None => Got::Nothing,
    };
    answer(got, said)
}

fn count(read: &Read, want: Option<u32>, of: &str) -> Answer {
    let all = all_sizes(read);
    let notes = &read.meaning.sizes.notes;
    let value = number(of);
    let sizes = all
        .iter()
        .filter(|(s, _)| value.is_some_and(|v| s.value.is_some_and(|is| same(is, v))));
    let mut found: Vec<(u32, bool, bool)> = sizes
        .map(|(s, plain)| (s.count, s.counted, *plain))
        .collect();
    if value.is_none() {
        let named = notes
            .iter()
            .filter(|n| n.text.to_uppercase().contains(&of.to_uppercase()));
        found.extend(named.map(|n| (n.count, n.count > 1, n.doubts.is_empty())));
    }
    let note_texts: Vec<String> = notes
        .iter()
        .map(|n| format!("\"{}\" x{}", n.text, n.count))
        .collect();
    let said = format!("{}; notes [{}]", shown(&all), note_texts.join("; "));
    let plain_of = |some: &[&(u32, bool, bool)]| some.iter().any(|f| f.2);
    let right: Vec<_> = found.iter().filter(|f| Some(f.0) == want).collect();
    let got = match want {
        _ if found.is_empty() && all.iter().any(|(s, _)| s.value.is_none()) => Got::Asked,
        _ if found.is_empty() => Got::Nothing,
        Some(_) if !right.is_empty() => Got::Same(plain_of(&right)),
        _ => Got::Other(plain_of(&found.iter().collect::<Vec<_>>())),
    };
    answer(got, said)
}

fn parts(read: &Read, several: bool) -> Answer {
    let signs = &read.meaning.sizes.assembly;
    let said: Vec<String> = signs.iter().map(ToString::to_string).collect();
    let said = match said.is_empty() {
        true => "no sign of several parts".into(),
        false => said.join("; "),
    };
    let got = match (several, are_several(signs), signs.is_empty()) {
        (true, true, _) | (false, false, true) => Got::Same(true),
        (true, false, false) => Got::Same(false),
        (true, false, true) => Got::Nothing,
        (false, true, _) => Got::Other(true),
        (false, false, false) => Got::Other(false),
    };
    answer(got, said)
}

/// These sizes and no others: the worst that is found counts.
fn only(read: &Read, want: &[f64]) -> Answer {
    let all = taken(read);
    let mut open = want.to_vec();
    let (mut silent, mut marked, mut asked) = (false, false, false);
    for (s, plain) in &all {
        let wanted = s.value.and_then(|v| open.iter().position(|w| same(*w, v)));
        match (s.value, wanted) {
            (None, _) => asked = true,
            (Some(_), Some(at)) => {
                open.remove(at);
                marked |= !plain;
            }
            (Some(_), None) if *plain => silent = true,
            (Some(_), None) => marked = true,
        }
    }
    let got = match (silent, marked, asked, open.is_empty()) {
        (true, ..) => Got::Other(true),
        (_, true, ..) => Got::Same(false),
        (_, _, true, _) => Got::Asked,
        (.., false) => Got::Nothing,
        (.., true) => Got::Same(true),
    };
    answer(got, shown(&all))
}

pub fn answer_to(read: &Read, fact: &Fact) -> Answer {
    match fact {
        Fact::Unit(want) => unit(read, *want),
        Fact::Scale(_) | Fact::NoScale => scale(read, fact),
        Fact::Projection(want) => projection(read, want.as_deref()),
        Fact::Thick(_) | Fact::NoThick => thick(read, fact),
        Fact::Tol(..) | Fact::Standard(_) | Fact::NoTol => tolerance(read, fact),
        Fact::Count(want, of) => count(read, *want, of.trim_start_matches(['Ø', 'R'])),
        Fact::Parts(several) => parts(read, *several),
        Fact::Sheets(_) => answer(
            Got::Nothing,
            "the reader has no answer to how many sheets there are",
        ),
        Fact::Sizes(want) => only(read, want),
    }
}
