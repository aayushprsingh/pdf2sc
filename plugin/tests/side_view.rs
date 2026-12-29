//! A diameter that is marked in the side view of a turned part, or beside the view of its end, and drawn in another size than
//! its number says (#82). All drawings are made up.
//! Provenance: original code.

mod common;

use common::sheet::{Drawing, L, across, box_of, ring, round};
use common::{open, told};
use pdf2sc_plugin::part::{self, Part};
use serde_json::{Value, json};
use std::f64::consts::TAU;

const M: f64 = 210.0;
const ALL: [f64; 3] = [0.3, 2.4, 4.5];
/// Points for a mm on a sheet of 1:5.
const FIFTH: f64 = 72.0 / 25.4 / 5.0;

/// A shaft 100 long. `steps`: the number of each diameter, and how wide it is drawn; they are equally long, and each has its
/// marks at its own step.
fn shaft(by: f64, steps: &[(f64, f64)]) -> Drawing {
    let mut d = Drawing::new();
    d.sizes
        .push(across(100.0, 100.0, 100.0 + 100.0 * by, 400.0));
    let long = 100.0 / steps.len() as f64;
    for (i, (said, wide)) in steps.iter().enumerate() {
        let [x0, x1] = [i as f64, i as f64 + 1.0].map(|n| 100.0 + n * long * by);
        let r = wide / 2.0 * by;
        d.solid.extend(box_of(x0, M - r, x1, M + r));
        let middle = [(x0 + x1) / 2.0, M];
        d.sizes.push(round("diameter", *said, middle, r, ALL));
        if i > 0 {
            let y = 370.0 - 15.0 * i as f64;
            d.sizes.push(across(long * i as f64, 100.0, x0, y));
        }
    }
    d
}

/// What the panel says, and what the result says afterwards.
fn both(file: &Value) -> [String; 2] {
    let body = json!({"bbox": {"min": [0, 0, 0], "max": [100, 40, 40]}, "volume_mm3": 40000.0});
    let (kept, rows) = open(file, &[]);
    let Part::Can(plan) = &kept.part else {
        panic!("{}", told(file))
    };
    let after = part::result(&kept, plan, &rows, "Part", &body, 0).unwrap();
    [told(file), after]
}

fn says(file: &Value, words: Option<&str>) {
    let [before, after] = both(file);
    for text in [&before, &after] {
        assert_eq!(
            text.matches(" wide, and its number counts").count(),
            usize::from(words.is_some()),
            "{text}"
        );
        assert!(
            text.contains(words.unwrap_or_default()),
            "{words:?}: {text}"
        );
    }
    let alike = after.contains("each view looks like the drawing.");
    assert_eq!(alike, words.is_none(), "{after}");
}

#[test]
fn a_diameter_across_the_side_view_is_compared_with_the_edges_there() {
    for by in [5.0, FIFTH] {
        for (wide, words) in [
            (40.0, None),
            (40.4, None),
            (42.0, Some("(Ø40 mm) is drawn 42 mm wide")),
            (38.5, Some("(Ø40 mm) is drawn 38.5 mm wide")),
        ] {
            let mut file = shaft(by, &[(40.0, wide)]).file();
            says(&file, words);
            // Without a scale the longest size gives it.
            file["drawing"]["scale"] = json!(null);
            says(&file, words);
        }
    }
}

#[test]
fn each_diameter_is_compared_with_its_own_step() {
    // On a sheet of 1:5 the edges of the two are 0.57 points apart.
    says(&shaft(FIFTH, &[(40.0, 40.0), (42.0, 42.0)]).file(), None);
    let words = Some("(Ø41 mm) is drawn 40 mm wide");
    says(&shaft(FIFTH, &[(41.0, 40.0), (42.0, 42.0)]).file(), words);
}

/// Its ends are drawn as their number says, and the step between them, which has no size of its own, is not.
#[test]
fn each_step_that_goes_by_a_diameter_is_compared() {
    let mut d = shaft(FIFTH, &[(40.0, 40.0), (42.0, 42.0), (40.0, 40.0)]);
    let wide: Vec<usize> = (0..d.sizes.len())
        .filter(|i| d.sizes[*i].kind == "diameter")
        .collect();
    d.sizes.remove(wide[2]);
    d.sizes.remove(wide[1]);
    says(&d.file(), Some("(Ø40 mm) is drawn 42 mm wide"));
}

/// The right end of the shaft is 1 mm lower, less than 0.6 points on the paper, and the slanted edge is `long` mm long.
fn slanted(long: f64) -> Drawing {
    let [r, less, x] = [20.0 * FIFTH, 19.0 * FIFTH, 100.0 + 100.0 * FIFTH];
    let mut d = shaft(FIFTH, &[(40.0, 40.0)]);
    let edge = x - long * FIFTH;
    let lines: [L; 7] = [
        [100.0, M - r, edge, M - r],
        [edge, M - r, x, M - less],
        [x, M - less, x, M + less],
        [x, M + less, edge, M + r],
        [edge, M + r, 100.0, M + r],
        [100.0, M + r, 100.0, M - r],
        [edge, M - r, edge, M + r],
    ];
    d.solid = lines.to_vec();
    d.sizes.push(across(100.0 - long, 100.0, edge, 380.0));
    d
}

#[test]
fn a_small_chamfer_does_not_make_its_diameter_another_one() {
    // The shaft would be built without this one: it is a question (#78).
    let asked = told(&slanted(1.0).file());
    assert!(asked.contains("drawn too small to be built"), "{asked}");
    let mut d = slanted(30.0);
    let end = [100.0 + 100.0 * FIFTH, M];
    d.sizes
        .push(round("diameter", 38.0, end, 19.0 * FIFTH, ALL));
    says(&d.file(), None);
}

/// A shaft of Ø40 with a bore of 20 from end to end, as dashed lines and as a circle at its end.
fn tube(by: f64, wide: f64) -> Drawing {
    let mut d = shaft(by, &[(40.0, 40.0)]);
    let r = wide / 2.0 * by;
    let end = 100.0 + 100.0 * by;
    d.dashed.extend([-r, r].map(|y| [100.0, M + y, end, M + y]));
    let centre = end + 60.0 * by;
    d.arcs
        .extend([20.0 * by, r].map(|r| [centre, M, r, 0.0, TAU]));
    d.sizes
        .push(round("diameter", 20.0, [100.0 + 30.0 * by, M], r, ALL));
    d
}

#[test]
fn a_bore_is_compared_where_its_hidden_walls_are_drawn() {
    for by in [3.0, FIFTH] {
        says(&tube(by, 20.0).file(), None);
        says(&tube(by, 21.0).file(), Some("(Ø20 mm) is drawn 21 mm wide"));
    }
}

#[test]
fn a_bore_that_only_its_end_shows_is_compared_there() {
    let mut d = ring(Some("THRU"));
    says(&d.file(), None);
    d.sizes[2].value = 38.0;
    says(&d.file(), Some("(Ø38 mm) is drawn 40 mm wide"));
}

#[test]
fn a_width_in_inches_has_the_decimals_that_show_the_difference() {
    let mut d = shaft(0.72, &[(10.0, 10.35)]);
    for size in &mut d.sizes {
        size.value /= 100.0;
    }
    let mut file = d.file();
    file["drawing"]["unit"] = json!("inch");
    for size in file["dimensions"].as_array_mut().unwrap() {
        size["unit"] = json!("inch");
    }
    says(&file, Some("(Ø0.1 in) is drawn 0.1035 in wide"));
}
