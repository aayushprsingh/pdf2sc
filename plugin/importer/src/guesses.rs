//! What the importer took by itself for a part, because the drawing does not say it or something on it does not fit (#188): how many
//! guesses, and how the first line of the report and its first rows say them.
//! Provenance: original code; which guesses are tried, and in which order, stands in tried.rs.

use crate::part::{Built, Why};
use crate::points::{LEFT, LOOK, Points};
use crate::rows::assumed;
use crate::thoughts::large;
use crate::words::plain;
use pdf2sc_plugin::short;
use pdf2sc_plugin::sketches::check_title;

/// The reason of the builder that is about lines in one view, which it names.
const LINES: &str = "lines inside a view: a pocket, a rib or a step that no outline shows";

#[derive(Clone, Debug, Default)]
pub struct Guesses {
    /// One sign on the sheet says that it shows several parts, and it was built as one.
    pub several: Option<String>,
    /// The unit, by nothing but the way in which the numbers are written (unit.rs). Its row stands with those of the unit.
    pub unit: Option<&'static str>,
    /// It is one flat plate, and so thick: `10 mm`.
    pub plate: Option<String>,
    /// What speaks against the plate, as a sentence.
    pub misfit: Option<String>,
    /// Sizes that no text gives, from the lines.
    pub measured: usize,
    /// Holes and lengths that are taken as in the middle.
    pub middle: usize,
    /// Sizes that stand at one of several equal rounds, and are taken for all.
    pub equal: usize,
    /// Lengths across a round part that are taken as diameters.
    pub signs: usize,
    /// Circles out of line with the side of a round part are taken as its end.
    pub end: bool,
    /// Notes about a chamfer that do not say for how many edges they are, and are taken for all that are drawn that large.
    pub chamfers: usize,
    /// How many of the five steps were needed: the middle, the lines, another way to read a turned part, the plate, one odd line.
    pub steps: usize,
    /// All views beside that of the plate show only its edge.
    pub edges_only: bool,
    /// Something about the whole sheet was assumed, and has its row: by which symbol the views stand, which of two units counts, or
    /// that a view a little out of line belongs to the others.
    pub of_the_sheet: bool,
    /// Words of the sheet name its unit, also when a few sizes have the other one (mixed.rs).
    pub unit_is_said: bool,
    /// A text of the sheet asks for a hole or another shape that is not in the part (texts.rs).
    pub lacks: bool,
}

/// Why the views alone make no part, behind "Built as one flat plate".
pub fn misfit(why: &Why) -> String {
    if why.rule == LINES && why.about.starts_with("the view ") {
        let view = large(why.about.trim_end_matches('.'));
        return format!("{view} shows lines that do not fit this.");
    }
    format!("Its views alone make no part: {}.", plain(&why.rule).0)
}

fn many(n: usize, one: &str, more: &str) -> Option<String> {
    match n {
        0 => None,
        1 => Some(format!("1 {one}")),
        n => Some(format!("{n} {more}")),
    }
}

impl Guesses {
    fn all(&self, odd: Option<&str>) -> Vec<String> {
        let mut out = Vec::new();
        if let Some(sign) = &self.several {
            out.push(format!("Built as one part, but {sign}."));
        }
        if let Some(thick) = &self.plate {
            out.push(format!("Built as one flat plate, {thick} thick."));
            out.extend(self.misfit.clone());
        }
        if let Some(odd) = odd {
            // Which line, and in which view. Where it is there stands in the rows.
            let line = odd.split(". ").next().unwrap_or(odd);
            out.push(format!("Built although one line does not fit: {line}."));
        }
        let more = [
            self.unit
                .map(|its| format!("its unit is not named: it is taken as {its}.")),
            many(
                self.measured,
                "size was missing: it is measured from the lines.",
                "sizes were missing: they are measured from the lines.",
            ),
            many(
                self.middle,
                "place was missing: it is taken as in the middle.",
                "places were missing: they are taken as in the middle.",
            ),
            many(
                self.equal,
                "size is taken for all equal rounds.",
                "sizes are taken for all equal rounds.",
            ),
            many(
                self.signs,
                "size without a sign is taken as a diameter.",
                "sizes without a sign are taken as diameters.",
            ),
            self.end
                .then(|| "its end is taken from circles that are not in line with it.".into()),
            many(
                self.chamfers,
                "note is taken for all chamfers that are drawn this large.",
                "notes are taken for all chamfers that are drawn this large.",
            ),
        ];
        let begins = out.is_empty();
        out.extend(more.into_iter().flatten());
        if let Some(first) = out.first_mut().filter(|_| begins) {
            *first = format!("Built, but {first}");
        }
        out.iter().map(|t| large(t)).collect()
    }

