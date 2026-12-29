//! What SolidCraft shows in a box after each import (#188): the first line says how it stands and the one thing to do next, and
//! each row below is a whole message, short enough to be read there. What can never matter for the part has no row (rows.rs).
//! Provenance: original code; the fields are those of SolidCraft's report for importers (docs/plugins.md, v0.75.0).

use crate::doubts;
use crate::kept::{self, Kept};
use crate::part::{Built, Params, Why};
use crate::points::{ABOUT, LEFT, LOOK, Points, ROW};
use crate::rows::{assumed, behind, left, of_topic, unread};
use crate::sizes::{OUT_OF_LINE, Read};
use crate::thick;
use crate::thoughts::{asked, behind_words, large, thoughts};
use crate::unit::Against;
use crate::words::{Next, plain};
use pdf2sc_plugin::short;
use pdf2sc_reader::Page;
use pdf2sc_reader::sizes::{Aside, Topic};
use serde_json::{Value, json};

/// Letters of the first line. With more of them SolidCraft 0.75.0 does not open the drawing at all.
const LINE: usize = 240;

pub struct Report {
    /// Which page it is, when the file has more.
    page: String,
    summary: String,
    points: Points,
    /// What stands on the sheet and is in no size.
    pub asides: Vec<Aside>,
    from: From,
    /// The unit that the person chose is not the one of the drawing.
    pub against: Option<Against>,
    /// What the first line says of the chosen unit when there is a part.
    pub chose: Option<String>,
    /// The rows about the thickness that the person typed.
    pub typed: Vec<[String; 2]>,
}

/// What was opened, and so where the person finds the drawing.
#[derive(Clone, Copy, PartialEq, Eq)]
enum From {
    /// The sheet is a picture in the design.
    Picture,
    /// No picture of it could be made: its lines are a sketch.
    Lines,
    /// A file of sizes: the drawing is not in it.
    File,
}

/// What was not sure when the sizes were read.
pub struct Said {
    /// One row for all sizes.
    unit: Option<[String; 2]>,
    about: Vec<[String; 2]>,
    unused: Vec<[String; 2]>,
    material: Option<String>,
}

impl Said {
    pub fn new(read: &Read) -> Self {
        Said {
            unit: read.unit.clone(),
            about: read.about.clone(),
            unused: read.unused.clone(),
            material: read.file.drawing.title_block.material.clone(),
        }
    }

    /// The row about a view that was set in line. Without a part it counts too: the reason rests on it.
    fn moved(&self) -> Option<&[String; 2]> {
        self.about.iter().find(|a| a[0] == OUT_OF_LINE)
    }
}

impl Report {
    pub fn new(page: &Page, pages: usize, painted: bool) -> Self {
        let mut out = Report {
            page: if pages > 1 {
                format!("This is page 1 of {pages}. ")
            } else {
                String::new()
            },
            summary: String::new(),
            points: Points::default(),
            asides: Vec::new(),
            from: if painted { From::Picture } else { From::Lines },
            against: None,
            chose: None,
            typed: Vec::new(),
        };
        for [code, row, more] in doubts::about(page) {
            out.add(LOOK, code, row, more);
        }
        if !painted {
            out.add(
                LEFT,
                "picture",
                "The picture of the sheet: only its lines are here",
                "",
            );
        }
        out
    }

    /// Of a file that the web page saved (saved.rs).
    pub fn of_a_file() -> Self {
        Report {
            page: String::new(),
            summary: String::new(),
            points: Points::default(),
            asides: Vec::new(),
            from: From::File,
            against: None,
            chose: None,
            typed: Vec::new(),
        }
    }

    fn add(&mut self, severity: &'static str, code: &'static str, text: &str, behind: &str) {
        self.points.add(severity, code, text, behind);
    }

    fn aside(&mut self, wanted: fn(Topic) -> bool) {
        let (all, others) = std::mem::take(&mut self.asides)
            .into_iter()
            .partition(|a| wanted(a.topic));
        self.asides = others;
        let all: Vec<Aside> = all;
        for a in all {
            // A note is a loss only when it is about the shape, and only a person can say that. So it stands behind the questions.
            use Topic::{Hidden, Notes, Plan, Scales, TitleBlock};
            let look = matches!(a.topic, Hidden | Scales | Plan | Notes | TitleBlock);
            let severity = if look { LOOK } else { LEFT };
            let (code, more) = behind(a.topic);
            for row in of_topic(&a) {
                self.add(severity, code, &row, more);
            }
        }
    }

    fn typed(&mut self) {
        for [row, more] in std::mem::take(&mut self.typed) {
            self.add(LOOK, "drawing", &row, &more);
        }
    }

