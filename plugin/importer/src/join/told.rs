//! One drawing through the old way, the new way and both, as data for the score (tests/join/score.py): for each way the part
//! as the importer's own solid has it, or why there is none, and for the new way the slice at which it stopped. Not in what a
//! person gets from SolidCraft: `open` in lib.rs is that.
//! Provenance: original code.

use super::both::{Agree, both};
use super::{New, Way, new_way};
use crate::part::Why;
use crate::sha256::sha256;
use crate::sizes::{Source, read};
use crate::solid::Solid;
use crate::tried::{Answers, Tried, tried};
use pdf2sc_reader::sizes::{Aside, Sizes};
use pdf2sc_reader::{Drawing, Page, Refusal};
use serde_json::{Value, json};

/// Lines through the part along each of its edges, in each of the two other directions.
const LINES: usize = 32;

/// One page, read as far as both ways share it.
pub struct Probe {
    page: Page,
    sizes: Result<Sizes, String>,
    asides: Vec<Aside>,
    sha256: String,
    pages: usize,
    name: String,
}

fn round(n: f64) -> f64 {
    (n * 1e5).round() / 1e5
}

/// Where the lines along each edge of the box run inside of the solid, from its low corner: for the judge, which knows the
/// true part and shares no code with this.
fn lines(solid: &Solid) -> Vec<Vec<f64>> {
    let [low, high] = solid.ends;
    let mut out = Vec::new();
    for axis in 0..3 {
        let [u, v] = crate::solid::others(axis);
        for i in 0..LINES {
            for k in 0..LINES {
                let share = |n: usize| (n as f64 + 0.37) / LINES as f64;
                let mut p = low;
                p[u] = low[u] + share(i) * (high[u] - low[u]);
                p[v] = low[v] + share(k) * (high[v] - low[v]);
                let spans = solid.along(p, axis);
                let ends = spans
                    .iter()
                    .flat_map(|s| [s[0] - low[axis], s[1] - low[axis]]);
                out.push(ends.map(round).collect());
            }
        }
    }
    out
}

fn part(tried: &Tried) -> Value {
    let solid = &tried.built.solid;
    let [low, high] = solid.ends;
    let long = [0, 1, 2].map(|k| round(high[k] - low[k]));
    let unit_marked = tried.unit.is_marked();
    let marked = unit_marked || !tried.guesses.title(&tried.built, None).is_empty();
    json!({
        "box": long, "volume": solid.volume(), "lines": lines(solid), "marked": marked,
        "unit_marked": unit_marked, "doubts": tried.guesses.join.len(),
        "features": tried.built.features.len(),
    })
}

fn no_part(why: &Why) -> Value {
    json!({"rule": why.rule, "about": why.about})
}

fn old_told(old: &Result<Tried, Why>) -> Value {
    match old {
        Ok(tried) => json!({"part": part(tried)}),
        Err(why) => json!({"no_part": no_part(why)}),
    }
}

fn new_told(new: &New) -> Value {
    let mut out = match &new.part {
        Ok(tried) => json!({"part": part(tried)}),
        Err(stop) => json!({"stop": {"slice": stop.slice.name(), "why": stop.why}}),
    };
    out["outer"] = json!(new.outer);
    out["doubts"] = json!(new.doubts);
    out["closed"] = json!(new.closed);
    let counts: serde_json::Map<String, Value> = new
        .counts
        .iter()
        .map(|(k, n)| (k.to_string(), json!(n)))
        .collect();
    out["counts"] = Value::Object(counts);
    out
}

impl Probe {
    /// `number`: the page, from 0.
    pub fn open(bytes: Vec<u8>, name: &str, number: usize) -> Result<Self, Refusal> {
        let sha256 = sha256(&bytes);
        let drawing = Drawing::open(bytes)?;
        let (mut page, _) = drawing.read_upright(number)?;
        let sizes = page.sizes_in(None).map_err(|why| why.to_string());
        let mut asides = Vec::new();
        if let Ok(sizes) = &sizes {
            page.thin_by_color(sizes);
            asides = page.asides(sizes);
        }
        Ok(Probe {
            page,
            sizes,
            asides,
            sha256,
            pages: drawing.pages(),
            name: name.to_string(),
        })
    }

    /// How many pages the file has.
    pub fn pages(&self) -> usize {
        self.pages
    }

    fn source(&self) -> Source<'_> {
        Source {
            name: &self.name,
            sha256: &self.sha256,
            pages: self.pages,
        }
    }

    pub(super) fn old(&self) -> Result<Tried, Why> {
        let sizes = self.sizes.as_ref().map_err(|why| Why::new(why.clone()))?;
        let answers = Answers::default();
        let read = read(&self.page, sizes, &self.source(), None, answers.doubt)?;
        tried(read, answers, &self.asides).1
    }

    pub(super) fn new_(&self) -> Option<New> {
        let sizes = self.sizes.as_ref().ok()?;
        let on_doubt = Answers::default().doubt;
        Some(new_way(
            &self.page,
            sizes,
            &self.source(),
            None,
            on_doubt,
            &self.asides,
        ))
    }

    /// What this way gives.
    pub fn told(&self, way: Way) -> Value {
        match way {
            Way::Old => old_told(&self.old()),
            Way::New => match self.new_() {
                Some(new) => new_told(&new),
                None => json!({"stop": {"slice": "statements", "why": "the page was not read"}}),
            },
            Way::Both => {
                let Some(new) = self.new_() else {
                    return old_told(&self.old());
                };
                let (made, agree) = both(self.old(), new);
                let mut out = old_told(&made);
                out["agree"] = json!(match agree {
                    Agree::Same => "same".to_string(),
                    Agree::Differ(how) => format!("differ: {how}"),
                    Agree::OnlyOld(None) => "only old".to_string(),
                    Agree::OnlyOld(Some(says)) => format!("only old, outline says {says}"),
                    Agree::OnlyNew => "only new".to_string(),
                    Agree::Neither => "neither".to_string(),
                });
                out
            }
        }
    }
}
