//! In which unit the part is built: the one that the person chose, the one that the drawing names, or the likely one, and then each
//! number says "?? check this:". When the way of writing numbers is the only sign, the unit is a guess, for who wants a part with
//! guesses (tried.rs). When the signs of the sheet disagree or are too few, there is no part.
//! Provenance: original code; the rules are in docs/decisions/187-unit-from-the-sheet.md. What the signs are stands in `reader/`.

use crate::part::Why;
use crate::thoughts::large;
use crate::tried::Doubt;
use pdf2sc_plugin::measure::tidy;
use pdf2sc_reader::sizes::{Both, Says, Sizes, State, Unit, UnitSigns};
use pdf2sc_reader::{Page, Refusal};

pub struct Taken {
    pub unit: Unit,
    /// Who said it, in the words of docs/format.md.
    pub from: &'static str,
    /// Why each number of the part has to be checked.
    pub doubt: Option<String>,
    /// The row of the report for all sizes, and the reason behind it.
    pub told: Option<[String; 2]>,
    /// It is a guess, or in doubt: for the first line of the report, behind "Built, but ".
    pub line: Option<String>,
}

/// The unit that the person chose. It can be left over from the drawing before.
pub struct Choice {
    pub unit: Unit,
    /// The sheet as it is read without the choice, which would hide what is against it.
    pub plain: Sizes,
    pub against: Option<Against>,
    signs: UnitSigns,
}

/// What the drawing says against the choice.
#[derive(Clone)]
pub struct Against {
    /// For the first line of the report.
    pub line: String,
    /// The same with the signs.
    pub whole: String,
    /// It can be why there is no part.
    pub can_be_why: bool,
}

impl Against {
    /// The row of the report.
    pub fn row(&self) -> String {
        let said = self.line.trim_end_matches('.');
        format!("Check the unit: {}", said.replacen("You", "you", 1))
    }
}

pub fn word(unit: Unit) -> &'static str {
    match unit {
        Unit::Mm => "mm",
        Unit::Inch => "inches",
    }
}

fn other(unit: Unit) -> Unit {
    match unit {
        Unit::Mm => Unit::Inch,
        Unit::Inch => Unit::Mm,
    }
}

/// The row for a sheet that gives its sizes in both units: the one that was taken, and how far the other one is from it.
fn both_row(both: &Both, unit: Unit, from: &str) -> [String; 2] {
    let (yes, no) = (word(unit), word(other(unit)));
    let apart = tidy(both.apart, 3);
    let (short, long) = if apart == "0" {
        (
            "they agree".to_string(),
            "The two numbers of each size agree.".to_string(),
        )
    } else {
        (
            format!("up to {apart} mm apart"),
            format!(
                "The largest difference is {apart} mm: {} and {} stand at one size.",
                both.inch, both.mm
            ),
        )
    };
    let row = format!("The sheet gives mm and inches: {yes} taken, {short}");
    let begin = "The sheet gives sizes in both units, and no words say which one counts.";
    let end = format!("If it should be {no}, open the drawing again and choose its Unit.");
    let all = [begin, from, &long, &end];
    let all: Vec<&str> = all.into_iter().filter(|s| !s.is_empty()).collect();
    [row, all.join(" ")]
}

/// What to do next stands in reasons.txt.
fn refused(rule: &str, signs: Option<&UnitSigns>) -> Why {
    let all = [Unit::Mm, Unit::Inch].into_iter().filter_map(|unit| {
        let list = signs?.of(unit);
        (!list.is_empty()).then(|| format!("For {}: {}.", word(unit), list.join("; ")))
    });
    Why {
        about: all.collect::<Vec<_>>().join(" "),
        ..Why::new(rule)
    }
}

/// Why the signs that are listed are not enough. None: there is no sign.
fn too_few(signs: &UnitSigns) -> Option<&'static str> {
    match signs.of(Unit::Mm).len() + signs.of(Unit::Inch).len() {
        0 => None,
        1 => Some("One sign is not enough: two different kinds are needed."),
        _ => Some(
            "That is too little: two different kinds of signs are needed. A text counts as one, and numbers such as 1.375 can be mm too.",
        ),
    }
}

