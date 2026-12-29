//! Which unit a drawing names: in words, at the sizes themselves, or by two units at one size.
//! Provenance: port of `web/page/read-unit.js`, of this repository. What does not agree is no answer.

use super::Unit;
use super::join::Item;
use super::letters::{tidy, upper};
use super::pattern::patterns;
use super::phrases::places;
use super::unit_words::{can_name, is_metric};

const NAME: &str = r"(?:MM|MILLIMET(?:ER|RE)S?|INCH(?:ES)?|IN\.?)";
const FIRST: &str = r"(?:MM|MILLIMET(?:ER|RE)S?|INCH(?:ES)?|(?<=(?:DIM(?:ENSION)?S?\.?|UNITS?|LINEAR|SIZES) ?[:=(] ?|\bIN )IN\.?)";

patterns! {
    /// IN is a word of many notes too: it is a unit behind a name and a sign, UNITS: IN, or behind another IN, but not in
    /// 2 IN IN DEPTH.
    IN = new(r"(?:DIM(?:ENSION)?S?\.?|UNITS?|LINEAR|SIZES) ?[:=(] ?IN\.?\)?$|(?<!\d ?)\bIN IN\b");
    /// The second unit of a sheet that has both does not name it: INCHES [MM], or what is said of the sizes in brackets.
    SECOND = new(r"(\b{FIRST}\)?(?: AND| OR)? ?)[\[(]{NAME}[\])]");
    IN_BRACKETS = new(r"\bIN (?:BRACKETS|PARENTHES[EI]S)\b|\bBRACKETED\b|\[ ?\]|\( ?\)");
    /// Where another saying begins, also behind a dash or in brackets of its own.
    PART = new(r"[,;]|\. | [-—] |\b(?:AND|WITH|UNLESS|EXCEPT)\b|\((?=[A-Z]+ )|(?<= [A-Z]{{1,20}})\)");
}

const MM: [&str; 5] = [
    "MM",
    "MILLIMETER",
    "MILLIMETERS",
    "MILLIMETRE",
    "MILLIMETRES",
];
const INCH: [&str; 2] = ["INCH", "INCHES"];
const CM: [&str; 5] = [
    "CM",
    "CENTIMETER",
    "CENTIMETERS",
    "CENTIMETRE",
    "CENTIMETRES",
];
/// What says that a unit behind it is the one of the drawing.
const NAMES: [&str; 9] = [
    "DIMENSIONS",
    "DIMENSION",
    "DIMS",
    "DIM",
    "DIM.",
    "UNITS",
    "UNIT",
    "LINEAR",
    "SIZES",
];
/// The same in other languages. Some of these words have a second meaning, so the unit has to stand right behind them.
const NAMES_ELSEWHERE: [&str; 18] = [
    "单位",
    "單位",
    "単位",
    "단위",
    "EINHEIT",
    "EINHEITEN",
    "UNITÉ",
    "UNITÉS",
    "COTES",
    "UNIDAD",
    "UNIDADES",
    "COTAS",
    "MEDIDAS",
    "UNITÀ",
    "EENHEID",
    "ENHET",
    "ENHED",
    "JEDNOSTKA",
];

/// Do these texts say one of these words as the unit: DIMENSIONS IN INCHES, ALL MM, (MM)?
/// `may`: can the word at this place name it at all?
fn says_if(texts: &[String], words: &[&str], may: fn(&str, (usize, usize)) -> bool) -> bool {
    texts.iter().any(|text| {
        let inner = text.strip_prefix('(').unwrap_or(text);
        let inner = inner.strip_suffix(')').unwrap_or(inner);
        words.iter().any(|word| {
            inner == *word
                || places(text, word).into_iter().any(|(at, to)| {
                    let before = &text[..at];
                    let named = |name: &&str| {
                        let ends = before.match_indices(*name).map(|(i, n)| i + n.len());
                        ends.into_iter()
                            .any(|end| before[end..].chars().count() <= 40)
                    };
                    let all = ["ALL ", "IN "].iter().any(|w| {
                        let rest = before.strip_suffix(w);
                        rest.is_some_and(|r| !r.ends_with(|c: char| c.is_ascii_alphanumeric()))
                    });
                    let near = before.trim_end_matches([' ', ':', '：', '=', '(', '（', '[']);
                    let elsewhere = |name: &&str| {
                        let rest = near.strip_suffix(*name);
                        rest.is_some_and(|r| !r.ends_with(char::is_alphabetic))
                    };
                    let is_name =
                        all || NAMES.iter().any(named) || NAMES_ELSEWHERE.iter().any(elsewhere);
                    is_name && may(text, (at, to))
                })
        })
    })
}

