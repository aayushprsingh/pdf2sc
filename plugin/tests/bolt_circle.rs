//! Holes on a bolt circle about the axis of a turned part (#301). The circle through their middles is no edge. All drawings are made up.
//! Provenance: original code.

mod common;

use common::sheet::{Drawing, Said, across, round};
use common::{after, asked, built, open, told};
use pdf2sc_plugin::build::bolt_circle::{AS_IT_IS_DRAWN, NOT_EVEN};
use pdf2sc_plugin::build::floors::HOW_MANY;
use pdf2sc_plugin::build::plan::{Which, plan_with};
use pdf2sc_plugin::build::unseen::ONLY_END;
use pdf2sc_plugin::file::read;
use serde_json::{Value, json};
use std::f64::consts::TAU;

const M: f64 = 210.0;
const END: [f64; 2] = [440.0, M];
const ALL: [f64; 3] = [0.3, 2.4, 4.5];
/// The radius of the bolt circle, and of a hole, in points: 2 for a mm.
const RING: f64 = 68.0;
const HOLE: f64 = 9.0;

/// A disc of 90 x 12 mm with a hub of 46 mm, 34 mm long over all, and a bore of 25 mm. `holes`: at which angles, in degrees, holes of
/// 9 mm stand on a circle of 68 mm. All is drawn, and the holes and their circle have no size yet.
fn flange(holes: &[f64]) -> Drawing {
    let mut d = Drawing::new();
    for way in [1.0, -1.0] {
        let y = |r: f64| M + way * r;
        d.solid.extend([
            [100.0, y(90.0), 124.0, y(90.0)],
            [124.0, y(46.0), 168.0, y(46.0)],
        ]);
        d.dashed.push([100.0, y(25.0), 168.0, y(25.0)]);
    }
    for (x, r) in [(100.0, 90.0), (124.0, 90.0), (168.0, 46.0)] {
        d.solid.push([x, M - r, x, M + r]);
    }
    d.arcs
        .extend([90.0, 46.0, 25.0].map(|r| [END[0], M, r, 0.0, TAU]));
    for at in holes {
        let [x, y] = middle(*at);
        d.arcs.push([x, y, HOLE, 0.0, TAU]);
        d.dashed
            .extend([y - HOLE, y + HOLE].map(|y| [100.0, y, 124.0, y]));
    }
    d.chain_arcs.push([END[0], M, RING, 0.0, TAU]);
    d.sizes.extend([
        across(34.0, 100.0, 168.0, 330.0),
        across(12.0, 100.0, 124.0, 315.0),
        round("diameter", 90.0, [90.0, M], 90.0, ALL),
        round("diameter", 46.0, [190.0, M], 46.0, ALL),
        round("diameter", 25.0, END, 25.0, ALL).words("THRU"),
    ]);
    d
}

fn middle(degrees: f64) -> [f64; 2] {
    let turn = degrees.to_radians();
    [END[0] + RING * turn.cos(), M - RING * turn.sin()]
}

/// So many holes, the first one at this angle.
fn ring(n: u32, from: f64) -> Vec<f64> {
    (0..n)
        .map(|i| from + 360.0 / f64::from(n) * f64::from(i))
        .collect()
}

fn of_holes(first: f64, n: u32) -> Said {
    round("diameter", 9.0, middle(first), HOLE, ALL).times(n)
}

/// The size of the circle, marked at three places of it.
fn of_circle(mm: f64) -> Said {
    round("diameter", mm, END, RING, ALL)
}

/// The flange with the size of its holes and that of their circle.
fn sized(n: u32, from: f64, words: &'static str, circle: Option<&'static str>) -> Drawing {
    let mut d = flange(&ring(n, from));
    d.sizes.push(of_holes(from, n).words(words));
    d.sizes.push(match circle {
        Some(words) => of_circle(68.0).words(words),
        None => of_circle(68.0),
    });
    d
}

