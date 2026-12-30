//! The list of known faults of the table of sheets, `known/`: groups with a cause, and the rows that fail because of it.
//! Provenance: original code; the format is in ../README.md.

use crate::judge::Outcome;
use crate::row::lines;
use std::collections::BTreeMap;

/// A row by its file and its texts: a line number changes when a row is added above it.
pub type Key = (String, String);

/// Only this file may hold a fault without a mark, and it holds nothing else.
pub const WORST: &str = "1-unmarked.txt";

#[derive(Default)]
pub struct Known {
    /// Of each row that fails: how, and the group that it stands in.
    pub rows: BTreeMap<Key, (Outcome, String)>,
}

impl Known {
    pub fn add(&mut self, file: &str, name: &str) -> Result<(), String> {
        // The group, and whether it has its cause, its repair and a row.
        let mut group: Option<(String, [bool; 3])> = None;
        let check = |g: &Option<(String, [bool; 3])>| match g {
            Some((title, has)) if has.contains(&false) => {
                Err(format!("{title}: needs why:, repair: and a row"))
            }
            _ => Ok(()),
        };
        for (line, text) in lines(file) {
            let wrong = |why: &str| format!("known/{name}:{line}: {why}");
            if let Some(title) = text.strip_prefix("== ") {
                check(&group)?;
                group = Some((format!("{title} (known/{name}:{line})"), [false; 3]));
                continue;
            }
            let (title, has) = group.as_mut().ok_or_else(|| wrong("no group before it"))?;
            if text.starts_with("why: ") || text.starts_with("repair: ") {
                has[usize::from(text.starts_with("repair: "))] = true;
                continue;
            }
            let cells: Vec<&str> = text.splitn(3, " | ").map(str::trim).collect();
            let [outcome, file, texts] = cells[..] else {
                return Err(wrong("a row is `how it fails | file | texts`"));
            };
            let outcome = Outcome::of(outcome).filter(|o| *o != Outcome::Right);
            let outcome = outcome.ok_or_else(|| wrong("unmarked, marked, asked or lost"))?;
            if (outcome == Outcome::Unmarked) != (name == WORST) {
                return Err(wrong(
                    "a fault without a mark stands in 1-unmarked.txt, and nothing else does",
                ));
            }
            let before = self
                .rows
                .insert((file.into(), texts.into()), (outcome, title.clone()));
            if before.is_some() {
                return Err(wrong("this row stands there twice"));
            }
            has[2] = true;
        }
        check(&group)
    }
}

#[test]
fn a_group_needs_its_cause() {
    let mut known = Known::default();
    let no_cause = known.add("== A\nrepair: x.rs\nlost | unit.txt | 7\n", "5-lost.txt");
    assert!(no_cause.unwrap_err().contains("needs why:"));
    let wrong_file = Known::default().add(
        "== A\nwhy: a\nrepair: b\nunmarked | unit.txt | 7\n",
        "5-lost.txt",
    );
    assert!(wrong_file.unwrap_err().contains("1-unmarked.txt"));
    let mut good = Known::default();
    good.add("== A\nwhy: a\nrepair: b\nunmarked | unit.txt | 7\n", WORST)
        .unwrap();
    assert_eq!(good.rows.len(), 1);
}
