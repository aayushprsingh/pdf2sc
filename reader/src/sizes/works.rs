//! Texts whose number is no size: a finish, a hardness, a heat treatment, a hard skin or a coat, a torque, a weight. The words or the
//! unit say so, never a line. A text that also has the sign of a size, or a number of its own in front, is none of them: it stays
//! with the sizes, so that no size gets lost.
//! Provenance: original code (#311); how such texts are written: the sources of `tests/meaning/rows/std-surface.txt` and
//! `std-stock.txt`, named in `tests/meaning/README.md`.

use super::areas::Why;
use super::letters::{tidy, upper};
use super::pattern::{Pattern, patterns};
use super::run::Run;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Work {
    Finish,
    Hardness,
    Heat,
    /// How deep a skin is hard, or how thick a coat is.
    Skin,
    /// Also a force or a pressure.
    Torque,
    Weight,
}

impl Work {
    pub fn said(self) -> &'static str {
        match self {
            Self::Finish => "finish",
            Self::Hardness => "hardness",
            Self::Heat => "heat treatment",
            Self::Skin => "hard skin or coat",
            Self::Torque => "torque, force or pressure",
            Self::Weight => "weight",
        }
    }
}

const N: &str = r"(?:\d*[.,/]?\d+)";
/// One value, or from one to another, or one with its limits.
const RANGE: &str = r"(?:\d*[.,/]?\d+(?: ?(?:-|/|±|\+|TO) ?\d*[.,]?\d+)*(?: ?/ ?0)?)";
/// The letter for a millionth, as each of its signs.
const MICRO: &str = r"[µμΜ]";

