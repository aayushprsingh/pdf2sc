//! A turned part that the drawing shows standing, from the sizes to the design (#188). The sheet is made up. Original code.

use crate::answers::{Answers, answered};
use crate::answers_tests::common::post::{ABOVE, AT, standing, with_signs, without_signs};
use crate::answers_tests::common::sheet::Drawing;
use crate::compare::compare;
use crate::features::written;
use crate::part::{Built, Why, part};
use crate::sizes::Read;
use crate::tests::StandIn;
use pdf2sc_plugin::file::read;
use std::f64::consts::PI;

fn made(d: &Drawing) -> Result<Built, Why> {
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
    };
    answered(read, Answers::default(), &[]).1.and_then(part)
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