    /// `named`: the text that has a row of its own already.
    fn unused(&mut self, said: &Said, named: Option<&str>) {
        let all = said.unused.iter().filter(|u| named != Some(&u[0]));
        for [size, why] in all {
            let row = format!("The size \"{size}\": {why}");
            self.add(LEFT, "unused", &row, "Nothing was made from it.");
        }
    }

    /// Also each doubtful size with its value and what is asked about it. What the person typed comes before them: it can be left over
    /// from another drawing. The notes of the sheet come last (`notes`).
    fn said(&mut self, said: &Said, params: &Params, named: Option<&str>) {
        self.unused(said, named);
        self.typed();
        if let Some([row, more]) = &said.unit {
            self.add(LOOK, "unit", row, more);
        }
        if !params.asked.is_empty() {
            let more = "The comment of each doubtful size begins with \"??\" and has the reason. In the list of parameters it can be cut off.";
            let row = "To find the doubtful sizes: Parameters, and type check in the Filter";
            self.add(LOOK, "find", row, more);
        }
        for [row, more] in asked(&params.checks, ROW) {
            self.add(LOOK, "check", &row, &more);
        }
        for [row, more] in &said.about {
            self.add(LOOK, "drawing", row, more);
        }
        self.aside(|topic| !matches!(topic, Topic::Notes | Topic::TitleBlock));
    }

    fn left(&mut self, not: &[String]) {
        for text in not {
            for row in left(text) {
                self.add(LEFT, "left", &row, &format!("{}.", large(text)));
            }
        }
    }

    /// `all`: what to do when there is no point below; `some`: when there is one. SolidCraft shows all that is left out before the
    /// questions, so the first line has their number.
    fn next(&mut self, how: &str, params: &Params, all: &str, some: &str) {
        let next = if self.points.is_empty() { all } else { some };
        let sizes = params.all.len();
        // A unit from the last drawing can still be chosen, so this stands in the first line. There is no room for the number of
        // doubtful sizes too: each has its row, and to check each size is more.
        let doubt = match (self.chose.take(), params.asked.len()) {
            (Some(line), _) => format!(" {line} Check each size."),
            (None, 0) => String::new(),
            (None, 1) => format!(" 1 of its {sizes} sizes is doubtful: look for \"Check\" below."),
            (None, n) => {
                format!(" {n} of its {sizes} sizes are doubtful: look for \"Check\" below.")
            }
        };
        self.summary = format!("{}{how}{doubt} Next: {next}.", self.page);
    }

    /// The person wants to see the sizes first.
    pub fn review(&mut self, said: &Said, params: &Params, not: &[String]) {
        self.left(not);
        self.said(said, params, None);
        self.aside(|_| true);
        let how = match params.all.len() {
            1 => "The sheet is open, with 1 size in Parameters and no part.".to_string(),
            n => format!("The sheet is open, with {n} sizes in Parameters and no part."),
        };
        self.next(
            &how,
            params,
            "check each size against the sheet",
            "check the points below against the sheet",
        );
    }

    pub fn part(&mut self, said: &Said, built: &Built) {
        self.left(&built.not);
        self.said(said, &built.params, built.noted.as_deref());
        // SolidCraft can fill the tick in from the last drawing, so this is what to read before all else.
        if let Some(odd) = &built.odd {
            let more = "The part is built all the same, because \"Build it though one line does not fit\" is ticked. That tick can be left over from another drawing: look at this line first.";
            let mut them = Points::default();
            them.add(
                LEFT,
                "odd",
                "One line does not fit the others: look at it first",
                more,
            );
            for row in thoughts(odd, ROW) {
                them.add(LEFT, "odd", &row, more);
            }
            self.points.first(them);
        }
        for text in &built.assumed {
            if let Some(row) = assumed(text, &built.params) {
                self.add(LOOK, "assumed", &row, &format!("{}.", large(text)));
            }
        }
        if let Some(note) = &built.noted {
            for a in self.asides.iter_mut().filter(|a| a.topic != Topic::Hidden) {
                a.each.retain(|e| e[0] != *note);
            }
        }
        self.aside(|_| true);
        let is_picture = self.from == From::Picture;
        if is_picture && !self.points.is_empty() {
            let row = "To see the drawing: press its eye, choose the view Top, and zoom out";
            let more = "The drawing lies flat beside the part, and Fit goes by the part alone. Its eye is in the browser under Canvases, at \"Original drawing (does not change)\".";
            self.add(LOOK, "drawing", row, more);
        }
        // The finished part comes alone, so the line says where the drawing is.
        let (how, drawing) = match self.from {
            From::Picture => (
                "The part is built, but nobody has checked it yet.",
                "the drawing, which is hidden: press its eye under Canvases",
            ),
            From::Lines => (
                "The part is built, but nobody has checked it yet.",
                "the drawing, which is hidden: press its eye under Sketches",
            ),
            From::File => ("The part is built from the saved sizes.", "your drawing"),
        };
        let seen = if is_picture {
            ", choose the view Top and zoom out"
        } else {
            ""
        };
        self.next(
            how,
            &built.params,
            &format!("compare it with {drawing}{seen}"),
            &format!("check the points below against {drawing}"),
        );
    }

