//! What a text on a drawing means, without a drawing (#301): each row of the table is given to the reader, and what fails has to
//! stand in the list of known faults. README.md says how a person adds a row.
//! Provenance: original code.

mod judge;
mod known;
mod made;
mod seen;
mod table;
mod values;

use judge::{Outcome, judge};
use known::{Known, NEXT};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use table::{Answer, Row, lines, row};

/// So many texts of one fault stand in one line of the list, and so many faults are printed.
const IN_LINE: usize = 6;

fn folder() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../tests/meaning")
}

/// The text files of a folder, by their names.
fn files(folder: &Path) -> Vec<(String, String)> {
    let all = std::fs::read_dir(folder).unwrap();
    let mut all: Vec<PathBuf> = all.map(|f| f.unwrap().path()).collect();
    all.retain(|p| p.extension().is_some_and(|e| e == "txt"));
    all.sort();
    let name = |p: &PathBuf| p.file_name().unwrap().to_string_lossy().into_owned();
    let read = |p: &PathBuf| std::fs::read_to_string(p).unwrap();
    all.iter().map(|p| (name(p), read(p))).collect()
}

fn by_hand() -> Vec<Row> {
    let mut out = Vec::new();
    for (name, file) in files(&folder().join("rows")) {
        for (line, text) in lines(&file) {
            let from = format!("rows/{name}:{line}");
            out.push(row(text, &from).unwrap_or_else(|e| panic!("{from}: {e}")));
        }
    }
    out
}

fn by_rule() -> Vec<Row> {
    let all = files(&folder()).into_iter();
    all.flat_map(|(name, file)| made::made(&file, &name).unwrap())
        .collect()
}

/// The rows, each text once for each unit. A row by hand comes before a made one.
fn rows() -> (Vec<Row>, usize) {
    let mut there = BTreeSet::new();
    let mut out = by_hand();
    for r in &out {
        let is_new = there.insert((r.sheet, r.text()));
        assert!(is_new, "{}: {} stands there twice", r.from, r.text());
    }
    let hand = out.len();
    let made = by_rule().into_iter();
    out.extend(made.filter(|r| there.insert((r.sheet, r.text()))));
    (out, hand)
}

/// Each row judged, on all cores of the computer up to four. Behind it: is it no size, and would its number become one, with a
/// mark, when a line of the drawing carries it?
fn judged(rows: &[Row]) -> Vec<(Outcome, bool)> {
    let has_value = |t: &seen::Thing| t.level != seen::Level::Asked;
    let one = |r: &Row| match seen::seen(r) {
        Ok(seen) => {
            let at_line = r.answer == Answer::Ignored && seen.loose.iter().any(has_value);
            (judge(r, &seen), at_line)
        }
        Err(why) => panic!("{}: {}: {why}", r.from, r.text()),
    };
    let part = rows.len().div_ceil(4).max(1);
    std::thread::scope(|scope| {
        let parts = rows.chunks(part);
        let all: Vec<_> = parts
            .map(|p| scope.spawn(move || p.iter().map(one).collect::<Vec<_>>()))
            .collect();
        all.into_iter().flat_map(|p| p.join().unwrap()).collect()
    })
}

fn table_of(rows: &[Row], outcomes: &[Outcome]) -> String {
    let mut by: BTreeMap<&str, [usize; 5]> = BTreeMap::new();
    for (r, o) in rows.iter().zip(outcomes) {
        for key in [r.what.as_str(), "~ all"] {
            by.entry(key).or_default()[*o as usize] += 1;
        }
    }
    let mut out = String::from("| kind | rows | right | marked | asked | lost | unmarked |\n");
    out += "|---|---|---|---|---|---|---|\n";
    for (kind, [unmarked, marked, asked, lost, right]) in by {
        let all = unmarked + marked + asked + lost + right;
        let share = 100.0 * right as f64 / all as f64;
        let kind = kind.trim_start_matches("~ ");
        out += &format!(
            "| {kind} | {all} | {right} ({share:.0} %) | {marked} | {asked} | {lost} | {unmarked} |\n"
        );
    }
    out
}

