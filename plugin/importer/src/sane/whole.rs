//! 3 x 33 = 100 (#301), as far as the solid: built by its total with a mark at each size of the chain, on a large sheet and a small one,
//! and a question as soon as one of them is misread or drawn longer. Provenance: original code.

use super::built;
use super::sheets::{smaller, stairs_of};
use crate::edges::Skin;
use crate::part::Built;
use crate::rows::assumed;

/// Three steps, each with its height, then the depth.
const TOTAL: usize = 7;
const CHAIN: [usize; 4] = [0, 2, 4, TOTAL];
const THIRD: f64 = 100.0 / 3.0;

/// `by`: how much smaller than 3 points for a mm.
fn made(wide: [f64; 3], lines: [f64; 3], total: f64, by: f64) -> Result<Built, String> {
    let mut file = stairs_of(wide, lines, Some(total)).file();
    for size in file["dimensions"].as_array_mut().expect("sizes") {
        size["confirmed"] = true.into();
    }
    smaller(&mut file, by);
    built(&file, None).map_err(|why| format!("{}: {}", why.rule, why.about))
}

#[test]
fn three_times_33_is_built_as_100_with_a_mark_at_each() {
    for by in [1.0, 0.25] {
        let made = made([33.0; 3], [THIRD; 3], 100.0, by).unwrap_or_else(|w| panic!("{by}: {w}"));
        let asked: Vec<usize> = made.params.asked.keys().copied().collect();
        assert_eq!(asked, CHAIN, "{by}: {:?}", made.params.asked);
        let mut rows = made.assumed.iter().filter_map(|a| assumed(a, &made.params));
        let says = "Assumed: the part goes by 100 mm, and the others share what lacks";
        assert!(rows.any(|r| r == says), "{:?}", made.assumed);
        let [low, high] = Skin::new(&made.solid).ends().expect("its ends");
        let is_so_long = (0..3).any(|k| (high[k] - low[k] - 100.0).abs() < 1e-6);
        assert!(is_so_long, "{low:?} {high:?}");
    }
}

#[test]
fn what_the_lines_contradict_is_a_question() {
    for by in [1.0, 0.25] {
        for (wide, lines, total) in [
            ([33.0; 3], [31.0, 31.0, 38.0], 100.0),
            ([33.0; 3], [34.0; 3], 102.0),
            ([33.0, 38.0, 33.0], [THIRD; 3], 100.0),
        ] {
            let why = made(wide, lines, total, by).err();
            let why = why.unwrap_or_else(|| panic!("{by}: {wide:?} on {lines:?} is built"));
            assert!(why.contains("add up"), "{why}");
        }
    }
}

/// 38 for 33, where the others share nothing: the misread one is the one that is named.
#[test]
fn a_misread_digit_is_named() {
    let why = made([33.0, 38.0, 33.0], [33.0; 3], 99.0, 1.0).err();
    let why = why.expect("no part");
    assert!(why.contains("38 mm does not fit"), "{why}");
}