/// The middles of the circles that are cut together.
fn cut(file: &Value) -> Vec<String> {
    let file = read(file.to_string().as_bytes()).ok().unwrap();
    let plan = plan_with(&file, Which::None).unwrap_or_else(|why| panic!("{why:?}"));
    let all = plan.steps.iter().filter(|s| s.1["center"].is_array());
    all.map(|s| s.1["center"].to_string()).collect()
}

#[test]
fn four_holes_stand_on_the_circle_that_has_a_size() {
    for words in ["BC", "B.C.", "BOLT CIRCLE"] {
        let file = sized(4, 0.0, "THRU", Some(words)).file();
        built(&file, "a turned part");
        built(&file, "(Ø9 mm) through, 4 times evenly on a circle of ");
        assert_eq!(cut(&file).len(), 4);
        // On the two middle lines nothing was taken.
        assert_eq!(after(&told(&file), "Assumed: "), "", "{words}");
    }
}

#[test]
fn the_dash_dot_circle_says_what_its_diameter_is() {
    let d = sized(4, 0.0, "THRU", None);
    built(&d.file(), "4 times evenly on a circle of ");
    // Without the line and without a word nobody knows what is that wide.
    let mut none = d.clone();
    none.chain_arcs.clear();
    asked(&none.file(), "where no outline is round");
}

#[test]
fn the_words_beside_the_holes_give_the_circle_a_size_of_its_own() {
    for words in [
        "EQ SP ON Ø68 B.C.",
        "THRU EQ SP ON Ø68 B.C.",
        "THRU EQUALLY SPACED ON A Ø68 BC",
    ] {
        let mut d = flange(&ring(6, 90.0));
        d.sizes.push(of_holes(90.0, 6).words(words));
        let file = d.file();
        built(&file, "6 times evenly on a circle of ");
        let rows = open(&file, &[]).1;
        let names: Vec<&str> = rows.iter().map(|r| r.name.as_str()).collect();
        assert_eq!(names[5..], ["hole_1_diameter", "hole_1_bolt_circle"]);
        let all = cut(&file);
        assert_eq!(all.len(), 6);
        // Each place follows from the size of the circle: 34 mm up, and 17 mm up beside it.
        assert!(all.iter().all(|c| c.contains("{6}")), "{all:?}");
        assert!(all.iter().any(|c| c.contains("deg")), "{all:?}");
        let text = told(&file);
        assert!(!text.contains(AS_IT_IS_DRAWN), "{text}");
        assert_eq!(
            text.contains("shows its walls from face to face"),
            !words.contains("THRU")
        );
    }
}

#[test]
fn what_only_the_drawing_shows_about_the_angles_is_said() {
    // No word says that six holes are evenly spaced, and none that the first one of four stands at 45 degrees.
    built(&sized(6, 90.0, "THRU", Some("BC")).file(), AS_IT_IS_DRAWN);
    for words in ["THRU", "THRU EQ SP"] {
        let file = sized(4, 45.0, words, Some("BC")).file();
        built(&file, AS_IT_IS_DRAWN);
        assert_eq!(cut(&file).len(), 4);
    }
    // The word can stand at the circle too.
    let text = told(&sized(6, 90.0, "THRU", Some("EQ SP BC")).file());
    assert!(!text.contains(AS_IT_IS_DRAWN), "{text}");
    built(
        &sized(6, 90.0, "THRU", Some("EQ SP ON B.C.")).file(),
        "6 times evenly",
    );
}

#[test]
fn holes_that_are_not_even_or_at_another_angle_are_a_question() {
    let at = |holes: &[f64]| {
        let mut d = flange(holes);
        let n = holes.len() as u32;
        d.sizes.push(of_holes(holes[0], n).words("THRU EQ SP"));
        d.sizes.push(of_circle(68.0).words("BC"));
        d.file()
    };
    asked(&at(&[0.0, 90.0, 180.0, 260.0]), NOT_EVEN);
    asked(&at(&[10.0, 100.0, 190.0, 280.0]), NOT_EVEN);
    built(&at(&[0.0, 90.0, 180.0, 270.0]), "4 times evenly");
}

