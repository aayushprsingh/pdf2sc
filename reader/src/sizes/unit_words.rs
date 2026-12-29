//! Is the word of a unit in a note the unit of the sheet, or that of something else: 0.005 MILLIMETERS, POUND-INCHES, FILM THICKNESS
//! IN MM? And the stamp METRIC.
//! Provenance: original code; the rules are in docs/decisions/301-three-silent.md.

use super::phrases::places;

/// What has a unit of its own on a drawing, and is no size of the part.
const OTHERS: [&str; 46] = [
    "PLATING",
    "PLATED",
    "COATING",
    "COATINGS",
    "COATED",
    "COAT",
    "FILM",
    "LAYER",
    "PAINT",
    "PAINTED",
    "ANODIZE",
    "ANODIZED",
    "ANODIZING",
    "ANODISED",
    "ANODISING",
    "GALVANIZING",
    "TORQUE",
    "TORQUES",
    "TIGHTEN",
    "TIGHTENING",
    "PRESSURE",
    "ROUGHNESS",
    "FINISH",
    "PIPE",
    "PIPES",
    "PIPING",
    "TUBE",
    "TUBES",
    "TUBING",
    "HOSE",
    "HOSES",
    "WIRE",
    "WIRES",
    "CABLE",
    "CABLES",
    "THREAD",
    "THREADS",
    "SCREW",
    "SCREWS",
    "BOLT",
    "BOLTS",
    "NUT",
    "NUTS",
    "DRILL",
    "DRILLS",
    "FASTENERS",
];
/// Before one of these it only says when a size counts: DIMENSIONS AFTER PLATING ARE IN MM.
const WHEN: [&str; 9] = [
    "AFTER",
    "BEFORE",
    "PRIOR TO",
    "INCLUDING",
    "INCLUDE",
    "EXCLUDING",
    "EXCLUDE",
    "WITH",
    "WITHOUT",
];
/// Between such a thing and SIZES these words leave the sizes its own: PIPE OUTER SIZES.
const ITS: [&str; 10] = [
    "THICKNESS",
    "WALL",
    "OUTER",
    "INNER",
    "OUTSIDE",
    "INSIDE",
    "NOMINAL",
    "OD",
    "ID",
    "OF",
];
/// Behind a unit these make a torque of it: INCH-POUNDS.
const FORCES: [&str; 8] = [
    "LB", "LBS", "LBF", "POUND", "POUNDS", "OZ", "OUNCE", "OUNCES",
];

/// 25 MM, but not the scale before the unit: 1:2 MM.
fn is_amount(before: &str) -> bool {
    let near = before.trim_end();
    let number = near.rsplit(' ').next().unwrap_or(near);
    near.ends_with(|c: char| c.is_ascii_digit()) && !number.contains(':')
}

/// POUND-INCHES, but not UNITS-MM.
fn is_second_half(before: &str, names: &[&str]) -> bool {
    before.strip_suffix('-').is_some_and(|first| {
        first.ends_with(|c: char| c.is_ascii_alphanumeric())
            && !names.iter().any(|name| first.ends_with(name))
    })
}

fn is_force(after: &str) -> bool {
    let next = after.strip_prefix(['-', ' ']).unwrap_or(after);
    let word = next.split(|c: char| !c.is_ascii_alphanumeric()).next();
    word.is_some_and(|w| FORCES.contains(&w))
}

/// Does its sentence speak of a film, a pipe and the like, and not of the sizes after that?
fn is_of_another(before: &str, names: &[&str]) -> bool {
    let begins = [". ", "; ", "| "].iter().filter_map(|end| {
        let at = before.rfind(end)?;
        Some(at + end.len())
    });
    let own = &before[begins.max().unwrap_or(0)..];
    let all = OTHERS.iter().flat_map(|word| places(own, word));
    let all = all.filter(|(from, _)| {
        let said = own[..*from].trim_end();
        !WHEN.iter().any(|w| {
            let ends = said.len().checked_sub(w.len());
            ends.is_some_and(|at| places(said, w).iter().any(|p| p.0 == at))
        })
    });
    let Some(end) = all.map(|(_, to)| to).max() else {
        return false;
    };
    let rest = &own[end..];
    let is_new = |from: usize| {
        let between = rest[..from].trim();
        !between.split(' ').all(|w| w.is_empty() || ITS.contains(&w))
    };
    !names
        .iter()
        .any(|name| places(rest, name).iter().any(|p| is_new(p.0)))
}