/// How many texts that are no size would become one at a line, for each kind. It is no fault here: whether a line carries them is
/// not known without a drawing.
fn at_lines(rows: &[Row], at_line: &[bool]) -> String {
    let mut by: BTreeMap<&str, [usize; 2]> = BTreeMap::new();
    for (r, at) in rows.iter().zip(at_line) {
        if r.answer == Answer::Ignored {
            let n = by.entry(&r.what).or_default();
            *n = [n[0] + usize::from(*at), n[1] + 1];
        }
    }
    let each = by.iter().filter(|(_, n)| n[0] > 0);
    let each: Vec<String> = each
        .map(|(k, [n, of])| format!("{k} {n} of {of}"))
        .collect();
    each.join(", ")
}

/// For a person who looks why a row fails.
fn what_is_seen(r: &Row) -> String {
    let Ok(seen) = seen::seen(r) else {
        return String::new();
    };
    let sizes = &seen.all.sizes;
    let general = (&sizes.general.rules, &sizes.general.standard);
    let scale = &sizes.scale.said;
    let marks = sizes.sizes.iter().chain(&seen.all.loose);
    let marks = marks.flat_map(|s| &s.doubts);
    let marks = marks.chain(sizes.notes.iter().flat_map(|n| &n.doubts));
    let marks: Vec<String> = marks.map(|d| format!("{d:?}")).collect();
    let things = seen.things.iter().chain(&seen.loose);
    let things: Vec<_> = things.collect();
    let whole = judge::is_whole(r, &seen);
    let left = &seen.left;
    let ask = &sizes.general.questions;
    format!(
        "wanted {:?} ({}), whole {whole}, seen {things:?}, marks {marks:?}, left {left:?}, {general:?} {ask:?} {scale:?}",
        r.means, r.why
    )
}

/// Faults that stand in no group, as lines for the list.
fn as_known(new: &[(&Row, Outcome)]) -> String {
    let mut by: BTreeMap<(Outcome, &str, table::Sheet), Vec<String>> = BTreeMap::new();
    for (r, o) in new {
        by.entry((*o, &r.from, r.sheet)).or_default().push(r.text());
    }
    let mut out = String::new();
    for ((outcome, from, sheet), texts) in by {
        out += &format!("# {from}\n");
        for (r, _) in new
            .iter()
            .filter(|(r, o)| (*o, r.from.as_str(), r.sheet) == (outcome, from, sheet))
        {
            out += &format!("#   {}: {}\n", r.text(), what_is_seen(r));
        }
        for some in texts.chunks(IN_LINE) {
            out += &format!("{} | {sheet} | {}\n", outcome.name(), some.join(NEXT));
        }
    }
    out
}

#[test]
fn each_text_means_what_the_table_says() {
    let (rows, hand) = rows();
    let (outcomes, at_line): (Vec<_>, Vec<_>) = judged(&rows).into_iter().unzip();
    println!("{hand} rows by hand, {} by rule", rows.len() - hand);
    println!("{}", table_of(&rows, &outcomes));
    let at_line = at_lines(&rows, &at_line);
    println!("No size, but used as one, with a mark, when a line carries it: {at_line}");
    let mut known = Known::default();
    for (name, file) in files(&folder().join("known")) {
        known.add(&file, &name).unwrap();
    }
    let (mut new, mut changed) = (Vec::new(), Vec::new());
    for (r, now) in rows.iter().zip(&outcomes) {
        let before = known.rows.remove(&(r.sheet, r.text()));
        match before {
            None if *now != Outcome::Right => new.push((r, *now)),
            Some((old, group)) if old != *now => changed.push(format!(
                "{} | {}: was {}, is {} now: {}",
                r.sheet,
                r.text(),
                old.name(),
                now.name(),
                known.groups[group]
            )),
            _ => {}
        }
    }
    let gone = known.rows.iter().map(|((sheet, text), (_, group))| {
        format!("{sheet} | {text}: no such row: {}", known.groups[*group])
    });
    changed.extend(gone);
    let red = !new.is_empty() || !changed.is_empty();
    assert!(
        !red,
        "\n{} new faults. Repair them, or put them into a group of tests/meaning/known:\n{}\n\
         {} rows fail in another way than the list says, or are right now. Change the list:\n{}\n",
        new.len(),
        as_known(&new),
        changed.len(),
        changed.join("\n")
    );
}

/// The numbers of the texts are chosen by a seed: the list of known faults needs the same ones each time.
#[test]
fn the_maker_gives_the_same_rows_each_time() {
    let texts = |all: Vec<Row>| -> Vec<String> { all.iter().map(Row::text).collect() };
    let all = texts(by_rule());
    assert!(all.len() > 3000, "{}", all.len());
    assert_eq!(all, texts(by_rule()));
}