fn says(texts: &[String], words: &[&str]) -> bool {
    says_if(texts, words, |_, _| true)
}

fn of_sheet(text: &str, at: (usize, usize)) -> bool {
    can_name(text, at, &NAMES)
}

fn has(texts: &[String], words: &[&str]) -> bool {
    let named = |t: &str, w: &str| places(t, w).into_iter().any(|at| of_sheet(t, at));
    let one = |t: &String| words.iter().any(|w| named(t, w));
    texts.iter().any(one)
}

fn first(text: &str) -> String {
    let mut out = text.to_string();
    if IN_BRACKETS.is(text) {
        let parts = PART.replaced(text, |_| "\n".into());
        let parts = parts.split('\n').filter(|part| !IN_BRACKETS.is(part));
        out = parts.collect::<Vec<_>>().join(" ");
    }
    let out = SECOND.replaced(&out, |f| f.group(1).unwrap_or_default());
    out.trim().to_string()
}

/// The units that the words of a drawing name: none, one, or both. `texts`: in capital letters.
pub fn units_of(texts: &[String]) -> Vec<Unit> {
    let texts: Vec<String> = texts.iter().map(|t| first(t)).collect();
    let mm = says_if(&texts, &MM, of_sheet) || has(&texts, &["MILLIMETERS", "MILLIMETRES"]);
    let inch = says_if(&texts, &INCH, of_sheet)
        || has(&texts, &["INCHES"])
        || texts
            .iter()
            .any(|t| IN.is(t) && has(std::slice::from_ref(t), &["IN"]));
    let both = [(mm, Unit::Mm), (inch, Unit::Inch)];
    both.into_iter().filter(|b| b.0).map(|b| b.1).collect()
}

/// The same with the stamp METRIC, which names mm.
pub fn with_metric(mut words: Vec<Unit>, texts: &[String]) -> Vec<Unit> {
    if !words.contains(&Unit::Mm) && texts.iter().any(|t| is_metric(t)) {
        words.insert(0, Unit::Mm);
    }
    words
}

/// Is it a number, perhaps with a fraction, and then one of these?
fn number_with(text: &str, ends: &[&str], more: &str) -> bool {
    ends.iter().any(|end| {
        let Some(rest) = text.strip_suffix(end) else {
            return false;
        };
        let rest = rest.strip_suffix(' ').unwrap_or(rest);
        rest.ends_with(|c: char| c.is_ascii_digit())
            && rest.chars().all(|c| c.is_ascii_digit() || more.contains(c))
    })
}

/// A unit that this library does not have, in words or at a size.
pub fn foreign_of(texts: &[String], items: &[Item]) -> Option<&'static str> {
    let at: Vec<String> = items.iter().map(|i| upper(&tidy(&i.run.text))).collect();
    let cm = |t: &String| number_with(t.trim_start_matches(['Ø', 'R', ' ']), &["CM"], ".,");
    let feet = |t: &String| {
        number_with(t, &["'"], "./ ") || number_with(t, &["FEET", "FT.", "FT"], ".,/ -")
    };
    if says(texts, &CM) || at.iter().any(cm) {
        Some("centimeters")
    } else if says(texts, &["METERS", "METRES"]) {
        Some("meters")
    } else {
        (says(texts, &["FEET", "FT"]) || at.iter().any(feet)).then_some("feet")
    }
}

/// 5'-3 1/2"
fn is_feet_and_inches(text: &str) -> bool {
    let Some((feet, inches)) = text.split_once('\'') else {
        return false;
    };
    let feet = feet.trim_end();
    let inches = inches.trim_start_matches([' ', '-']);
    let own = inches.strip_suffix('"').unwrap_or("");
    !feet.is_empty()
        && feet.bytes().all(|c| c.is_ascii_digit())
        && own.starts_with(|c: char| c.is_ascii_digit())
        && own
            .chars()
            .all(|c| c.is_ascii_digit() || " ./\u{2044}-".contains(c))
}