    /// The beginning of the first line: what was taken, in plain words, in at most so many letters. None when nothing was.
    pub fn line(&self, odd: Option<&str>, most: usize) -> Option<String> {
        let all = self.all(odd);
        (1..=all.len()).rev().find_map(|n| {
            let mut text = all[..n].join(" ");
            if n < all.len() {
                // What has no room here has a row of its own below.
                text += " There are more guesses below.";
            }
            (n == 1 || text.chars().count() <= most).then_some(text)
        })
    }

    /// The rows that come before all others, each short enough to be read whole.
    pub fn rows(&self, odd: Option<&str>) -> Points {
        let mut out = Points::default();
        if let Some(odd) = odd {
            let more = format!(
                "{odd}. All others fit, so the part is built without it. The sizes that lead to it say \"check this\" in Parameters. Look at this line first."
            );
            let first = odd.split(". ").next().unwrap_or(odd);
            out.add(LEFT, "odd", "One line that does not fit the others", &more);
            out.add(LEFT, "odd", first, &more);
        }
        if let Some(sign) = &self.several {
            let more = format!(
                "{}. If the sheet shows several parts, put together or beside each other, this part is wrong. Each size says \"check this\" in Parameters.",
                large(sign)
            );
            let row = "Guess: it is one part. Does the sheet show several?";
            out.add(LOOK, "guess", row, &more);
        }
        if let Some(thick) = &self.plate {
            let its = self.misfit.as_deref().unwrap_or_default();
            let more = format!(
                "It is made from one view and cut right through. {its} If it is no flat plate, this part is wrong."
            );
            let row = format!("Guess: it is one flat plate, {thick} thick");
            out.add(LOOK, "guess", &row, &more);
        }
        let measured = many(self.measured, "size", "sizes");
        let middle = many(self.middle, "place", "places");
        let equal = many(self.equal, "size", "sizes");
        let signs = many(self.signs, "size", "sizes");
        let chamfers = many(self.chamfers, "note", "notes");
        for (what, behind, more) in [
            (
                measured,
                "measured from the lines",
                "No text on the drawing gives them, and its scale is proven. Each one says \"check this\" in Parameters.",
            ),
            (
                middle,
                "taken as in the middle",
                "They are drawn in the middle, and no text says so. Each one says \"check this\" in Parameters.",
            ),
            (
                equal,
                "taken for all equal rounds",
                "It stands at one of them only. Each one says \"check this\" in Parameters.",
            ),
            (
                signs,
                "without a sign taken as a diameter",
                "It goes across the middle of the part from edge to edge. Each one says \"check this\" in Parameters.",
            ),
            (
                chamfers,
                "taken for all chamfers drawn this large",
                "It does not say for how many edges it is. Each one says \"check this\" in Parameters.",
            ),
        ] {
            if let Some(what) = what {
                out.add(LOOK, "guess", &format!("Guess: {what} {behind}"), more);
            }
        }
        if self.end {
            let row = "Guess: its end is taken from circles that are not in line with it";
            let more = "With two round parts on one sheet they can be the end of the other one, and then this part is wrong. Compare both views.";
            out.add(LOOK, "guess", row, more);
        }
        out
    }

    /// Whether everything of the part is said by the drawing and sure.
    pub fn is_sure(&self, built: &Built) -> bool {
        let is_assumed = |t: &String| assumed(t, &built.params).is_some();
        self.all(built.odd.as_deref()).is_empty()
            && !self.of_the_sheet
            && !self.lacks
            && built.params.asked.is_empty()
            && !built.assumed.iter().any(is_assumed)
    }

    /// The name of the design: "CHECK: " and that of the drawing as soon as one thing of the part is not said by the drawing or not
    /// sure, or a text asks for a shape that the part lacks. Empty when all is sure: SolidCraft calls it after the file then.
    pub fn title(&self, built: &Built, name: Option<&str>) -> String {
        if self.is_sure(built) {
            String::new()
        } else {
            check_title(name)
        }
    }

    /// The name of the body: begins with "CHECK: " whenever `title` does, because saving in SolidCraft renames the design after its
    /// file while the body keeps its name.
    pub fn body(&self, built: &Built) -> String {
        if self.is_sure(built) {
            built.body.clone()
        } else {
            short(&format!("CHECK: {}", built.body), 80)
        }
    }
}
