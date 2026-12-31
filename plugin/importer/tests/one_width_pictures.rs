//! Pictures whose lines all have one width (#361): the lines of the sizes are not in the sketches of the views, also when all is black,
//! and the report says so. A stamp over a view does not take the view away, and a fill is none of its lines (#363). The pictures are
//! made up. Original code.

use pdf2sc_importer::Want;
use pdf2sc_importer::compare::Host;
use serde_json::Value;

struct Nobody;

impl Host for Nobody {
    fn stage(&mut self, _: &str) -> Result<(), String> {
        Err("nobody is here".into())
    }

    fn run(&mut self, _: &str, _: &Value) -> Result<Value, String> {
        Err("nobody is here".into())
    }
}

/// How many real lines each sketch of a view has, and the rows of the report about lines of sizes.
fn read(name: &str) -> (Vec<usize>, Vec<String>) {
    let (views, rows) = opened(name);
    let rows = rows.into_iter().filter(|(code, _)| code == "size_lines");
    (views, rows.map(|(_, title)| title).collect())
}

/// The same, and each row of the report: its code and its title.
fn opened(name: &str) -> (Vec<usize>, Vec<(String, String)>) {
    let path = format!(
        "{}/../../tests/made-pictures/{name}",
        env!("CARGO_MANIFEST_DIR")
    );
    let bytes = std::fs::read(path).expect("the picture");
    let opened = pdf2sc_importer::open(bytes, name, Want::default(), &mut Nobody);
    let opened = opened.expect("opened");
    let rows = opened.report["items"].as_array().expect("rows").iter();
    let rows = rows.map(|r| ["code", "title"].map(|k| r[k].as_str().unwrap_or("").to_string()));
    let rows = rows.map(|[code, title]| (code, title));
    let design: Value = serde_json::from_str(&opened.design).expect("a design");
    let all = design["features"].as_array().expect("features");
    let is_view = |f: &&Value| {
        let name = f["name"].as_str();
        name.is_some_and(|n| n.ends_with("(no part)"))
    };
    let real = all.iter().filter(is_view).map(|f| {
        let curves = f["sketch"]["curves"].as_array().expect("curves").iter();
        curves.filter(|c| c["construction"] != true).count()
    });
    (real.collect(), rows.collect())
}

#[test]
fn a_plate_that_stands_aslant_has_four_sides_and_a_hole() {
    for name in ["plate-aslant-30", "plate-aslant-black--25"] {
        for end in ["png", "jpg"] {
            let (views, rows) = read(&format!("{name}.{end}"));
            assert_eq!(views, [5], "{name}.{end}");
            let said = |r: &String| r.starts_with("Not in the sketches: ");
            assert!(rows.iter().any(said), "{name}.{end}: {rows:?}");
        }
    }
}

/// A picture gives an edge and its extension line as one line when there is no gap between them. The edge stays: the side view has
/// its outline of seven lines, and the other view its three circles.
#[test]
fn edges_that_run_on_as_extension_lines_stay() {
    for end in ["png", "jpg"] {
        let (views, _) = read(&format!("bushing-one-colour-1.{end}"));
        assert_eq!(views, [7, 3], "{end}");
    }
}

#[test]
fn a_stamp_over_a_view_is_for_construction_and_the_view_stays() {
    for end in ["png", "jpg"] {
        let (views, rows) = read(&format!("bracket-red-stamp-1.{end}"));
        // The three views of the bracket, and the sign in the title block.
        assert!(views.len() >= 3, "{end}: {views:?}");
        let said = |r: &String| r.contains("for construction: is it an edge?");
        assert!(rows.iter().any(said), "{end}: {rows:?}");
    }
}

/// A plate whose face is filled with a color (#363), without a thickness: its sketch is the outline of five lines and the edge on the
/// face, as from the same sheet without the fill, and nothing of the fill and of the sizes. The
/// reason why there is no part is the same too: a rim that is drawn beside its place loses a size.
#[test]
fn a_filled_face_gives_the_sketch_of_its_outline() {
    for (case, twin, wanted) in [
        ("one-tone", "plate-bare", vec![6]),
        ("two-ways", "plate-bare", vec![6]),
        ("light-lines", "plate-bare", vec![6]),
        ("no-rim", "plate-bare", vec![6]),
        ("hole", "plate-bare-hole", vec![7]),
        ("two-views", "plate-bare-two-views", vec![7, 4]),
    ] {
        for end in ["png", "jpg"] {
            let read = |name: &str| {
                let (views, rows) = opened(&format!("{name}.{end}"));
                let why = rows.into_iter().map(|(_, title)| title);
                let why: Vec<String> = why.filter(|t| t.starts_with("No part: ")).collect();
                (views, why)
            };
            let (own, bare) = (read(&format!("plate-filled-{case}")), read(twin));
            assert_eq!(own.0, wanted, "{case}.{end}");
            assert_eq!(own.1.len(), 1, "{case}.{end}");
            assert_eq!(own, bare, "{case}.{end}");
        }
    }
}
