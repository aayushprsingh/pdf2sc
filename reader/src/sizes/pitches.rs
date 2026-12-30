//! Threads that cannot be as they are written, where whole.rs does not judge them: M12 X 2 has more than the coarse pitch, and
//! no size has 1/2-10 UNC. The doubts are those of whole.rs.
//! Provenance: original code (#311). The coarse threads are those of `plugin/src/build/thread_table.rs`, of this repository, with
//! their public sources there. That no pitch of a metric thread is more than a quarter of its diameter: threads.rs.

use super::odd::Odd;
use super::pattern::patterns;
use super::value::plain;

/// The coarse pitch of a metric thread: no usual one is larger.
const COARSE: [(f64, f64); 12] = [
    (1.6, 0.35),
    (2.0, 0.4),
    (2.5, 0.45),
    (3.0, 0.5),
    (4.0, 0.7),
    (5.0, 0.8),
    (6.0, 1.0),
    (7.0, 1.0),
    (8.0, 1.25),
    (10.0, 1.5),
    (12.0, 1.75),
    (14.0, 2.0),
];
/// The least threads for an inch that a size has.
const LEAST: [(&str, u32); 17] = [
    ("0", 80),
    ("2", 56),
    ("4", 40),
    ("5", 40),
    ("6", 32),
    ("8", 32),
    ("10", 24),
    ("12", 24),
    ("1/4", 20),
    ("5/16", 18),
    ("3/8", 16),
    ("7/16", 14),
    ("1/2", 13),
    ("9/16", 12),
    ("5/8", 11),
    ("3/4", 10),
    ("7/8", 9),
];
/// No size of that table has one of these numbers of threads for an inch.
const NEVER: [u32; 7] = [15, 17, 19, 21, 22, 23, 25];

patterns! {
    METRIC = new(r"^M ?(\d+(?:[.,]\d+)?) ?[X×-] ?(\d+(?:[.,]\d+)?)(?![\d.,/]| ?(?:DEEP|DP\b|DEPTH|TIEF|LG\b|LONG|HOLES?|PLACES?|PLCS?|[A-HX×]))");
    INCH = new(r"^#?(\d+/\d+|\d+) ?- ?(\d+)(?![\d.,/])");
    /// These have other pitches.
    OTHER = new(r"NPT|NPS|BSP|PIPE|ACME|UNS|NS\b|BUTT");
}

/// `rest`: a thread without its count and without the words before it, in capital letters.
pub fn pitch(rest: &str) -> Option<Odd> {
    if let Some(m) = METRIC.find(rest) {
        let (wide, pitch) = (plain(&m.group(1)?)?, plain(&m.group(2)?)?);
        let coarse = COARSE.iter().find(|c| c.0 == wide);
        let most = coarse.map_or(wide / 4.0, |c| c.1);
        return (pitch > most).then_some(Odd::NoPitch);
    }
    let m = INCH.find(rest).filter(|_| !OTHER.is(rest))?;
    let (wide, own) = (m.group(1)?, m.group(2)?);
    let least = LEAST.iter().find(|l| l.0 == wide)?.1;
    let threads: u32 = own.parse().ok()?;
    (threads < least || NEVER.contains(&threads)).then_some(Odd::NoUsualPair)
}

#[cfg(test)]
mod tests {
    use super::pitch;

    #[test]
    fn no_thread_has_a_pitch_larger_than_the_coarse_one() {
        let odd = [
            "M6 X 12",
            "M12 X 45",
            "M6X20",
            "M20X5.5",
            "1/4-19",
            "1/2-10 UNC",
        ];
        for text in odd {
            assert!(pitch(text).is_some(), "{text}");
        }
        for text in [
            "M6X1",
            "M8-1.25",
            "M6 X 12 DEEP",
            "M20X2.5",
            "M6-6H",
            "1/4-20",
            "1/4-32",
            "3/8-24 UNF",
            "1/4-18 NPT",
            "1/2-10 ACME",
            "1-8",
            "10-32",
            "M8X1.25X20",
        ] {
            assert!(pitch(text).is_none(), "{text}");
        }
    }
}