fn against(plain: &Sizes, signs: &UnitSigns, unit: Unit) -> Option<Against> {
    // Centimeters are refused in any case.
    if plain.foreign.is_some() {
        return None;
    }
    let (yes, no) = (word(unit), word(other(unit)));
    if plain.unit == Some(unit) {
        let line = format!("You chose {yes}, but the scale fits the lines only in {no}.");
        return plain.scale.other.map(|_| Against {
            whole: line.clone(),
            line,
            can_be_why: true,
        });
    }
    let signs = signs.strong(other(unit));
    let says = if plain.unit.is_some() && plain.both.is_none() {
        format!("the drawing says {no}")
    } else if plain.units.len() > 1 || plain.both.is_some() {
        format!("the drawing names {no} too")
    } else if signs.is_empty() {
        return None;
    } else {
        format!("the sheet speaks for {no}")
    };
    let line = format!("You chose {yes}, but {says}");
    let whole = if let Some(both) = &plain.both {
        let [_, more] = both_row(both, unit, "");
        format!("{line}. {more}")
    } else if plain.unit.is_some() || signs.is_empty() {
        format!("{line}.")
    } else {
        format!("{line}: {}.", signs.join("; "))
    };
    Some(Against {
        line: format!("{line}."),
        whole,
        can_be_why: true,
    })
}

impl Choice {
    pub fn new(page: &Page, unit: Unit) -> Result<Self, Refusal> {
        let plain = page.sizes()?;
        let signs = page.unit_signs(&plain);
        Ok(Choice {
            unit,
            against: against(&plain, &signs, unit),
            plain,
            signs,
        })
    }

    /// For the first line of a report with a part: what is against the choice, or that nothing speaks for it.
    pub fn line(&self) -> Option<String> {
        if let Some(against) = &self.against {
            return Some(against.line.clone());
        }
        let is_said = self.plain.unit.is_some() || !self.signs.strong(self.unit).is_empty();
        let yes = word(self.unit);
        (!is_said).then(|| format!("You chose {yes}; the drawing does not say its unit."))
    }

    /// The person has the last word. When the drawing says something else, each number tells it.
    fn taken(&self) -> Taken {
        let doubt = self.against.as_ref().map(|a| a.whole.clone());
        let told = match &self.against {
            Some(against) => Some([against.row(), against.whole.clone()]),
            None if self.plain.unit.is_some() => {
                let from = format!("You chose {}.", word(self.unit));
                let both = self.plain.both.as_ref();
                both.map(|b| both_row(b, self.unit, &from))
            }
            None => {
                let (yes, no) = (word(self.unit), word(other(self.unit)));
                let mut whole = format!("The drawing does not name its unit. You chose {yes}.");
                // Strong ones are in `against`.
                let weak = self.signs.of(other(self.unit));
                if !weak.is_empty() {
                    whole += &format!(" A weak sign for {no}: {}.", weak.join("; "));
                }
                let row = format!("Check the unit: you chose {yes}, and the drawing names none");
                Some([row, whole])
            }
        };
        Taken {
            unit: self.unit,
            from: "person",
            told,
            doubt,
            line: None,
        }
    }
}

/// The sizes of the page. When the drawing names a unit, and its scale fits the lines only in the other one, they are read in that
/// one: but not when a size has the named unit at its number, and not for a person who wants to be told.
pub fn sizes(page: &Page, chosen: Option<Unit>, on_doubt: Doubt) -> Result<Sizes, Refusal> {
    let read = page.sizes_in(chosen)?;
    let at_sizes = read.unit.map_or(0, |unit| marks(&read, unit));
    let proven = read.scale.other.filter(|_| {
        chosen.is_none() && read.foreign.is_none() && at_sizes == 0 && on_doubt == Doubt::Build
    });
    if proven.is_some() {
        let again = page.sizes_in(proven)?;
        if again.scale.state == State::Agree {
            return Ok(again);
        }
    }
    Ok(read)
}

/// How many sizes have this unit at their number.
fn marks(sizes: &Sizes, unit: Unit) -> usize {
    match unit {
        Unit::Mm => sizes.marks.mm,
        Unit::Inch => sizes.marks.inch,
    }
}