/// Does a word say that the number before it measures the part: 2" LONG, 1/2 X 3 DEEP?
fn measures(text: &str) -> bool {
    const WORDS: [&str; 10] = [
        "LONG", "LG", "WIDE", "HIGH", "THICK", "THK", "DEEP", "DP", "DEPTH", "DIA LONG",
    ];
    let ends_in_number = |t: &str| {
        let t = t.trim_end_matches(' ');
        let units = ["MM", "INCH", "IN.", "IN", "\""];
        let bare = units.iter().find_map(|u| t.strip_suffix(u)).unwrap_or(t);
        let bare = bare.strip_suffix(' ').unwrap_or(bare);
        bare.ends_with(|c: char| c.is_ascii_digit())
    };
    WORDS.iter().flat_map(|w| places(text, w)).any(|(at, _)| {
        let before = &text[..at];
        let cuts = before.match_indices(['X', '×', ',']).map(|(i, _)| i);
        before.ends_with(' ') && cuts.chain([at]).any(|i| ends_in_number(&before[..i]))
    })
}

/// A thread or a pipe has inches on a drawing in millimeters too.
fn is_bought(text: &str) -> bool {
    const WHOLE: [&str; 17] = [
        "NC", "NF", "NS", "PIPE", "TUBE", "THREAD", "THREADS", "THD", "THDS", "TAP", "TAPPED",
        "BOLT", "BOLTS", "SCREW", "SCREWS", "NPT", "BSP",
    ];
    text.split(|c: char| !c.is_ascii_alphanumeric()).any(|w| {
        WHOLE.contains(&w)
            || ["UN", "NPT", "BSP"]
                .iter()
                .any(|start| w.starts_with(start))
    })
}

/// How many sizes say which unit. A thread, an angle and a number among other words (1/2" PIPE) do not count.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Marks {
    pub mm: usize,
    pub inch: usize,
    pub none: usize,
}

pub fn marks_of(items: &[Item]) -> Marks {
    let mut marks = Marks::default();
    for i in items {
        let text = upper(&tidy(&i.run.text));
        let free = !i.main.loose || (measures(&text) && !is_bought(&text));
        if is_feet_and_inches(&text) {
            marks.inch += 1;
        } else if i.main.is_size() && free {
            match i.main.unit {
                Some(Unit::Mm) => marks.mm += 1,
                Some(Unit::Inch) => marks.inch += 1,
                None => marks.none += 1,
            }
        }
    }
    marks
}

/// What the unit is taken from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum By {
    Words,
    Sizes,
}

/// Words and sizes together: the unit that the drawing names, and all that it names. The sizes name one when more than half of
/// them say it, and at least four times as many as say the other one.
pub fn named(words: &[Unit], marks: Marks) -> (Option<(Unit, By)>, Vec<Unit>) {
    let (most, n, other) = if marks.mm > marks.inch {
        (Unit::Mm, marks.mm, marks.inch)
    } else {
        (Unit::Inch, marks.inch, marks.mm)
    };
    let sizes = (n > marks.none + other && n >= 4 * other).then_some(most);
    let unit = match words {
        [one] if sizes.is_none_or(|s| s == *one) => Some((*one, By::Words)),
        [_] => None,
        _ => sizes.map(|s| (s, By::Sizes)),
    };
    let all = match unit {
        Some((one, _)) => vec![one],
        None if !words.is_empty() || (marks.mm > 0 && marks.inch > 0) => {
            vec![Unit::Mm, Unit::Inch]
        }
        None => Vec::new(),
    };
    (unit, all)
}

#[cfg(test)]
mod tests {
    use super::{Unit, units_of, upper};

    fn named(text: &str) -> Vec<Unit> {
        units_of(&[upper(text)])
    }

    #[test]
    fn a_unit_is_named_in_other_languages_too() {
        for text in [
            "Sheet 7 | 单位 mm | 2026",
            "単位：mm",
            "Einheit: mm",
            "Cotes (mm)",
            "Cotas mm",
        ] {
            assert_eq!(named(text), [Unit::Mm], "{text}");
        }
        assert_eq!(named("Einheiten: inch"), [Unit::Inch]);
    }

    /// An office, a number of pieces, one size: the unit of something else.
    #[test]
    fn another_meaning_of_these_words_names_no_unit() {
        for text in [
            "设计单位 XY | 板厚 3 mm",
            "单位 件 | 112 mm",
            "Einheit 4, Rohr 20 mm",
            "主单位mm",
        ] {
            assert_eq!(named(text), [], "{text}");
        }
    }
}