    /// The sheet is there, and no part: why, and what to do. `said`: when the sizes were read. `kept`: what is there instead.
    pub fn no_part(&mut self, why: &Why, said: Option<&Said>, mut kept: Kept) {
        let (mut reason, next) = plain(&why.rule);
        let unread = unread(&self.asides);
        let material = said.and_then(|s| s.material.as_ref());
        let thick = thick::named(&mut reason, &self.asides, material);
        // In a wrong unit a good sheet can give no part, and the reason alone would send the person to the wrong place.
        let against = self.against.take();
        let can_be_why = against.as_ref().is_some_and(|a| a.can_be_why);
        let if_right = can_be_why.then(|| format!("If the unit is right: {}", next.said()));
        let if_same = kept.drawn.is_some().then(|| {
            let next = kept::of_a_file(next);
            format!("If the view that was set in line shows the same part: {next}")
        });
        let if_right = if_right.or(if_same).unwrap_or_default();
        // The numbers of the views are those on the drawing, not those after one of them was moved.
        let own = why.about.split("; on the sheet are ").next();
        let own = own.filter(|about| !about.starts_with("on the sheet are "));
        let own = own.unwrap_or_default();
        let whole = match kept.drawn {
            Some(_) => own,
            None => &why.about,
        };
        let more = [whole, &why.more, &if_right, next.more()].map(str::trim);
        let more: Vec<&str> = more.into_iter().filter(|m| !m.is_empty()).collect();
        self.add(
            LEFT,
            "part",
            &format!("No part: {reason}."),
            &more.join(" "),
        );
        let (mut line, mut next) = (String::new(), next);
        if let Some(against) = against {
            line = format!(" {}", against.line);
            if can_be_why {
                next = Next::Other("open this file again and check its Unit");
            }
            let more = format!(
                "{} If you did not mean to choose it, open the drawing again with the Unit \"From the drawing\".",
                against.whole
            );
            self.add(LOOK, "unit", &against.row(), &more);
            kept.unit = None;
            kept.other_unit = !can_be_why;
        }
        let of_a_file = self.from == From::File;
        if let Some([row, more]) = said.and_then(Said::moved) {
            self.add(LOOK, "drawing", row, more);
        }
        if let Some(drawn) = &kept.drawn {
            next = Next::Other("look below whether the view that was set in line is of this part");
            let row = "Is it of another part? Open this again and type which views to use";
            self.add(LOOK, "drawing", row, &format!("{}.", large(drawn)));
            for row in thoughts(drawn, ROW) {
                self.add(LOOK, ABOUT, &row, "");
            }
        }
        // A list of all views is no row, but for a file: its form asks for their numbers.
        for row in behind_words("Look here: ", if of_a_file { whole } else { own }, ROW) {
            self.add(LOOK, ABOUT, &row, "");
        }
        self.typed();
        for (code, row, more) in kept.rows() {
            self.add(LOOK, code, &row, more);
        }
        if of_a_file {
            self.left(&kept.not);
        }
        // A size that was found and cannot be used can be the very one that the part needs.
        if let Some(said) = said {
            self.unused(said, None);
        }
        for text in &unread {
            let row = format!("The text \"{text}\": is it a size? It was not read as one");
            self.add(LEFT, "unread", &row, "The part may need it.");
        }
        for text in thick.iter().filter(|t| !unread.contains(t)) {
            let row = format!("The text \"{text}\": does it say how thick the part is?");
            self.add(LEFT, "unread", &row, "If it does, type that number.");
        }
        // These can be the reason. The others are about a part that is there.
        self.aside(|topic| {
            use Topic::{Comments, Hidden, NoNumber, Pictures, Scales, Unseen};
            matches!(
                topic,
                NoNumber | Unseen | Hidden | Comments | Scales | Pictures
            )
        });
        self.summary = if of_a_file {
            kept.line(next)
        } else {
            format!(
                "{}{}{line} Next: {}",
                self.page,
                kept.how(),
                kept.next(next)
            )
        };
    }

    pub fn json(self) -> Value {
        json!({"summary": short(&self.summary, LINE), "items": self.points.items()})
    }
}
