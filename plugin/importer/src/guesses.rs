//! What the importer took by itself for a part, because the drawing does not say it or something on it does not fit (#188): how many
//! guesses, and how the first line of the report and its first rows say them.
//! Provenance: original code; which guesses are tried, and in which order, stands in tried.rs.

use crate::part::{Built, Why};
use crate::points::{LEFT, LOOK, Points};
use crate::rows::assumed;
use crate::thoughts::large;
use crate::two::Two;
use crate::words::plain;
use pdf2sc_plugin::sketches::{CHECK_NAME as CHECK, bare_title, check_title};

/// The reason of the builder that is about lines in one view, which it names.
const LINES: &str = "lines inside a view: a pocket, a rib or a step that no outline shows";

#[derive(Clone, Debug, Default)]
pub struct Guesses {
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
    /// Notes about a chamfer that do not say for how many edges they are, and are taken for all that are drawn that large.
    pub chamfers: usize,
    /// How many of the four steps were needed: the middle, the lines, the plate, one odd line.
    pub steps: usize,
    /// All views beside that of the plate show only its edge.
    pub edges_only: bool,
    /// Something about the whole sheet was assumed, and has its row: by which symbol the views stand, which of two units counts, or
    /// that a view a little out of line belongs to the others.
    pub of_the_sheet: bool,
    /// A text of the sheet asks for a hole or another shape that is not in the part (texts.rs).
    pub lacks: bool,
    /// The sheet is for two parts, and one is drawn. This is said by the sheet, so it is no guess.
    pub two: Option<Two>,
    /// The rows about the left-hand threads: those that the design has too, and those that nobody can find on the part.
    pub left_hand: [Vec<[String; 2]>; 2],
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
        if let Some(two) = &self.two {
            out.add(LEFT, "drawing", &two.left(), &two.behind());
        }
        for [row, more] in self.left_hand.iter().rev().flatten() {
            out.add(LOOK, "drawing", row, more);
        }
        if let Some(odd) = odd {
            let more = format!(
                "{odd}. All others fit, so the part is built without it. The sizes that lead to it say \"check this\" in Parameters. Look at this line first."
            );
            let first = odd.split(". ").next().unwrap_or(odd);
            out.add(LEFT, "odd", "One line that does not fit the others", &more);
            out.add(LEFT, "odd", first, &more);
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
                chamfers,
                "taken for all chamfers drawn this large",
                "It does not say for how many edges it is. Each one says \"check this\" in Parameters.",
            ),
        ] {
            if let Some(what) = what {
                out.add(LOOK, "guess", &format!("Guess: {what} {behind}"), more);
            }
        }
        out
    }

    /// The name of the design: "CHECK: " and that of the drawing as soon as one thing of the part is not said by the drawing or not
    /// sure, or a text asks for a shape that the part lacks. Which of two parts of a sheet it is stands there too. Empty when all is
    /// sure: SolidCraft calls it after the file then.
    pub fn title(&self, built: &Built, name: Option<&str>) -> String {
        let is_assumed = |t: &String| assumed(t, &built.params).is_some();
        let is_sure = self.all(built.odd.as_deref()).is_empty()
            && !self.of_the_sheet
            && !self.lacks
            && self.left_hand[1].is_empty()
            && built.params.asked.is_empty()
            && !built.assumed.iter().any(is_assumed);
        match (&self.two, is_sure) {
            (None, true) => String::new(),
            (None, false) => check_title(name),
            (Some(two), true) => format!("{}: {}", two.title(), bare_title(name)),
            (Some(two), false) => format!("{CHECK}{}: {}", two.title(), bare_title(name)),
        }
    }
}