patterns! {
    /// What says that a size stands in the text.
    SIZED = new(r"[Ø□⌴⌵↧]|\bDIA|\bRAD\b|\bRADIUS|(?<![A-Z])R ?[.,]?\d|\b[OI]\.?D\b|\bTHRU|\bHOLES?\b|(?<![A-Z\d])M\d|\d ?- ?\d+ ?(?:UN|N[CF]\b)|\bCHAM|\bC'?(?:BORE|SINK|SK)\b|\b(?:DRILL|REAM|BORE|GRIND|TURN|MILL|KEYWAY|SLOT|LONG|LG|WIDE)\b.*\d|\b(?:BEFORE|AFTER)\b|°(?! ?[FC](?![A-Z']))");
    /// A number that belongs to no word behind it: 40 √ Ra 1.6 can be a size and its finish.
    OWN_NUMBER = new(r"^{RANGE} (?:√|[A-Z]+ ?=? ?[\d.,]+)");
    /// Rp 1/2 is a pipe thread.
    ROUGH = new(r"^(?:[UL] )?(?:√ ?)?(?:(?:FINISH|ROUGHNESS)[ :]+)?R(?:[AZTQ]|MAX|P(?! ?\d+/)) ?=? ?[.,]?\d");
    ROUGH_BEHIND = new(r"^{RANGE} ?(?:{MICRO} ?(?:IN|M)\.? )?(?:R[AZPTQ]|RMS|AA|CLA|MICRO ?INCH(?:ES)?|{MICRO} ?IN)\b(?! ?=? ?[.,]?\d)");
    /// The sign with more than a bare number behind it. `√ 40` alone can be a size beside a sign that nobody has read: it stays a size and asks.
    ROUGH_SIGN = new(r"^√(?! ?[\d.,]+$)");
    ROUGH_WAY = new(r"^-?{RANGE} ?/ ?R[AZ] ?\d");
    ROUGH_WORDS = new(r"^(?:MACHINE |SURFACE |MAX |ALL )*(?:FINISH|ROUGHNESS|TEXTURE|SURFACES|CLA|F\.?A\.?O\.?):? (?:MAX )?\d{{1,3}}(?![\d.,/]| ?(?:PLACES|PLCS|SIDES|MM\b))");
    ROUGH_OVER = new(r"^\d{{1,3}} (?:FINISH|ALL OVER)\b");
    HARD = new(r"^(?:(?:HARDEN|TEMPER|HARDNESS)[A-Z]*(?: TO)?:? )?(?:HR ?[ABC]\b ?|HR[ABC]|HBW?|HV|BHN|SHORE [AD]|(?:ROCKWELL|BRINELL|VICKERS)(?: [ABC])?) ?\d");
    /// Rc 1/2 is a pipe thread: a hardness has two digits.
    HARD_SHORT = new(r"^(?:(?:HARDEN|TEMPER|HARDNESS)[A-Z]*(?: TO)?:? )?R ?[BC] ?\d\d(?![\d.,])(?! \d/)");
    /// Not 40 HRC 60, which can be a size and its hardness; 700 HV 10 has its load behind it.
    HARD_BEHIND = new(r"^(?:(?:HARDEN|TEMPER|HARDNESS)[A-Z]*(?: TO)?:? )?{RANGE} ?(?:(?:HR ?[ABC]|R[BC]|HBW?|BHN|DUROMETER|ROCKWELL|BRINELL|VICKERS)\b(?! ?\d)|SHORE\b|HV\b(?! ?\d{{3}}))");
    HARD_WORD = new(r"^HARDNESS:? \d");
    SKIN = new(r"^(?:CASE\b|EHT\b|CHD\b|CARBURI[SZ]E|NITRID|(?:HARD )?ANODI[SZ]E|POWDER COAT|INDUCTION HARDEN|HARDEN\b.*\d ?(?:DEEP|DP)\b|FE ?/ ?[A-Z]{{2}} \d|PAINT RAL).*\d");
    SKIN_BEHIND = new(r"^{RANGE}(?: MIN| MAX)? ?CASE(?: DEPTH)?\.?$");
    /// Of a plate that is bought, the thickness is no thousandth: CHROME PLATE .0002, but COPPER PLATE 1/4.
    COAT = new(r"\b(?:CHROME|NICKEL|ZINC|CADMIUM|SILVER|GOLD|COPPER|PLATED?|PLATING|COAT(?:ED|ING)?|ANODI[SZ]ED?)\b");
    THIN = new(r"(?<![\d.])0?\.00\d|\d ?(?:{MICRO} ?M|MICRONS?)\b");
    HEAT = new(r"^(?:STRESS RELIE|HEAT TREAT|TEMPER|ANNEAL|QUENCH|NORMALI[SZ]E|AGE\b|CURE\b).*\d|^\d{{3,4}} ?° ?[FC]$");
    TORQUE = new(r"^(?:(?:TORQUE|TIGHTEN|MA|PRESS|PRELOAD|TEST)\b[A-Z ]*[:=]? ?)?{RANGE} ?(?:N ?[·.*-]? ?M|(?:FT|IN)\.?[ -]?(?:LBS?|OZ)[.F]?|KN|LBF|PSI|MPA|KPA|BAR)\.?$");
    TORQUE_WORD = new(r"^TORQUE\b.*\d");
    WEIGHT = new(r"^(?:(?:EST|APPROX|NET|TOTAL|FINISHED)\.? )?(?:WEIGHT|GEWICHT)\b[^\d]*{N}|^(?:EST|APPROX|NET|TOTAL)\.? WT\.?:? {N}|^DENSITY:? {N}");
    WEIGHT_UNIT = new(r"^(?:(?:WT|MASS|MASSE|WEIGHS)\.?[:=]? ?)?{N} ?(?:KGS?|KILOGRAMS?|LBS?|POUNDS?|GRAMS?|OZ)\.?$");
    /// 16 G can be a gauge.
    GRAMS = new(r"^{N} ?g$");
}