/// Can the word at this place name the unit of the sheet? `text`: in capital letters; `names`: what is said of the sizes of a sheet.
pub fn can_name(text: &str, (from, to): (usize, usize), names: &[&str]) -> bool {
    let before = &text[..from];
    !is_amount(before)
        && !is_second_half(before, names)
        && !is_force(&text[to..])
        && !is_of_another(before, names)
}

/// The stamp or the note METRIC, also with a number before it, and no other word: ISO METRIC THREAD is about the thread.
pub fn is_metric(text: &str) -> bool {
    let is_number = |c: char| c.is_ascii_digit();
    let rest = text.trim_start_matches(is_number);
    let text = match rest.len() < text.len() {
        true => rest.strip_prefix(['.', ')']).unwrap_or(text),
        false => text,
    };
    text.trim_matches(|c: char| !c.is_alphanumeric()) == "METRIC"
}

#[cfg(test)]
mod tests {
    use super::super::Unit;
    use super::super::unit::units_of;
    use super::is_metric;

    fn named(text: &str) -> Vec<Unit> {
        units_of(&[text.to_string()])
    }

    #[test]
    fn a_unit_of_something_else_names_none() {
        for text in [
            "2. PLATING THICKNESS 0.005 MILLIMETERS MINIMUM.",
            "2. FILM THICKNESS IN MM: 0.02 TO 0.05.",
            "PLATING THICKNESS IN MILLIMETERS",
            "2. TIGHTEN SCREWS TO 25 POUND-INCHES.",
            "TORQUE IN INCH-POUNDS",
            "ALL VALUES IN INCH LBS",
            "2. PIPE SIZES IN INCHES.",
            "ALL PIPE OUTER SIZES ARE IN INCHES",
            "THREAD SIZES: IN",
            "DIMENSIONS \u{b1}0.1 MM",
            "CUT 2 INCHES FROM THE END",
            "DIMENSIONS SEE SHEET 2. COATING IN MILLIMETERS",
        ] {
            assert_eq!(named(text), [], "{text}");
        }
    }

    #[test]
    fn the_unit_of_the_sheet_is_still_named() {
        for text in [
            "DIMENSIONS ARE IN MILLIMETERS",
            "MILLIMETERS",
            "UNITS-MM",
            "DIMENSIONS - MM",
            "SCALE 1:1 MILLIMETERS",
            "DIMENSIONS AFTER PLATING ARE IN MM",
            "DIMENSIONS APPLY PRIOR TO PLATING AND ARE IN MILLIMETERS",
            "THREADS AND DIMENSIONS IN MM",
            "FINISH 125 DIMENSIONS ARE IN MILLIMETERS",
            "DIMENSIONS IN MM. PLATING 0.005 THICK",
            "PAINT BLACK. ALL DIMENSIONS IN MM",
        ] {
            assert_eq!(named(text), [Unit::Mm], "{text}");
        }
        assert_eq!(named("DIMENSIONS IN INCHES PER ASME Y14.5"), [Unit::Inch]);
        assert_eq!(named("SIZES: IN"), [Unit::Inch]);
    }

    #[test]
    fn metric_is_a_word_of_its_own() {
        for text in ["METRIC", "(METRIC)", "METRIC.", "3. METRIC", "* METRIC *"] {
            assert!(is_metric(text), "{text}");
        }
        for text in [
            "ISO METRIC THREAD",
            "METRIC THREADS",
            "NON-METRIC",
            "3 METRIC",
            "METRICS",
        ] {
            assert!(!is_metric(text), "{text}");
        }
    }
}