#[test]
fn a_count_or_a_circle_that_does_not_fit_is_a_question() {
    let right = sized(4, 0.0, "THRU", Some("BC"));
    let mut d = right.clone();
    d.sizes[5].count = 5;
    asked(&d.file(), "");
    // Two sizes for one circle.
    let mut d = right.clone();
    d.sizes.push(of_circle(70.0).words("BC"));
    asked(&d.file(), "");
    // No size of the circle at all.
    let mut d = right.clone();
    d.sizes.pop();
    asked(&d.file(), "");
    // A word that the builder does not know.
    let mut d = right;
    d.sizes[5].words = Some("THRU EQ SP BOTH SIDES");
    asked(&d.file(), "");
}

#[test]
fn how_deep_they_are_is_said_or_shown() {
    // Not THRU: the walls that are drawn say it, and that is told.
    let shown = sized(4, 0.0, "EQ SP", Some("BC"));
    built(&shown.file(), "shows its walls from face to face");
    // The sheet has hidden lines, and none is a wall of the holes.
    let mut d = shown.clone();
    d.dashed.truncate(2);
    asked(&d.file(), "");
    // A wall that ends inside.
    let mut d = shown.clone();
    for l in &mut d.dashed[2..] {
        l[2] = 112.0;
    }
    asked(&d.file(), "");
    // No hidden line at all.
    let mut d = shown;
    d.dashed.clear();
    built(&d.file(), ONLY_END);
}

#[test]
fn between_two_flanges_it_is_a_question_until_the_walls_are_drawn() {
    // A second disc at the other end of the hub.
    let spool = |walls: bool| {
        let mut d = sized(4, 0.0, "THRU", Some("BC"));
        d.solid.retain(|l| l[0] != 168.0);
        for way in [1.0, -1.0] {
            d.solid.push([168.0, M + way * 90.0, 192.0, M + way * 90.0]);
            d.dashed[usize::from(way < 0.0)][2] = 192.0;
        }
        d.solid
            .extend([168.0, 192.0].map(|x| [x, M - 90.0, x, M + 90.0]));
        d.sizes[0] = across(46.0, 100.0, 192.0, 330.0);
        d.sizes.push(across(12.0, 168.0, 192.0, 315.0));
        if walls {
            let more = d.dashed[2..].iter().map(|l| [168.0, l[1], 192.0, l[3]]);
            let more: Vec<_> = more.collect();
            d.dashed.extend(more);
        }
        d.file()
    };
    asked(&spool(false), HOW_MANY);
    built(&spool(true), "4 times evenly on a circle of ");
}

#[test]
fn a_section_shows_the_walls_in_full_lines() {
    let mut d = sized(4, 0.0, "EQ SP", Some("BC"));
    let hidden = std::mem::take(&mut d.dashed);
    // The bore, and the two holes above and below the axis. The other two lie behind the cut or are gone with what is before it.
    let far = |l: &&[f64; 4]| (l[1] - M).abs() > 20.0;
    d.solid.extend(hidden.iter().filter(far));
    for way in [1.0, -1.0] {
        for x in [102.0, 108.0, 114.0] {
            let y = M + way * 50.0;
            d.thin.push([x, y, x + 6.0, y - 6.0]);
        }
    }
    built(&d.file(), "4 times evenly on a circle of ");
}

#[test]
fn a_file_with_its_circle_opens_again_as_it_was() {
    let mut d = flange(&ring(6, 90.0));
    d.sizes.push(of_holes(90.0, 6).words("EQ SP ON Ø68 B.C."));
    let mut file = d.file();
    let read = |file: &Value| read(file.to_string().as_bytes()).ok().unwrap();
    let all = read(&file).dimensions;
    let last = all.last().unwrap();
    assert_eq!((last.value, last.confirmed), (Some(68.0), true));
    // What nobody has looked at is not surer in its second size.
    file["dimensions"][5]["confirmed"] = json!(false);
    assert!(!read(&file).dimensions.last().unwrap().confirmed);
}