/// What kind of such a text it is. None: it can be a size, or it has no number.
pub fn work_of(text: &str) -> Option<Work> {
    let own = tidy(text);
    let up = upper(&own);
    if !up.contains(|c: char| c.is_ascii_digit()) || SIZED.is(&up) {
        return None;
    }
    // From the clearest to the widest: CASE HARDEN .030 DEEP TO 58 HRC speaks of a skin first.
    let any = |all: &[&Pattern]| all.iter().any(|p| p.is(&up));
    if any(&[&TORQUE, &TORQUE_WORD]) {
        return Some(Work::Torque);
    }
    if any(&[&WEIGHT, &WEIGHT_UNIT]) || GRAMS.is(&own) {
        return Some(Work::Weight);
    }
    if any(&[&SKIN, &SKIN_BEHIND]) || (COAT.is(&up) && THIN.is(&up)) {
        return Some(Work::Skin);
    }
    if any(&[&HARD, &HARD_SHORT, &HARD_BEHIND, &HARD_WORD]) {
        return Some(Work::Hardness);
    }
    if HEAT.is(&up) {
        return Some(Work::Heat);
    }
    if any(&[&ROUGH_BEHIND, &ROUGH_WAY, &ROUGH_OVER]) {
        return Some(Work::Finish);
    }
    let rough = any(&[&ROUGH, &ROUGH_SIGN, &ROUGH_WORDS]);
    (rough && !OWN_NUMBER.is(&up)).then_some(Work::Finish)
}

/// Before any size is read: such a text goes to no size, no line and no leader. What stands in the title block or in a table keeps
/// its place.
pub fn set_aside(runs: &[Run], others: &mut [Option<Why>]) {
    for (r, why) in runs.iter().zip(others) {
        if matches!(why, None | Some(Why::Note | Why::Strange | Why::Finish))
            && let Some(work) = work_of(&r.text)
        {
            *why = Some(Why::Work(work));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Work, work_of};

    #[test]
    fn the_words_or_the_unit_say_the_kind() {
        for (kind, all) in [
            (
                Work::Finish,
                "Ra 3.2|Ra6.3|3.2 Ra|125 RMS|√ N6|√63 ALL OVER|32 µin|FINISH 125|125 ALL OVER|0.8/Ra 1.6|U Ra 3.2|Rmax 4",
            ),
            (
                Work::Hardness,
                "58-62 HRC|HRC 60|RC 45-50|52±2 HRC|HB 250|700 HV 10|70 SHORE A|HARDEN TO RC 58|ROCKWELL C 58-60",
            ),
            (
                Work::Skin,
                "CASE DEPTH .030|CASE HARDEN .030 DEEP TO 58-62 HRC|.030 CASE|ZINC 8 µm|0.0002 THK CHROME|CHROME PLATE .0002-.0004|Eht 0,8+0,4",
            ),
            (Work::Heat, "STRESS RELIEVE AT 1100° F|ANNEAL 650 °C"),
            (
                Work::Torque,
                "TORQUE 25 FT-LBS|12 Nm|12 N·m|80 IN. LB.|TORQUE TO 12 ±2 N·m|TEST AT 150 PSI",
            ),
            (
                Work::Weight,
                "WEIGHT: 2.5 LBS|1.25 KG|GEWICHT 1,25 kg|350 g|MASS 1.8 kg|APPROX. WT. 3.75",
            ),
        ] {
            for text in all.split('|') {
                assert_eq!(work_of(text), Some(kind), "{text}");
            }
        }
    }

    /// Each of these is a size, or can be one.
    #[test]
    fn what_looks_alike_stays_with_the_sizes() {
        let all = "R3.2|RAD 3.2|3.2 R|125|Ø24 N7|.030 DEEP|.040 THK|Rc 1/2|Rp 1/2|52 ±2|80 IN|3.75 LG|40 Ra 3.2|40 HRC 60|40 HB 250|40 √ Ra 1.6|\
            Ø24 H8 √ Ra 0.8|Ø.750 AFTER PLATING|.750 AFTER PLATING|1/4 PLATE|COPPER PLATE 1/4|.065 WT|16 G|FINISH .500|\
            FINISH 2 PLACES|MASS 12|GRIND .500 TO 60 HRC|45° C'SINK|45° C|12 M|R 60|M6|C48|.500 CASE HARDEN .03|N7|√ 63|√ 40";
        for text in all.split('|') {
            assert_eq!(work_of(text.trim()), None, "{text}");
        }
    }
}
