//! Texts that belong to the sheet and say nothing about the size beside them, each shown by the sheet itself: the letter of a view or
//! a cut that a title names, with that title, the numbers of an inspection plan, and the letters and numbers of the zones.
//! Provenance: port of `web/page/read-own.js`, of this repository. What the sheet does not show stays a question.

use super::areas::Why;
use super::geometry::around;
use super::ground::Ground;
use super::letters::upper;
use super::pattern::patterns;
use super::run::Run;
use crate::shapes::{Point, distance};
use std::collections::HashSet;

/// Points, between two circles or two sizes of letters.
const LIKE: f64 = 0.3;
/// More single letters at the edge are no zones.
const MOST_ZONES: usize = 400;

patterns! {
    TITLE = new(r"^(SECTION|VIEW|DETAIL) ([A-Z])(?: ?- ?([A-Z]))?$");
    /// A number in a circle can also point to a note of this number: "1. DEBURR", "#1 GROUND", "ITEM 1", "SEE NOTE 1".
    NOTES = any_case(r"\b(?:NOTES?|REMARKS?|LEGENDE?|ANMERKUNG(?:EN)?|BEMERKUNG(?:EN)?|HINWEISE?)(?!\p{{L}})");
    NAMED = any_case(r"\b(?:ITEMS?|POS|POSITION|BALLOON|FLAG|CALLOUT)(?!\p{{L}})[ .:#(]*(\d+)(?![\d/]|[.,]\d)");
    /// Also "HARDEN AT 1", "SURFACE 2" and "KEY 1", but not AT 2 PLACES, ON 3 SIDES or AT 1 1/4 PCD.
    PLACED = any_case(r#"\b(?:KEY|AT|SEE|PER|ON|SURFACES?|FACES?|EDGES?|HOLES?|POINTS?|SIEHE|BEI|FLÄCHEN?|KANTEN?)(?!\p{{L}})[ .:#(]*(\d+)(?![\d/]|[.,]\d| \d+/\d| ?(?:[X×°"']|MM|CM|IN|INCH|INCHES|DEG|OF|PL|PLCS?|PLACES?|SIDES?|ENDS?|HOLES?|EDGES?|CORNERS?|FACES?)(?!\p{{L}}))"#);
    /// A letter that is no part of a word or a number.
    LONE = new(r"(?<![\p{{L}}\d])([A-Z])(?![\p{{L}}\d]|[-.]?\d| \d)");
    /// Behind these words a letter names the view or the cut itself: SEE VIEW C, SECTION A-A.
    OF_VIEW = any_case(r#"\b(?:SECTIONS?|VIEWS?|DETAILS?|CUTS?)[ .:#"(]*(?:[A-Z] ?(?:-|,|&|AND) ?)*$"#);
    OF_THING = any_case(r#"\b(?:SURFACES?|FACES?|EDGES?|HOLES?|SIDES?|POINTS?|ENDS?|DATUMS?|FEATURES?|AREAS?|REV|REVISION|AT|FLÄCHEN?|KANTEN?)[ .:#"(]*$"#);
    WORD_BEHIND = new(r"^ \p{{L}}");
    SIGNED = new(r"^(?:\p{{L}}+[ .]*)?[#(\[]*(\d+) ?[.):\]=]+ +\S");
    /// 1/4-20 UNC, 1 OF 2 and 2 HOLES are none.
    NUMBERED = any_case(r"^([#(\[]*)(\d+)(?![\d/]|[.,]\d)([^\p{{L}}\d]*)(?!OF\b|(?:MM|CM|IN|INCH|INCHES|DIA|THRU|REF|TYP|MAX|MIN)\.?$)\p{{L}}{{2}}");
    /// With a number or a short sign before its words, "1 M6 TAP", but not 1 1/2 DRILL or 1 X 45° CHAMFER.
    SHORT = any_case(r"^1 (?!\d+/\d|X\b|OF\b)[^ ]*[\d%][^ ]* .*\p{{L}}{{2}}");
    LABEL = new(r"^([#(\[]*)(\d+)([.):\]=-]*)$");
    WORDS = new(r"^\P{{L}}*\p{{L}}{{2}}");
    LETTER = new(r"^[A-Z]$");
    DIGITS = new(r"^\d+$");
    ZONE = new(r"^(?:[A-Z]|[1-9]\d?)$");
}

fn number(s: &str) -> usize {
    s.parse().unwrap_or(usize::MAX)
}

/// Does a text of the same letters stand in the same row right beside this one? Then it can be a part of that one.
fn in_row(i: usize, runs: &[Run]) -> bool {
    let r = &runs[i];
    runs.iter().enumerate().any(|(k, o)| {
        k != i
            && (o.y - r.y).abs() < 0.3 * r.size
            && (o.size - r.size).abs() < 0.2 * r.size
            && (o.x0 - r.x1).max(r.x0 - o.x1) < 3.0 * r.size
            && o.same_way(r)
    })
}

/// Does another text name this letter, as C = GROUND or SURFACE C do? An A before a word is no name, but SURFACE A TO BE GROUND is one.
fn is_named(letter: &str, runs: &[Run]) -> bool {
    runs.iter()
        .filter(|r| r.text != letter && r.frame.is_none())
        .any(|r| {
            LONE.all(&r.text).into_iter().any(|m| {
                let before = m.before();
                m.all() == letter
                    && !OF_VIEW.is(&before)
                    && (letter != "A" || OF_THING.is(&before) || !WORD_BEHIND.is(&m.after()))
            })
        })
}

/// Does a text begin with one of the numbers 1 to `most`, as a note does, or stand such a number alone before words in its row?
/// `circled`: the numbers in circles. In the title block a bare number can be that of the sheet: there a 2 has to stand below it.
pub fn is_listed(runs: &[Run], others: &[Option<Why>], circled: &[usize], most: usize) -> bool {
    let plain: Vec<usize> = (0..runs.len()).filter(|i| !circled.contains(i)).collect();
    let some = |n: usize| n >= 1 && n <= most;
    let known = |n: usize, signs: &str| some(n) && (n == 1 || !signs.trim().is_empty());
    let next = |i: usize| {
        let r = &runs[i];
        let row = plain.iter().filter(|k| {
            let o = &runs[**k];
            **k != i
                && (o.y - r.y).abs() < 0.3 * r.size
                && o.x0 > r.x1 - 0.3 * r.size
                && o.same_way(r)
        });
        row.min_by(|a, b| runs[**a].x0.total_cmp(&runs[**b].x0))
            .map_or(String::new(), |k| runs[*k].text.clone())
    };
    let below = |i: usize| {
        let r = &runs[i];
        plain.iter().map(|k| &runs[*k]).any(|o| {
            o.text == "2" && o.same_way(r) && o.y < r.y && (o.x0 - r.x0).abs() < 0.3 * r.size
        })
    };
    plain.iter().any(|i| {
        let text = &runs[*i].text;
        let signed = SIGNED.find(text).and_then(|m| m.group(1));
        let named = NAMED.all(text).into_iter().chain(PLACED.all(text));
        let named = named.filter_map(|m| m.group(1));
        if NOTES.is(text)
            || SHORT.is(text)
            || signed.into_iter().chain(named).any(|n| some(number(&n)))
        {
            return true;
        }
        let part = |m: &super::pattern::Found, k: usize| m.group(k).unwrap_or_default();
        if let Some(m) = NUMBERED.find(text) {
            return known(number(&part(&m, 2)), &(part(&m, 1) + &part(&m, 3)));
        }
        let Some(m) = LABEL.find(text) else {
            return false;
        };
        let signs = part(&m, 1) + &part(&m, 3);
        if !known(number(&part(&m, 2)), &signs) {
            return false;
        }
        let words = next(*i);
        if !signs.is_empty() {
            return !words.trim().is_empty();
        }
        WORDS.is(&words) && (others[*i] != Some(Why::Title) || below(*i))
    })
}

/// Do these two letters stand at the two ends of one straight line, drawn whole or only at its ends, as those of a cut do?
fn at_cut(ground: &Ground, a: &Run, b: &Run) -> bool {
    let (p, q) = (a.middle(), b.middle());
    let away = 3.0 * a.size;
    let lines_at = |p: Point, i: usize| -> Vec<f64> {
        let all = ground.lines_in(around(p, away)).into_iter();
        all.map(|(_, l)| l)
            .filter(|l| (l[0][i] - l[1][i]).abs() < 0.3 && (l[0][i] - p[i]).abs() < away)
            .map(|l| l[0][i])
            .collect()
    };
    // i: 0 for a cut that runs upright, 1 for a level one.
    [0, 1].into_iter().any(|i| {
        if (p[i] - q[i]).abs() > a.size || (p[1 - i] - q[1 - i]).abs() < away {
            return false;
        }
        let other = lines_at(q, i);
        let mut own = lines_at(p, i).into_iter();
        own.any(|v| other.iter().any(|w| (v - w).abs() < LIKE))
    })
}

/// The radius of the circle that is drawn around a text.
fn circle_of(ground: &Ground, r: &Run) -> Option<f64> {
    let at = r.middle();
    let all = ground.arcs_in(around(at, 1.0)).into_iter();
    all.map(|(_, a)| a)
        .filter(|a| {
            a.sweep > 6.0 && a.radius < 2.0 * r.size && distance(a.centre, at) < 0.4 * r.size
        })
        .map(|a| a.radius)
        .min_by(f64::total_cmp)
}

/// A, B, C ... or 1, 2, 3 ... at one edge of the sheet, and the same row at the edge across from it. All of the row has to be
/// there, each at both edges, in letters of one size: a single letter near the edge can be anything.
fn zones(runs: &[Run], others: &[Option<Why>]) -> Vec<usize> {
    let all: Vec<(usize, Point, usize)> = (0..runs.len())
        .filter(|i| {
            let r = &runs[*i];
            others[*i] == Some(Why::Zone) && r.frame.is_none() && !r.odd && ZONE.is(&r.text)
        })
        .map(|i| {
            let text = &runs[i].text;
            let letter = text.bytes().next().map_or(0, |c| usize::from(c) % 64);
            (i, runs[i].middle(), text.parse().unwrap_or(letter))
        })
        .collect();
    if all.len() > MOST_ZONES {
        return Vec::new();
    }
    let mut out = Vec::new();
    // i: 0 for rows of letters that stand below each other at the left and the right edge, 1 for the upper and the lower one.
    for i in [0, 1] {
        for digits in [false, true] {
            let mut own = all.clone();
            own.retain(|o| runs[o.0].has_digit() == digits);
            let mut pairs = Vec::new();
            for a in &own {
                let is_across = |b: &&(usize, Point, usize)| {
                    b.2 == a.2
                        && b.1[i] - a.1[i] > 10.0 * runs[a.0].size
                        && (b.1[1 - i] - a.1[1 - i]).abs() < 1.0
                };
                pairs.extend(own.iter().filter(is_across).map(|b| [*a, *b]));
            }
            pairs.sort_by_key(|p| p[0].2);
            let Some(first) = pairs.first().filter(|_| pairs.len() >= 2).copied() else {
                continue;
            };
            let is_whole = pairs.iter().enumerate().all(|(k, pair)| {
                pair[0].2 == k + 1
                    && [0, 1].into_iter().all(|side| {
                        (pair[side].1[i] - first[side].1[i]).abs() < 1.0
                            && (runs[pair[side].0].size - runs[first[0].0].size).abs() < LIKE
                    })
            });
            let place = |p: &[(usize, Point, usize); 2]| p[0].1[1 - i];
            let up = pairs.windows(2).all(|w| place(&w[1]) > place(&w[0]));
            let down = pairs.windows(2).all(|w| place(&w[1]) < place(&w[0]));
            if is_whole && (up || down) {
                out.extend(pairs.iter().flatten().map(|o| o.0));
            }
        }
    }
    out
}

/// The texts of the sheet, and how many numbers of an inspection plan are among them.
pub fn of_sheet(
    runs: &[Run],
    others: &[Option<Why>],
    ground: &Ground,
) -> (HashSet<usize>, Option<usize>) {
    let mut own: HashSet<usize> = zones(runs, others).into_iter().collect();
    let alone = |i: &usize| others[*i] == Some(Why::Letter);
    let letters: Vec<usize> = (0..runs.len())
        .filter(|i| alone(i) && LETTER.is(&runs[*i].text))
        .collect();
    let title = |i: usize| {
        let m = TITLE.find(&upper(&runs[i].text))?;
        Some((i, m.group(1)?, m.group(2)?, m.group(3)))
    };
    let titles: Vec<_> = (0..runs.len())
        .filter(|i| others[*i].is_some())
        .filter_map(title)
        .collect();
    for (i, what, a, b) in &titles {
        // A cut has its letter at both ends of its line, a view or a detail once. Another letter of the same name can be that of
        // a surface or of a revision: then nobody knows which is which. The line of a cut shows that its letters are its own.
        let is_cut = what == "SECTION";
        if is_cut && b.as_ref() != Some(a) || !is_cut && b.is_some() {
            continue;
        }
        let named = letters.iter().copied().filter(|l| runs[*l].text == *a);
        let named: Vec<usize> = named.collect();
        if named.len() != if is_cut { 2 } else { 1 }
            || titles.iter().any(|t| t.0 != *i && t.2 == *a)
            || (is_cut && !at_cut(ground, &runs[named[0]], &runs[named[1]]))
            || (!is_cut && is_named(a, runs))
        {
            continue;
        }
        let all: Vec<usize> = named.into_iter().chain([*i]).collect();
        let is_other = |l: &usize| {
            let r = &runs[*l];
            r.frame.is_some() || r.odd || circle_of(ground, r).is_some() || in_row(*l, runs)
        };
        if !all.iter().any(is_other) {
            own.extend(all);
        }
    }
    let numbers: Vec<usize> = (0..runs.len())
        .filter(|i| alone(i) && DIGITS.is(&runs[*i].text))
        .collect();
    let mut row: Vec<usize> = numbers.iter().map(|i| number(&runs[*i].text)).collect();
    row.sort_unstable();
    let circles: Option<Vec<f64>> = numbers
        .iter()
        .map(|i| circle_of(ground, &runs[*i]))
        .collect();
    let is_plan = row.len() >= 3
        && row.iter().enumerate().all(|(i, n)| *n == i + 1)
        && circles.is_some_and(|all| all.iter().all(|r| (r - all[0]).abs() < LIKE))
        && !is_listed(runs, others, &numbers, row.len());
    if !is_plan {
        return (own, None);
    }
    own.extend(numbers);
    (own, Some(row.len()))
}
