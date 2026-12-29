//! The list of known faults, `known/`: groups with a reason, and the rows that fail because of it.
//! Provenance: original code; the format is in README.md.

use crate::judge::Outcome;
use crate::table::{Sheet, lines};
use std::collections::BTreeMap;

/// Between two texts of one line.
pub const NEXT: &str = " ¦ ";

pub type Key = (Sheet, String);

#[derive(Default)]
pub struct Known {
    /// Of each row that fails: how, and in which group it stands.
    pub rows: BTreeMap<Key, (Outcome, usize)>,
    /// The name of each group with its file.
    pub groups: Vec<String>,
}

struct Group {
    name: String,
    why: bool,
    repair: bool,
    rows: usize,
}

impl Group {
    fn check(&self) -> Result<(), String> {
        match (self.why, self.repair, self.rows) {
            (true, true, 1..) => Ok(()),
            _ => Err(format!("{}: needs why:, repair: and rows", self.name)),
        }
    }
}

impl Known {
    pub fn add(&mut self, file: &str, name: &str) -> Result<(), String> {
        let mut group: Option<Group> = None;
        for (line, text) in lines(file) {
            let wrong = |why: &str| format!("known/{name}:{line}: {why}");
            if let Some(title) = text.strip_prefix("== ") {
                if let Some(g) = &group {
                    g.check()?;
                }
                let title = format!("{title} (known/{name}:{line})");
                self.groups.push(title.clone());
                group = Some(Group {
                    name: title,
                    why: false,
                    repair: false,
                    rows: 0,
                });
                continue;
            }
            let g = group.as_mut().ok_or_else(|| wrong("no group before it"))?;
            if text.starts_with("why: ") {
                g.why = true;
                continue;
            }
            if text.starts_with("repair: ") {
                g.repair = true;
                continue;
            }
            let columns: Vec<&str> = text.splitn(3, " | ").collect();
            let [how, sheet, texts] = columns[..] else {
                return Err(wrong("how | unit | texts"));
            };
            let sheet = match sheet {
                "inch" => Sheet::Inch,
                "mm" => Sheet::Mm,
                "?" => Sheet::Unknown,
                _ => return Err(wrong("no such unit")),
            };
            let all = Outcome::ALL.into_iter().filter(|o| *o != Outcome::Right);
            let how = all.into_iter().find(|o| o.name() == how);
            let how = how.ok_or_else(|| wrong("no such way to fail"))?;
            for one in texts.split(NEXT) {
                let entry = (how, self.groups.len() - 1);
                if self
                    .rows
                    .insert((sheet, one.trim().into()), entry)
                    .is_some()
                {
                    return Err(wrong(&format!("{one} stands twice in the list")));
                }
                g.rows += 1;
            }
        }
        group.map_or(Ok(()), |g| g.check())
    }
}
