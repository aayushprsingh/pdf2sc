//! Signs that a sheet shows several parts, put together or beside each other: numbers in circles with a line to the views, a list
//! that names more than one part, AS LISTED for a value, a title such as PUMP ASSEMBLY, and names of parts below the views (#293).
//! The lines of such a sheet can close to one solid, so only these signs say that it is none.
//! Decision: docs/decisions/293-several-parts.md. Provenance: original code.

use super::areas::{Sheet, Why};
use super::balloons::{circle_of, is_number, next_leg};
use super::geometry::{around, to_segment};
use super::ground::{Ground, Round};
use super::letters::tidy;
use super::own::is_listed;
use super::pairs::Pair;
use super::pattern::patterns;
use super::run::{Run, over};
use crate::shapes::{Point, distance};
use std::collections::BTreeSet;
use std::fmt;

patterns! {
    /// The head of the column with the number of each part.
    ITEM = any_case(r"^(?:ITEM|POS|FIND|PC|DET(?:AIL)?|TEIL)\.?(?:[ -]?(?:NO|NR|NUMBER|NUMMER|#)\.?)?$");
    COUNT = any_case(r"^(?:QTY|QUANTITY|QUAN|REQ'?D|REQUIRED|MENGE|STÜCK(?:ZAHL)?|ANZAHL)\b");
    NAME = any_case(r"^(?:DESCRIPTION|(?:PART )?NAME|PART(?:[ -]?(?:NO|NUMBER)\.?)?|P/N|MATERIAL|MAT'?L|BENENNUNG|BEZEICHNUNG|WERKSTOFF)$");
    /// A table of holes, of sizes to inspect or of revisions has such a head, and no part in its rows.
    OTHER = any_case(r"^(?:HOLES?|SYM(?:BOL)?|TAG|LTR|REV(?:ISION)?|ZONE|DATE|DIM(?:ENSION)?S?|ACTUAL|MEASURED|NOMINAL|TOL(?:ERANCE)?S?|TOOL|[XYZ])\b");
    /// All heads in one text.
    HEADS = any_case(r"^(?:ITEM|POS)\b.* (?:QTY|QUANTITY|REQ'?D|MENGE|DESCRIPTION|NAME|BENENNUNG)\b");
    FIRST = new(r"^(\d{{1,3}})\.?(?= |$)");
    LISTED = any_case(r"^(?:(?:MATERIAL|MAT'?L|WERKSTOFF)[ .:]*)?(?:AS LISTED|(?:AS )?(?:SEE|PER|REFER TO|SIEHE|LAUT) (?:THE )?(?:(?:PARTS?|MATERIALS?) )?(?:LIST|BOM|B/M|BILL OF MATERIALS?|STÜCKLISTE))\.?$");
    ASSEMBLY = any_case(r"^(?:\p{{L}}.* )?(?:SUB-?)?(?:ASSEMBLY|ASSY\.?|ZUSAMMENBAU|BAUGRUPPE)(?: (?:DRAWING|DWG\.?))?$");
    /// Where the part goes, not what the sheet shows. A word alone is the label of a cell.
    GOES_INTO = any_case(r"\b(?:NEXT|FINAL|USED|FOR|HIGHER|UPPER|MAIN|WHERE|REF)\b|^(?:ASSEMBLY|ASSY\.?)$");
    EXPLODED = any_case(r"^EXPLODED(?: VIEW)?$|^EXPLOSIONS(?:DARSTELLUNG|ZEICHNUNG)$");
    /// ITEM 1, PART 2 - 4 REQD, POS. 3 QTY 2. Not PART 1 OF 2, and not DETAIL 1 alone, which is a view.
    NAMED = any_case(r"^(ITEM|PART|PC|POS|DETAIL|TEIL)[ .:#-]*(?:NO\.? ?)?(\d{{1,3}}|[A-H])(?:[ ,:(-]+((?:\d{{1,3}} ?(?:X|OFF|PCS?|REQ'?D|REQUIRED|STÜCK|STK)|(?:QTY|MAKE)[ .:]*\d{{1,3}})\.?\)?))?$");
}

/// No page takes long because of them.
const MOST: usize = 400;
/// Heights of the letters between two rows of a list.
const APART: f64 = 5.0;
/// Points: so near to a dimension line, its end is on it.
const AT_LINE: f64 = 2.0;

/// One thing on the sheet that says that it shows several parts.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Sign {
    /// These numbers stand in circles, each with a line to something that is no size.
    Circles(Vec<u32>),
    /// A list has so many parts with a number each.
    List(usize),
    /// AS LISTED, SEE PARTS LIST.
    Listed(String),
    /// PUMP ASSEMBLY, EXPLODED VIEW.
    Title(String),
    /// Names of parts that stand alone, as below their views. `counted`: with how often each is needed.
    Named { names: Vec<String>, counted: bool },
}

