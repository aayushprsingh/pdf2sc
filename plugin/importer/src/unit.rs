//! In which unit the part is built: the one that the person chose, the one that the drawing names, or the likely one, and then each
//! number says "?? check this:". When the way of writing numbers is the only sign, the unit is a guess, for who wants a part with
//! guesses (tried.rs). When the signs of the sheet disagree or are too few, there is no part.
//! Provenance: original code; the rules are in docs/decisions/187-unit-from-the-sheet.md. What the signs are stands in `reader/`.

use crate::mixed;
use crate::part::Why;
use crate::tried::Doubt;
use pdf2sc_plugin::measure::tidy;
use pdf2sc_reader::sizes::{Both, By, MainSign as Sign, Says, Sizes, Unit, UnitSigns};
use pdf2sc_reader::{Page, Refusal};

pub struct Taken {
    pub unit: Unit,
    /// Who said it, in the words of docs/format.md.
    pub from: &'static str,
    /// Why each number of the part has to be checked.
    pub doubt: Option<String>,
    /// The row of the report for all sizes, and the reason behind it.
    pub told: Option<[String; 2]>,
    /// One sign alone says it.
    pub is_guess: bool,
    /// Words of the sheet name it, and nothing else on the sheet asks about it.
    pub is_said: bool,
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

/// What says the unit, as the begin of a sentence that ends with the unit.
fn sign_says(sign: Sign) -> &'static str {
    match sign {
        Sign::OneNumber => "the sizes with one number say",
        Sign::Sum => "the conversion says",
        Sign::Round => "the round numbers say",
        Sign::Note => "a note says",
        Sign::Title => "the title block says",
        Sign::Brackets => "the brackets say",
        Sign::General => "the general tolerance says",
        Sign::Limits => "the tolerances at the sizes say",
        Sign::First => "the first numbers say",
    }
}

/// Why this unit was taken, and what says the other one.
fn reason(both: &Both, unit: Unit) -> String {
    let (yes, no) = (word(unit), word(other(unit)));
    let mut out = match both.by {
        Sign::First => {
            format!("Nothing says which one counts, so the first numbers were taken: the {yes}.")
        }
        by => format!("The {yes} were taken: {} {yes}.", sign_says(by)),
    };
    for sign in &both.against {
        out += &format!(" But {} {no}.", sign_says(*sign));
    }
    if both.mixed {
        out += " Some sizes are round numbers in mm only, and others in inches only.";
    }
    out
}

/// The row when something on the sheet says the other unit.
pub fn against_row(sign: Sign, unit: Unit) -> String {
    let (yes, no) = (word(unit), word(other(unit)));
    format!("Check the unit: {yes} taken, but {} {no}", sign_says(sign))
}

/// The row for a unit that the reader took by itself.
fn guessed_row(both: &Both, unit: Unit) -> [String; 2] {
    let [row, whole] = both_row(both, unit, &reason(both, unit));
    let against = both.against.first().map(|sign| against_row(*sign, unit));
    [against.unwrap_or(row), whole]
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
    let begin = "The sheet gives sizes in both units.";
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
    if plain.unit == Some(unit) || plain.foreign.is_some() {
        return None;
    }
    let (yes, no) = (word(unit), word(other(unit)));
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
            is_guess: false,
            is_said: false,
        }
    }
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
        let mut taken = choice.taken();
        taken.told = mixed::with(taken.told, &sizes.kinds, taken.unit);
        return Ok(taken);
    }
    if let Some(unit) = sizes.unit {
        let both = sizes.both.as_ref().map(|b| guessed_row(b, unit));
        return Ok(Taken {
            unit,
            from: "drawing",
            doubt: None,
            is_said: both.is_none() && sizes.by == Some(By::Words) && !sizes.kinds.is_open,
            told: mixed::with(both, &sizes.kinds, unit),
            is_guess: false,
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
        is_guess,
        is_said: false,
    })
}