/// The unit in which alone the scale of the title block fits the lines, when the words of the sheet name another one, or both.
fn by_lines(sizes: &Sizes) -> Option<Unit> {
    let scale = &sizes.scale;
    match sizes.unit {
        Some(named) => {
            let read_so = scale.unit.filter(|_| scale.state == State::Agree);
            scale.other.or(read_so).filter(|unit| *unit != named)
        }
        None => {
            let one = scale.unit.filter(|_| scale.state == State::Unit)?;
            (sizes.units.len() > 1 && marks(sizes, other(one)) == 0).then_some(one)
        }
    }
}

/// The part is built all the same, in the unit that the lines prove, and each number asks (#188). When the sizes themselves have the
/// other unit at their numbers, they are what they say.
fn against_lines(sizes: &Sizes, proven: Unit, on_doubt: Doubt) -> Result<Taken, Why> {
    let its = word(proven);
    let fits = format!("its scale fits the lines only in {its}");
    let (rule, says) = match sizes.unit {
        Some(named) => (
            "its scale fits the lines only in the other unit",
            format!("the sheet says {}", word(named)),
        ),
        None => ("it names more than one unit", "the sheet names both".into()),
    };
    if on_doubt == Doubt::Stop {
        return Err(Why {
            about: format!("{}, and {fits}.", large(&says)),
            ..Why::new(rule)
        });
    }
    let unit = match sizes.scale.other {
        Some(proven) => other(proven),
        None => proven,
    };
    let taken = word(unit);
    let why = if unit == proven {
        ""
    } else {
        ", as at the sizes themselves"
    };
    let scale = sizes.scale.said.as_deref().unwrap_or_default();
    let text = format!(
        "The unit is in doubt: {says}, and the scale {scale} fits the lengths of the lines only in {its}. It was taken as {taken}{why}."
    );
    Ok(Taken {
        unit,
        from: if sizes.unit == Some(unit) {
            "drawing"
        } else {
            "default"
        },
        doubt: Some(text.clone()),
        told: Some([
            format!("Check the unit: {says}, its scale only fits {its}"),
            text,
        ]),
        line: Some(format!(
            "its unit is in doubt: {says}, and {fits}. It is taken as {taken}."
        )),
    })
}

/// `on_doubt`: what the person wants when something is missing.
pub fn taken(
    page: &Page,
    sizes: &Sizes,
    choice: Option<&Choice>,
    on_doubt: Doubt,
) -> Result<Taken, Why> {
    if let Some(unit) = sizes.foreign {
        return Err(Why::new(format!(
            "it is in {unit}, and only mm and inches are read"
        )));
    }
    if let Some(choice) = choice {
        return Ok(choice.taken());
    }
    if let Some(proven) = by_lines(sizes) {
        return against_lines(sizes, proven, on_doubt);
    }
    if let Some(unit) = sizes.unit {
        let from = match unit {
            Unit::Mm => "The mm were taken.",
            Unit::Inch => "The inches were taken.",
        };
        return Ok(Taken {
            unit,
            from: "drawing",
            doubt: None,
            told: sizes.both.as_ref().map(|b| both_row(b, unit, from)),
            line: None,
        });
    }
    if sizes.units.len() > 1 {
        return Err(refused("it names more than one unit", None));
    }
    let signs = page.unit_signs(sizes);
    let (unit, is_guess) = match signs.says() {
        Says::Likely(unit) => (unit, false),
        Says::Written(unit) if on_doubt == Doubt::Build => (unit, true),
        Says::Differ => {
            let line = "its signs for mm and for inches do not agree";
            return Err(refused(line, Some(&signs)));
        }
        Says::TooFew | Says::Written(_) => {
            let line = "it does not say whether it is in mm or in inches";
            let mut why = refused(line, Some(&signs));
            if let Some(few) = too_few(&signs) {
                why.about += &format!(" {few}");
            }
            return Err(why);
        }
    };
    let its = word(unit);
    let text = format!(
        "The drawing does not name its unit. It was taken as {its}: {}.",
        signs.of(unit).join("; ")
    );
    let row = if is_guess {
        format!("Guess: the unit is {its}, by the way its numbers are written")
    } else {
        format!("Check the unit: the drawing does not name it. It was taken as {its}")
    };
    Ok(Taken {
        unit,
        from: "default",
        doubt: Some(text.clone()),
        told: Some([row, text]),
        line: is_guess.then(|| format!("its unit is not named: it is taken as {its}.")),
    })
}