impl fmt::Display for Sign {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Circles(all) => {
                let all: Vec<String> = all.iter().take(6).map(u32::to_string).collect();
                write!(f, "numbers in circles point into it: {}", all.join(", "))
            }
            Self::List(n) => write!(f, "a list on it names {n} parts"),
            Self::Listed(text) | Self::Title(text) => write!(f, "it says \"{text}\""),
            Self::Named { names, .. } => {
                let all: Vec<String> = names.iter().take(3).map(|n| format!("\"{n}\"")).collect();
                write!(f, "it names {}", all.join(" and "))
            }
        }
    }
}

/// Do these signs say it for sure? Two of them do, and so do two parts by name with how many of each. One can mean something else:
/// an inspection plan has numbers in circles too.
pub fn are_several(signs: &[Sign]) -> bool {
    signs.len() > 1 || matches!(signs, [Sign::Named { counted: true, .. }])
}

/// Does a line end at an edge, an arrow or a dot? A short line into an empty place is a part of a symbol. `own`: the line itself.
fn is_at(ground: &Ground, own: [usize; 2], p: Point) -> bool {
    let near = around(p, AT_LINE);
    let on_line =
        |(i, [a, b]): &(usize, [Point; 2])| !own.contains(i) && to_segment(p, *a, *b) < AT_LINE;
    let on_arc = |(_, a): &(usize, &Round)| (distance(p, a.centre) - a.radius).abs() < AT_LINE;
    !ground.shapes.within(near).is_empty()
        || ground.lines_in(near).iter().any(on_line)
        || ground.arcs_in(near).iter().any(on_arc)
}

/// Where the line from a circle ends, over one bend, when something is there.
fn ends_of(ground: &Ground, c: Point, r: f64) -> Vec<Point> {
    let is_on = |p: Point| (distance(p, c) - r).abs() <= 0.25 * r + 0.8;
    let mut out = Vec::new();
    for (i, [a, b]) in ground.lines_in(around(c, r + 1.5)) {
        for (p, q) in [(a, b), (b, a)] {
            if !is_on(p) || distance(q, c) < 1.5 * r {
                continue;
            }
            let next = next_leg(ground, i, q);
            let last = next.unwrap_or(i);
            let bent = next.map(|l| ground.lines[l].ends);
            let far = bent.map(|[u, v]| {
                if distance(u, q) > distance(v, q) {
                    u
                } else {
                    v
                }
            });
            let (leg, end) = far.map_or((i, q), |f| (last, f));
            if is_at(ground, [i, leg], end) {
                out.push(end);
            }
        }
    }
    out
}

/// The numbers in circles that point at something, when most of those on the sheet do. One that stands at a size, or whose line
/// ends there, belongs to an inspection plan.
fn circles(runs: &[Run], sheet: &Sheet, ground: &Ground, pairs: &[Pair]) -> Option<BTreeSet<u32>> {
    let is_alone = |i: &usize| {
        (sheet.others[*i] == Some(Why::Letter) || sheet.balloons.contains(i))
            && runs[*i].frame.is_none()
            && is_number(&runs[*i].text)
    };
    let all: Vec<usize> = (0..runs.len()).filter(is_alone).take(MOST).collect();
    let is_size = |p: Point| {
        pairs.iter().any(|d| to_segment(p, d.p, d.q) < AT_LINE)
            || runs.iter().enumerate().any(|(i, r)| {
                let near = distance(r.middle(), p) < 0.5 * (r.x1 - r.x0) + r.size;
                near && r.has_digit() && !all.contains(&i)
            })
    };
    let points = |i: &&usize| {
        let circle = circle_of(ground, &runs[**i]);
        circle.is_some_and(|(c, r, _)| ends_of(ground, c, r).into_iter().any(|p| !is_size(p)))
    };
    let there: Vec<&usize> = all.iter().filter(points).collect();
    let numbers = there.iter().filter_map(|i| runs[**i].text.parse().ok());
    let numbers: BTreeSet<u32> = numbers.collect();
    (numbers.len() > 1 && 2 * there.len() > all.len()).then_some(numbers)
}

