//! A turned part that the drawing shows standing, from the sizes to the design (#188). The sheet is made up. Original code.

use crate::answers_tests::common::post::{
    ABOVE, AT, shaft_with_end, standing, with_signs, without_signs,
};
use crate::answers_tests::common::sheet::Drawing;
use crate::compare::compare;
use crate::features::written;
use crate::part::{Built, Why};
use crate::points::ROW;
use crate::rows::assumed;
use crate::sizes::Read;
use crate::tests::StandIn;
use crate::tried::{Answers, Doubt, Tried, tried};
use pdf2sc_plugin::file::read;
use std::f64::consts::PI;

fn tried_with(d: &Drawing, doubt: Doubt) -> Result<Tried, Why> {
    let mut file = d.file();
    for size in file["dimensions"].as_array_mut().expect("sizes") {
        size["confirmed"] = true.into();
    }
    let read = Read {
        file: read(file.to_string().as_bytes()).expect("a file"),
        doubts: Default::default(),
        unused: Vec::new(),
        unit: None,
        about: Vec::new(),
        guesses: Default::default(),
    };
    let answers = Answers {
        doubt,
        ..Answers::default()
    };
    tried(read, answers, &[]).1
}

fn made(d: &Drawing) -> Result<Built, Why> {
    tried_with(d, Doubt::Build).map(|t| t.built)
}

#[test]
fn it_stands_in_the_design_as_on_the_drawing() {
    let d = with_signs(standing(AT, ABOVE), AT);
    let built = made(&d).map_err(|w| w.about).expect("a part");
    let volume = PI * (36.0 * 24.0 + 100.0 * 6.0);
    assert!((built.solid.volume() / volume - 1.0).abs() < 1e-3);
    // The box follows from the outline: no size of the sheet says it as a whole.
    let [low, high] = built.ends();
    let long = [0, 1, 2].map(|k| ((high[k] - low[k]) * 1e6).round() / 1e6);
    assert_eq!(long, [20.0, 20.0, 30.0]);
    assert!(built.stood && built.params.checks.is_empty());
    let made = written(&built.features, &built.params.names, &built.body, 1);
    assert_eq!(made.features[1]["axis"]["axis"], "Z");
    let look = |mut host: StandIn, stood| compare(&mut host, "", "", (&built.solid, stood));
    assert_eq!(look(StandIn::upright(&built.solid), true), Ok(()));
    assert!(look(StandIn::new(&built.solid), true).is_err());
    assert!(look(StandIn::upright(&built.solid), false).is_err());
}

#[test]
fn a_diameter_without_its_sign_is_asked_about() {
    let d = without_signs(standing(AT, ABOVE), AT);
    let built = made(&d).map_err(|w| w.about).expect("a part");
    let asks = built.params.checks.iter().map(|c| c.ask.as_str());
    let asks: Vec<&str> = asks.collect();
    assert_eq!(asks, ["is it a diameter?"; 2]);
}

/// The name and the first line say it, and who wants to be asked gets no part.
#[test]
fn a_diameter_without_its_sign_is_a_guess() {
    let title = |d: &Drawing, doubt| {
        let made = tried_with(d, doubt).map_err(|w| w.rule)?;
        let line = made.guesses.line(None, 400);
        Ok::<_, String>((made.guesses.title(&made.built, Some("a.pdf")), line))
    };
    let (sure, line) = title(&with_signs(standing(AT, ABOVE), AT), Doubt::Stop).expect("a part");
    assert_eq!((sure.as_str(), line), ("", None));
    let d = without_signs(standing(AT, ABOVE), AT);
    let (guessed, line) = title(&d, Doubt::Build).expect("a part");
    assert!(guessed.starts_with("CHECK: "), "{guessed}");
    let made = tried_with(&d, Doubt::Build)
        .map_err(|w| w.rule)
        .expect("a part");
    let row = |t: &String| assumed(t, &made.built.params);
    let rows: Vec<String> = made.built.assumed.iter().filter_map(row).collect();
    assert!(rows.is_empty(), "each size asks it already: {rows:?}");
    let says = "Built, but 2 sizes without a sign are taken as diameters.";
    assert_eq!(line.as_deref(), Some(says));
    let why = title(&d, Doubt::Stop).expect_err("no part");
    assert_eq!(
        why,
        "lengths across a round part, and no sign for a diameter"
    );
}

/// The circles can be the end of another part (#299): the first line and the first rows say it, and "Stop and tell me" asks.
#[test]
fn an_end_out_of_line_is_a_guess() {
    let beside = [400.0, 90.0];
    let d = with_signs(standing(AT, beside), AT);
    let made = tried_with(&d, Doubt::Build)
        .map_err(|w| w.rule)
        .expect("a part");
    assert!(
        made.guesses
            .title(&made.built, Some("a.pdf"))
            .starts_with("CHECK: ")
    );
    let line = made.guesses.line(None, 400);
    let says = "Built, but its end is taken from circles that are not in line with it.";
    assert_eq!(line.as_deref(), Some(says));
    let rows = made.guesses.rows(None).items();
    assert_eq!(rows.len(), 1);
    let row = rows[0]["title"].as_str().expect("a row");
    assert_eq!(
        row,
        "Guess: its end is taken from circles that are not in line with it"
    );
    assert!(row.chars().count() <= ROW);
    let again = |t: &String| assumed(t, &made.built.params);
    assert_eq!(made.built.assumed.iter().find_map(again), None);
    let why = tried_with(&d, Doubt::Stop).err().expect("no part");
    assert_eq!(
        why.rule,
        "circles out of line with the side of a round part"
    );
    // Both at once: both are named.
    let d = without_signs(standing(AT, beside), AT);
    let line = tried_with(&d, Doubt::Build)
        .ok()
        .and_then(|t| t.guesses.line(None, 400));
    let says = "Built, but 2 sizes without a sign are taken as diameters. Its end is taken from circles that are not in line with it.";
    assert_eq!(line.as_deref(), Some(says));
    let why = tried_with(&d, Doubt::Stop).err().expect("no part");
    assert_eq!(
        why.about,
        "No sign for a diameter at 20, 12. The circles do not stand in line with the side of the part."
    );
}

/// The sheet says that the end is square. Nothing measures it as a round one either.
#[test]
fn a_square_end_is_never_built_round() {
    assert!(made(&shaft_with_end(None)).is_ok());
    for doubt in [Doubt::Build, Doubt::Stop] {
        let d = shaft_with_end(Some("square"));
        assert!(tried_with(&d, doubt).is_err(), "{doubt:?}");
    }
}

#[test]
fn a_wrong_length_makes_no_part() {
    for f in [with_signs, without_signs] {
        for (n, wrong) in [(0, 36.0), (1, 9.0)] {
            let mut d = f(standing(AT, ABOVE), AT);
            d.sizes[n].value = wrong;
            assert!(made(&d).is_err(), "{wrong}");
        }
    }
}
