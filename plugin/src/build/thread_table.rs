//! The threads that the builder knows: the tap drills, and how far a thread goes.
//! Provenance: original code. The tap drills are those for 75 % of the thread in two public charts, read 2026-12-27:
//! "Drill and Tap Chart", University of Pennsylvania, https://medesign.seas.upenn.edu/index.php/Guides.TapDrillChart
//! and "Tap & Drill Chart", LittleMachineShop.com, pages 1 and 2,
//! https://web.mae.ufl.edu/designlab/Lab%20Assignments/EML2322L%20Tap%20Drill%20Chart.pdf (it also gives the major
//! diameters). The metric threads and the inch ones as far as 1/2-20 stand in both, with one drill.
//! The inch threads behind these have theirs by "Screw Threads and Tap-Drill Sizes", Commercial Standard CS24-43, National Bureau of
//! Standards, 1943, https://nvlpubs.nist.gov/nistpubs/Legacy/CS/cs24-43.pdf, read 2026-12-29: tables 122 (pages 43 and 44, coarse)
//! and 123 (pages 45 and 46, fine). It is the drill that the standard and the second chart both have, or the only one that the
//! standard has: 9/16-18, 5/8-18 and 3/4-10. Of 10-24 the first chart has #25 and the second #22, and only #25 lies between the
//! least and the greatest minor diameter of the standard, .1449 and .1559 in.
//! That M8 alone has the coarse pitch, which pitch that is, and that 6H is a nut and 6g a screw:
//! https://en.wikipedia.org/wiki/ISO_metric_screw_thread, read 2026-12-27. The core of a thread, 1.082532 pitches less than
//! its outside: the same page, and https://en.wikipedia.org/wiki/Unified_Thread_Standard, which also has the outside of a
//! numbered size, 0.060 in and 0.013 in more for each number. Read 2026-12-27.

/// Size, threads for an inch, major diameter and tap drill in inches.
pub const INCH: [(&str, &str, f64, &str); 33] = [
    ("0", "80", 0.060, ".0469"),
    ("2", "56", 0.086, ".0700"),
    ("2", "64", 0.086, ".0700"),
    ("4", "40", 0.112, ".0890"),
    ("4", "48", 0.112, ".0935"),
    ("6", "32", 0.138, ".1065"),
    ("6", "40", 0.138, ".1130"),
    ("8", "32", 0.164, ".1360"),
    ("8", "36", 0.164, ".1360"),
    ("10", "32", 0.190, ".1590"),
    ("12", "24", 0.216, ".1770"),
    ("12", "28", 0.216, ".1820"),
    ("1/4", "20", 0.250, ".2010"),
    ("1/4", "28", 0.250, ".2130"),
    ("5/16", "18", 0.3125, ".2570"),
    ("5/16", "24", 0.3125, ".2720"),
    ("3/8", "16", 0.375, ".3125"),
    ("3/8", "24", 0.375, ".3320"),
    ("1/2", "13", 0.500, ".4219"),
    ("1/2", "20", 0.500, ".4531"),
    ("5", "40", 0.125, ".1015"),
    ("5", "44", 0.125, ".1040"),
    ("10", "24", 0.190, ".1495"),
    ("7/16", "14", 0.4375, ".3680"),
    ("7/16", "20", 0.4375, ".3906"),
    ("9/16", "12", 0.5625, ".4844"),
    ("9/16", "18", 0.5625, ".5062"),
    ("5/8", "11", 0.625, ".5312"),
    ("5/8", "18", 0.625, ".5709"),
    ("3/4", "10", 0.750, ".6496"),
    ("3/4", "16", 0.750, ".6875"),
    ("7/8", "9", 0.875, ".7656"),
    ("1", "8", 1.000, ".8750"),
];
/// Nominal diameter, pitch, whether it is the coarse one, and tap drill, in mm.
pub const METRIC: [(f64, f64, bool, &str); 18] = [
    (1.6, 0.35, true, "1.25"),
    (2.0, 0.4, true, "1.60"),
    (2.5, 0.45, true, "2.05"),
    (3.0, 0.5, true, "2.50"),
    (4.0, 0.7, true, "3.30"),
    (5.0, 0.8, true, "4.20"),
    (6.0, 1.0, true, "5.00"),
    (6.0, 0.75, false, "5.25"),
    (7.0, 1.0, true, "6.00"),
    (7.0, 0.75, false, "6.25"),
    (8.0, 1.25, true, "6.80"),
    (8.0, 1.0, false, "7.00"),
    (10.0, 1.5, true, "8.50"),
    (10.0, 1.25, false, "8.80"),
    (12.0, 1.75, true, "10.30"),
    (12.0, 1.5, false, "10.50"),
    (14.0, 2.0, true, "12.10"),
    (14.0, 1.5, false, "12.50"),
];

/// No thread of these tables goes deeper than to this share of its outside. So far the hole of a thread is looked for whose pitch the
/// drawing does not say and that is not in the table.
pub const DEEPEST: f64 = 0.75;

/// The core of a thread from its outside and its pitch.
pub fn core(major: f64, pitch: f64) -> f64 {
    major - 1.082532 * pitch
}

/// The outside of an inch thread in inches: `4` is a number, `1/4` and `.25` are inches.
pub fn outside(size: &str) -> Option<f64> {
    if let Some((a, b)) = size.split_once('/') {
        let (a, b) = (a.parse::<f64>().ok()?, b.parse::<f64>().ok()?);
        return (b > 0.0).then(|| a / b);
    }
    let n = size.parse::<f64>().ok()?;
    let inches = size.contains('.');
    Some(if inches { n } else { 0.060 + 0.013 * n })
}

/// Whether a thread with this core and this outside can be cut into a hole of this size.
pub fn between(core: f64, major: f64, drill: f64) -> bool {
    core <= drill && drill < major
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::number::decimal_of;

    #[test]
    fn every_drill_is_a_number_between_the_core_and_the_outside() {
        for (size, threads, major, drill) in INCH {
            // 1 is one inch in the table, and a number to `outside`.
            let inches = if size == "1" { "1." } else { size };
            assert!((outside(inches).unwrap() - major).abs() < 1e-9, "{size}");
            let (drill, threads) = (decimal_of(drill).unwrap(), decimal_of(threads).unwrap());
            let core = core(major, 1.0 / threads);
            assert!(between(core, major, drill), "{size}-{threads}");
            assert!(core > DEEPEST * major, "{size}-{threads}");
        }
        for (major, pitch, _, drill) in METRIC {
            let drill = decimal_of(drill).unwrap();
            let core = core(major, pitch);
            assert!(between(core, major, drill), "M{major}x{pitch}");
            assert!(core > DEEPEST * major, "M{major}x{pitch}");
        }
    }
}