/// How many parts a list names: under or above the head of its numbers, with another head beside it that only such a list has.
fn listed(runs: &[Run]) -> usize {
    let texts: Vec<String> = runs.iter().map(|r| tidy(&r.text)).collect();
    let level = |a: &Run, b: &Run| a.same_way(b) && (a.y - b.y).abs() < 0.5 * b.size;
    let row_of = |i: usize| (0..runs.len()).filter(move |k| *k != i && level(&runs[*k], &runs[i]));
    let is_head = |i: &usize| {
        if HEADS.is(&texts[*i]) {
            return true;
        }
        if !ITEM.is(&texts[*i]) {
            return false;
        }
        let heads: Vec<usize> = row_of(*i).collect();
        let has = |p: &dyn Fn(&str) -> bool| heads.iter().any(|k| p(&texts[*k]));
        has(&|t| COUNT.is(t)) || (has(&|t| NAME.is(t)) && !has(&|t| OTHER.is(t)))
    };
    let heads = (0..runs.len()).filter(is_head).take(MOST / 20);
    let rows = heads.map(|h| {
        let head = &runs[h];
        let whole = HEADS.is(&texts[h]);
        // Each number of the column, with how far it is from the head: a row has a word beside it, or in the same text.
        let under = |i: &usize| {
            let r = &runs[*i];
            let is_under = if whole {
                (r.x0 - head.x0).abs() < 2.0 * head.size
            } else {
                over(r, head) > 0.0
            };
            *i != h && r.same_way(head) && is_under
        };
        let cells = (0..runs.len()).filter(under).filter_map(|i| {
            let m = FIRST.find(&texts[i])?;
            Some((i, m.group(1)?.parse().ok()?, !m.after().trim().is_empty()))
        });
        let is_word = |i: usize| texts[i].contains(char::is_alphabetic);
        let is_row = |c: &(usize, u32, bool)| (whole && c.2) || row_of(c.0).any(is_word);
        let cells = cells.take(MOST).filter(is_row);
        let cells: Vec<(f64, u32)> = cells.map(|c| (runs[c.0].y - head.y, c.1)).collect();
        let one_way = |way: f64| {
            let mut own: Vec<(f64, u32)> = cells.iter().map(|c| (way * c.0, c.1)).collect();
            own.retain(|c| c.0 > 0.0);
            own.sort_by(|a, b| a.0.total_cmp(&b.0));
            let (mut last, mut numbers) = (0.0, BTreeSet::new());
            for (away, number) in own {
                if away - last > APART * head.size {
                    break;
                }
                last = away;
                numbers.insert(number);
            }
            numbers.len()
        };
        one_way(-1.0).max(one_way(1.0))
    });
    rows.max().unwrap_or(0)
}

/// Parts that are called by name, each with another number.
fn named(runs: &[Run], sheet: &Sheet) -> Option<Sign> {
    let (mut numbers, mut names, mut counted) = (BTreeSet::new(), Vec::new(), true);
    let free = |i: &usize| !matches!(sheet.others[*i], Some(Why::Title | Why::Table | Why::Zone));
    for i in (0..runs.len()).filter(free) {
        let text = tidy(&runs[i].text);
        let Some(m) = NAMED.find(&text) else { continue };
        let has_count = m.group(3).is_some();
        let is_view = m.group(1).is_some_and(|w| w.eq_ignore_ascii_case("DETAIL"));
        if (has_count || !is_view) && numbers.insert(m.group(2)) {
            names.push(text);
            counted &= has_count;
        }
    }
    (names.len() > 1).then_some(Sign::Named { names, counted })
}

/// Each kind of sign once.
pub fn signs_of(runs: &[Run], sheet: &Sheet, ground: &Ground, pairs: &[Pair]) -> Vec<Sign> {
    let mut out = Vec::new();
    let parts = listed(runs);
    if let Some(all) = circles(runs, sheet, ground, pairs) {
        let most = all.last().copied().unwrap_or(0) as usize;
        let ids: Vec<usize> = (0..runs.len())
            .filter(|i| sheet.others[*i] == Some(Why::Letter))
            .collect();
        // The numbers of notes stand in circles too: 1. HARDEN HERE. In a list of parts such a number is that of a part.
        if parts > 1 || !is_listed(runs, &sheet.others, &ids, most) {
            out.push(Sign::Circles(all.into_iter().collect()));
        }
    }
    if parts > 1 {
        out.push(Sign::List(parts));
    }
    let text = |is: &dyn Fn(usize, &str) -> bool| {
        let all = runs.iter().enumerate().map(|(i, r)| (i, tidy(&r.text)));
        all.into_iter().find(|(i, t)| is(*i, t)).map(|t| t.1)
    };
    out.extend(text(&|_, t| LISTED.is(t)).map(Sign::Listed));
    let title = text(&|i, t| {
        let in_title = sheet.others[i] == Some(Why::Title);
        EXPLODED.is(t) || in_title && ASSEMBLY.is(t) && !GOES_INTO.is(t)
    });
    out.extend(title.map(Sign::Title));
    out.extend(named(runs, sheet));
    out
}
