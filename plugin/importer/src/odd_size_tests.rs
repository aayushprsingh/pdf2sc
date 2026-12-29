//! Sizes that contradict each other on a made-up sheet (#301): the one that its own lines speak against is left out, the part is
//! built from the others, and it says so first. Whenever it is not plain which one is wrong, it stays a question. The volume is
//! school arithmetic.
//! Provenance: original code.

use crate::Want;
use crate::answers_tests::common::sheet::{Drawing, across, angle, box_of, down, round};
use crate::answers_tests::said;
use crate::odd_size::without_odd;
use crate::part::Why;
use crate::sizes::Read;
use crate::tests::{StandIn, built_from};
use crate::tried::{Answers, Doubt, Tried, tried};
use serde_json::{Value, json};

/// The angle of 60 x 40 x 30 mm, 6 mm thick, 3 points for a mm, in three views that fit each other.
fn good() -> Drawing {
    angle(true, &[6.0], &[34.0])
}

/// The same with one size more, from the leg to the right end: its lines are 54 mm long, and `says` stands there.
fn with_one_more(says: f64) -> Drawing {
    let mut d = good();
    d.sizes.push(across(says, 218.0, 380.0, 425.0));
    d
}

const VOLUME: f64 = (60.0 * 6.0 + 34.0 * 6.0) * 30.0;
const APART: &str = "sizes that do not add up";

fn value(d: &Drawing) -> Value {
    let mut file = d.file();
    for size in file["dimensions"].as_array_mut().expect("sizes") {
        size["confirmed"] = json!(true);
    }
    file
}

fn read_of(file: &Value) -> Read {
    let mut file = pdf2sc_plugin::file::read(file.to_string().as_bytes()).expect("a file");
    file.unread = Some(Vec::new());
    Read {
        file,
        doubts: Default::default(),
        unused: Vec::new(),
        unit: None,
        about: Vec::new(),
        guesses: Default::default(),
    }
}

fn tried_as(read: Read, doubt: Doubt) -> Result<Tried, Why> {
    let answers = Answers {
        thickness: None,
        doubt,
    };
    tried(read, answers, &[]).1
}

fn made(d: &Drawing) -> Result<Tried, Why> {
    tried_as(read_of(&value(d)), Doubt::Build)
}

/// No part, for this reason, with either choice.
fn is_a_question(read: &Read, rule: &str) {
    for doubt in [Doubt::Build, Doubt::Stop] {
        let why = tried_as(read.clone(), doubt).err().expect("no part");
        assert_eq!(why.rule, rule, "{doubt:?}: {}", why.about);
    }
}

fn stays_a_question(d: &Drawing) {
    is_a_question(&read_of(&value(d)), APART);
}

fn is_about(got: f64, right: f64) {
    assert!((got / right - 1.0).abs() < 1e-3, "{got}, not {right}");
}

#[test]
fn sizes_that_add_up_are_left_as_they_are() {
    for d in [good(), with_one_more(54.0)] {
        assert!(without_odd(&read_of(&value(&d))).is_none());
        let tried = made(&d).expect("a part");
        assert_eq!(tried.guesses.steps, 0);
        assert!(tried.guesses.left_out.is_none());
        is_about(tried.built.solid.volume(), VOLUME);
    }
}

#[test]
fn the_size_that_its_own_lines_speak_against_is_left_out_and_the_part_is_built() {
    let tried = made(&with_one_more(50.0)).expect("a part");
    is_about(tried.built.solid.volume(), VOLUME);
    let left = tried.guesses.left_out.as_ref().expect("one size is off");
    let says = [&left.says, &left.place, &left.others, &left.lines];
    assert_eq!(says, ["50 mm", "across views 1 and 2", "54 mm", "54 mm"]);
    // Those that it contradicted say "check this", the whole length and the leg, and it is no parameter of the part.
    let params = &tried.built.params;
    assert_eq!(params.asked.keys().copied().collect::<Vec<_>>(), [0, 2]);
    assert!(params.names[5].is_none(), "{:?}", params.names);
    let title = tried.guesses.title(&tried.built, Some("angle.pdf"));
    assert!(title.starts_with("CHECK: "), "{title}");
}

#[test]
fn the_report_names_the_size_first() {
    let d = with_one_more(50.0);
    let solid = made(&d).expect("a part").built.solid;
    let bytes = value(&d).to_string().into_bytes();
    let out = crate::saved::open(&bytes, "{}", &mut StandIn::new(&solid)).expect("opened");
    let (design, summary, rows): (Value, String, Vec<String>) = said(&out.design, &out.report);
    let name = design["name"].as_str().expect("a name");
    assert!(name.starts_with("CHECK: "), "{name}");
    let line = "Built, but 50 mm was left out, because it contradicts the other sizes. It stands across views 1 and 2, and they say 54 mm there.";
    assert!(summary.starts_with(line), "{summary}");
    let first = [
        "One size contradicts the others and was left out: 50 mm",
        "It stands across views 1 and 2, and the others say 54 mm there",
    ];
    assert_eq!(rows[..2], first, "{rows:#?}");
    let checks = rows.iter().filter(|r| r.starts_with("Check "));
    assert_eq!(checks.count(), 2, "{rows:#?}");
}

