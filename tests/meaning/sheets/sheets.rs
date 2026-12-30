//! From the texts of one sheet to what is known about the sheet, without a drawing (#311): its unit, scale, projection, thickness,
//! general tolerance, counts, and whether it is one of several. What fails has to stand in the list of known faults with its cause.
//! ../README.md says how a person adds a row. One row alone: `ROW=unit.txt:12 cargo test -p pdf2sc-reader --test sheets -- --nocapture`.
//! Provenance: original code.

mod judge;
mod known;
mod row;
mod seen;

use judge::{Judged, Outcome, judge};
use known::{Known, WORST};
use row::{Row, lines, row};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

fn folder() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../tests/meaning/sheets")
}

/// The text files of a folder, by their names.
fn files(folder: &Path) -> Vec<(String, String)> {
    let all = std::fs::read_dir(folder).unwrap();
    let mut all: Vec<PathBuf> = all.map(|f| f.unwrap().path()).collect();
    all.retain(|p| p.extension().is_some_and(|e| e == "txt"));
    all.sort();
    let name = |p: &PathBuf| p.file_name().unwrap().to_string_lossy().into_owned();
    all.iter()
        .map(|p| (name(p), std::fs::read_to_string(p).unwrap()))
        .collect()
}

fn rows() -> Vec<Row> {
    let mut out: Vec<Row> = Vec::new();
    for (name, file) in files(&folder().join("rows")) {
        for (line, text) in lines(&file) {
            let new = row(text, &name, line).unwrap_or_else(|e| panic!("rows/{name}:{line}: {e}"));
            let twice = out
                .iter()
                .find(|r| r.file == new.file && r.written == new.written);
            assert!(
                twice.is_none(),
                "rows/{name}:{line}: these texts stand in this file twice"
            );
            out.push(new);
        }
    }
    out
}

fn judged(row: &Row) -> Judged {
    match seen::read(row) {
        Ok(read) => judge(row, &read),
        Err(why) => panic!("{}: {}: {why}", row.name(), row.written),
    }
}

fn command(row: &Row) -> String {
    format!(
        "ROW={} cargo test -p pdf2sc-reader --test sheets -- --nocapture",
        row.name()
    )
}

/// All of one row: its name and texts, each fact with what is right and what was read, and the command for it alone.
fn told(row: &Row, judged: &Judged) -> String {
    let mut out = format!("{}: {}\n", row.name(), row.written);
    for (written, level, answer, outcome) in &judged.facts {
        let level = format!("{level:?}").to_lowercase();
        out += &format!(
            "    right: {written} ({level})\n    read:  {} -> {}\n",
            answer.read,
            outcome.name()
        );
    }
    out + &format!("    why:   {}\n    alone: {}\n", row.why, command(row))
}

fn table_of(all: &[(Row, Judged)]) -> String {
    let mut by: BTreeMap<&str, [usize; 5]> = BTreeMap::new();
    for (r, j) in all {
        for key in [r.kind(), "~ all"] {
            let at = Outcome::ALL.iter().position(|o| *o == j.outcome).unwrap();
            by.entry(key).or_default()[at] += 1;
        }
    }
    let mut out = String::from(
        "| kind | rows | right | marked | asked | lost | unmarked |\n|---|---|---|---|---|---|---|\n",
    );
    for (kind, n) in by {
        let all: usize = n.iter().sum();
        let share = 100.0 * n[0] as f64 / all as f64;
        let kind = kind.trim_start_matches("~ ");
        out += &format!(
            "| {kind} | {all} | {} ({share:.0} %) | {} | {} | {} | {} |\n",
            n[0], n[1], n[2], n[3], n[4]
        );
    }
    out
}

#[test]
fn each_sheet_says_what_the_table_says() {
    let only = std::env::var("ROW").ok();
    let mut all: Vec<Row> = rows();
    if let Some(only) = &only {
        all.retain(|r| r.name() == *only);
        assert!(
            !all.is_empty(),
            "ROW={only}: there is no such row; a name is a file and a line, unit.txt:12"
        );
    }
    let all: Vec<(Row, Judged)> = all
        .into_iter()
        .map(|r| (judged(&r), r))
        .map(|(j, r)| (r, j))
        .collect();
    if only.is_some() {
        all.iter().for_each(|(r, j)| println!("{}", told(r, j)));
    } else {
        println!("{} sheets\n{}", all.len(), table_of(&all));
    }
    let mut known = Known::default();
    for (name, file) in files(&folder().join("known")) {
        known.add(&file, &name).unwrap_or_else(|e| panic!("{e}"));
    }
    let (mut new, mut changed) = (Vec::new(), Vec::new());
    for (r, j) in &all {
        let before = known.rows.remove(&(r.file.clone(), r.written.clone()));
        let line = format!("{} | {} | {}", j.outcome.name(), r.file, r.written);
        match before {
            None if j.outcome == Outcome::Unmarked => new.push(format!(
                "WRONG WITHOUT A MARK, and new: {}    It can go on the list only by hand, into known/{WORST}, under a cause:\n    {line}\n",
                told(r, j)
            )),
            None if j.outcome != Outcome::Right => new.push(format!(
                "NEW FAULT: {}    Repair it, or put this line into a group of known/ with its cause:\n    {line}\n",
                told(r, j)
            )),
            Some((old, group)) if j.outcome == Outcome::Right => changed.push(format!(
                "RIGHT NOW, was {}: take its line off the list, {group}\n{}",
                old.name(),
                told(r, j)
            )),
            Some((old, group)) if old != j.outcome => changed.push(format!(
                "CHANGED, was {}, is {} now: change its line in the list, {group}\n{}    {line}\n",
                old.name(),
                j.outcome.name(),
                told(r, j)
            )),
            _ => {}
        }
    }
    if only.is_none() {
        let gone = known.rows.iter().map(|((file, texts), (_, group))| {
            format!("NO SUCH ROW: {file} | {texts}: take it off the list, {group}\n")
        });
        changed.extend(gone);
    }
    let red = !new.is_empty() || !changed.is_empty();
    assert!(
        !red,
        "\n{} new faults, {} that changed.\n\n{}\n{}",
        new.len(),
        changed.len(),
        new.join("\n"),
        changed.join("\n")
    );
}

/// The table stays as large as it was asked for, and each kind has rows that are sure and rows that are a question or marked.
#[test]
fn the_table_has_its_kinds() {
    let all = rows();
    assert!(all.len() >= 200, "{} rows", all.len());
    let kinds: BTreeMap<&str, usize> = all.iter().fold(BTreeMap::new(), |mut by, r| {
        *by.entry(r.kind()).or_default() += 1;
        by
    });
    let wanted = [
        "contradictions",
        "counts",
        "finish-material",
        "general",
        "projection",
        "scale",
        "sheets-parts",
        "thickness",
        "unit",
        "unit-mixed",
        "unit-signs",
    ];
    for kind in wanted {
        assert!(
            kinds.get(kind).is_some_and(|n| *n >= 15),
            "{kind}: {:?} rows",
            kinds.get(kind)
        );
    }
}
