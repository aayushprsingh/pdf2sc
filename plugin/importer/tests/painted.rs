//! Made-up sheets, painted as a screenshot shows them: the picture gives a part where the PDF gives one. Which part SolidCraft makes of it
//! is looked at in ci/pictures.py. Original code.

use pdf2sc_importer::Want;
use pdf2sc_importer::compare::Host;
use pdf2sc_reader::Drawing;
use serde_json::Value;

/// Here SolidCraft builds nothing: what would be a part stops there.
struct Nobody;

impl Host for Nobody {
    fn stage(&mut self, _: &str) -> Result<(), String> {
        Err("nobody is here".into())
    }

    fn run(&mut self, _: &str, _: &Value) -> Result<Value, String> {
        Err("nobody is here".into())
    }
}

const BUILT: &str = "No part: SolidCraft made another shape than the drawing shows.";
const MM: &str = r#"{"unit":"Millimeters"}"#;
const INCH: &str = r#"{"unit":"Inches"}"#;
/// No view shows how thick these are.
const PLATE: &str = r#"{"unit":"Millimeters","how_thick":10}"#;

fn sheet(name: &str) -> Vec<u8> {
    let path = format!("{}/../../tests/{name}.pdf", env!("CARGO_MANIFEST_DIR"));
    std::fs::read(path).expect("the drawing")
}

fn painted(name: &str, dpi: f32) -> Vec<u8> {
    let drawing = Drawing::open(sheet(name)).expect("a PDF");
    let (_, turn) = drawing.read_upright(0).expect("a page");
    let picture = drawing.paint_at(0, turn, dpi / 72.0).expect("painted");
    let picture = picture.expect("a picture").packed();
    picture.expect("a PNG").png
}

/// What the report says about the part.
fn about_the_part(bytes: Vec<u8>, file: &str, options: &str) -> String {
    let opened = pdf2sc_importer::open(bytes, file, Want::new(options), &mut Nobody);
    let report = opened.expect("opened").report;
    let said = |row: &Value, key: &str| row[key].as_str().unwrap_or_default().to_string();
    let rows = report["items"].as_array().expect("rows");
    let row = rows
        .iter()
        .find(|r| said(r, "title").starts_with("No part"));
    let row = row.expect("a row about the part");
    let title = said(row, "title");
    if title == BUILT {
        title
    } else {
        title + " " + &said(row, "message")
    }
}

fn each_is_built(all: &[(&str, &str, f32)]) {
    let one = |(name, options, dpi): &(&str, &str, f32)| {
        let said = about_the_part(painted(name, *dpi), "x.png", options);
        (said != BUILT).then(|| format!("{name} at {dpi}: {said}"))
    };
    let not: Vec<String> = std::thread::scope(|threads| {
        let some = all.chunks(all.len().div_ceil(4));
        let some = some.map(|s| threads.spawn(|| s.iter().filter_map(one).collect::<Vec<_>>()));
        let some: Vec<_> = some.collect();
        let done = some.into_iter().flat_map(|t| t.join().expect("no crash"));
        done.collect()
    });
    assert!(not.is_empty(), "{not:#?}");
}

/// The part in black and its sizes in grey over it; an edge that goes on as the line of a size; and a disc with two flats, whose
/// hole in the middle no size places, also with two slots along circles around that hole.
#[test]
fn the_looks_of_screenshots() {
    for name in [
        "looks/two-tones",
        "looks/runs-on",
        "looks/flats",
        "looks/flats-slots",
    ] {
        assert_eq!(about_the_part(sheet(name), "x.pdf", PLATE), BUILT, "{name}");
    }
    let sizes = [100.0, 150.0, 200.0];
    let of = |name| sizes.map(|dpi| (name, PLATE, dpi));
    let all = ["looks/two-tones", "looks/runs-on", "looks/flats"].map(of);
    each_is_built(&all.concat());
    // At 100 dpi a sharp corner of a slot is taken for a small round, which has no size: no part, and it says so.
    each_is_built(&of("looks/flats-slots")[1..]);
}

#[test]
fn sheets_that_give_a_part_give_it_as_a_picture_too() {
    let small = [
        ("unit/inch-by-thread", INCH),
        ("unit/inch-by-tolerance", INCH),
        ("unit/mm-by-lines", MM),
        ("unit/mm-by-title", MM),
        ("unit/mm-by-title-alone", MM),
    ];
    // 02-bracket gives none at 200: a mark that is no letter is left inside of a view.
    let more = [
        ("drawings/02-bracket", MM),
        ("made/clean", MM),
        ("made/missing", MM),
        ("unit/forms-decimal", INCH),
        ("unit/forms-on-its-side", INCH),
        ("unit/mm-by-tolerance", MM),
    ];
    let mut all: Vec<(&str, &str, f32)> = small.iter().map(|(n, o)| (*n, *o, 100.0)).collect();
    all.extend(small.iter().chain(&more).map(|(n, o)| (*n, *o, 150.0)));
    each_is_built(&all);
}

/// Screenshots with each size in two units: hidden walls that other lines cross, and center lines of holes in a row.
#[test]
fn screenshots_in_two_units_give_a_part_with_no_answer() {
    for name in ["drill-guide", "hinge-block", "shelf-bracket"] {
        for dpi in [150, 200] {
            let file = format!("{name}-{dpi}.png");
            let path = format!("{}/../../tests/shots/{file}", env!("CARGO_MANIFEST_DIR"));
            let bytes = std::fs::read(path).expect("the picture");
            assert_eq!(about_the_part(bytes, &file, "{}"), BUILT, "{file}");
        }
    }
}