/// The sheet of tests/made whose row says 57 where 55 is drawn.
#[test]
fn a_pdf_with_such_a_size_becomes_the_part_of_its_twin() {
    let of = |name: &str| {
        let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/../../tests/made/");
        std::fs::read(format!("{folder}{name}")).expect("the drawing")
    };
    // It stands for SolidCraft: a part that is not the same as this one would be refused.
    let solid = built_from(of("clean.pdf")).solid;
    let (bytes, want) = (of("not-adding-up.pdf"), Want::default());
    let out = crate::open(bytes, "x.pdf", want, &mut StandIn::new(&solid)).expect("opened");
    let (design, summary, rows): (Value, String, Vec<String>) = said(&out.design, &out.report);
    let name = design["name"].as_str().expect("a name");
    assert!(name.starts_with("CHECK: "), "{name}");
    assert!(summary.starts_with("Built, but 57 mm was left out, "));
    assert!(
        rows[0].ends_with(": 57 mm") && rows[1].contains("across view 1, and the others say 55 mm"),
        "{rows:#?}"
    );
}

#[test]
fn stop_and_tell_me_stops() {
    let d = with_one_more(50.0);
    let read = read_of(&value(&d));
    let why = tried_as(read, Doubt::Stop).err().expect("no part");
    assert_eq!(why.rule, APART);
    let bytes = value(&d).to_string().into_bytes();
    let stop = json!({"if_missing": crate::tried::STOP}).to_string();
    let out = crate::saved::open(&bytes, &stop, &mut StandIn::default()).expect("opened");
    let (_, _, rows): (Value, String, Vec<String>) = said(&out.design, &out.report);
    assert_eq!(rows[0], "No part: some of its sizes do not add up.");
}

#[test]
fn two_sizes_that_their_lines_speak_against_stay_a_question() {
    // The leg says 9 where 6 is drawn, and the rest says 50 where 54 is drawn: nothing says which one a person meant to change.
    let mut d = with_one_more(50.0);
    d.sizes[2].value = 9.0;
    stays_a_question(&d);
}

#[test]
fn lines_that_fit_all_of_the_sizes_or_none_stay_a_question() {
    // Each number is as long as its lines, to a hair less than anybody can see, and only their sum is off.
    let mut d = with_one_more(53.94);
    assert!(without_odd(&read_of(&value(&d))).is_none());
    // No two of the front view agree on a scale, and the other view says one that none of them has.
    for (i, value) in [(0, 75.0), (1, 47.0), (2, 9.0), (3, 8.5), (5, 50.0)] {
        d.sizes[i].value = value;
    }
    stays_a_question(&d);
}

#[test]
fn a_sheet_that_is_not_to_scale_stays_a_question() {
    let d = with_one_more(50.0);
    for text in ["NOT TO SCALE", "DO NOT SCALE DRAWING", "SCALE: NONE"] {
        let mut read = read_of(&value(&d));
        read.file.texts = vec![text.into()];
        is_a_question(&read, APART);
    }
    let mut file = value(&d);
    file["drawing"]["title_block"]["scale"] = json!("NTS");
    is_a_question(&read_of(&file), APART);
}

#[test]
fn a_picture_stays_a_question() {
    let mut read = read_of(&value(&with_one_more(50.0)));
    read.file.drawing.page.unit = pdf2sc_plugin::file::PageUnit::Px;
    assert!(read.file.drawing.is_picture());
    assert!(without_odd(&read).is_none());
    assert!(tried_as(read, Doubt::Build).is_err());
}

/// A plate of 80 x 40 x 30 mm in three views, and a hole of 6 mm that is 20 from the left. `at`: the sizes that say so.
fn plate(at: &[f64]) -> Drawing {
    let (x, y) = (200.0, 250.0);
    let mut d = Drawing::new();
    d.solid.extend(box_of(x, y, x + 240.0, y + 120.0));
    let hole = [x + 60.0, y + 60.0];
    d.arcs
        .push([hole[0], hole[1], 9.0, 0.0, std::f64::consts::TAU]);
    d.solid.extend(box_of(500.0, y, 590.0, y + 120.0));
    d.solid.extend(box_of(x, 100.0, x + 240.0, 190.0));
    d.sizes.extend([
        across(80.0, x, x + 240.0, 400.0),
        down(40.0, y, y + 120.0, 170.0),
        round("diameter", 6.0, hole, 9.0, [0.3, 2.4, 4.5]).words("THRU"),
        down(20.0, y, y + 60.0, 180.0),
        across(30.0, 500.0, 590.0, 400.0),
    ]);
    let ends = [(x, x + 60.0), (x + 60.0, x + 240.0)];
    let its = at.iter().zip(ends);
    d.sizes
        .extend(its.map(|(says, (a, b))| across(*says, a, b, 390.0)));
    d
}

#[test]
fn a_place_that_no_other_size_gives_stays_a_question() {
    let fair = made(&plate(&[20.0, 60.0])).expect("a part");
    assert!(fair.guesses.left_out.is_none());
    // 25 stands where 20 is drawn, and nothing else says where the hole is: without it the place would be measured.
    let read = read_of(&value(&plate(&[25.0])));
    assert!(without_odd(&read).is_none());
    assert!(tried_as(read, Doubt::Build).is_err_and(|why| why.rule != APART));
    // With the rest of the row there are two ways to the hole, and one of them is off.
    let tried = tried_as(read_of(&value(&plate(&[25.0, 60.0]))), Doubt::Build);
    let tried = tried.expect("a part");
    let volume = tried.built.solid.volume();
    let left = tried.guesses.left_out.expect("one is off");
    assert_eq!([left.says, left.others], ["25 mm", "20 mm"]);
    is_about(volume, fair.built.solid.volume());
}
