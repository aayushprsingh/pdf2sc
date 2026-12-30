//! The twenty made-up drawings, painted as a screenshot of a CAD program shows them, and read again from the picture. What stands on
//! them is in tests/drawings/truth.json, which the script writes that draws them. Original code.
#![cfg(feature = "picture")]

use pdf2sc_reader::scan::Shot;
use pdf2sc_reader::sizes::{Doubt, Kind, Size, Unit};
use pdf2sc_reader::{Drawing, Page};
use serde_json::Value;
use std::path::Path;

fn drawings() -> Vec<(String, Vec<u8>, Value)> {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../tests/drawings");
    let truth = std::fs::read(folder.join("truth.json")).unwrap();
    let truth: serde_json::Map<String, Value> = serde_json::from_slice(&truth).unwrap();
    let read = |(name, truth): (String, Value)| {
        let bytes = std::fs::read(folder.join(format!("{name}.pdf"))).unwrap();
        (name, bytes, truth)
    };
    truth.into_iter().map(read).collect()
}

fn painted(bytes: Vec<u8>, dpi: f32) -> Vec<u8> {
    let drawing = Drawing::open(bytes).unwrap();
    let (_, turn) = drawing.read_upright(0).unwrap();
    let painted = drawing.paint_at(0, turn, dpi / 72.0).unwrap().unwrap();
    painted.packed().unwrap().png
}

fn read(png: &[u8]) -> Page {
    Shot::open(png).unwrap().read().unwrap()
}

/// Kind, value, tolerance and count, as truth.json has them.
fn is_it(size: &Size, truth: &Value) -> bool {
    let kind = match size.kind {
        Kind::Length => "length",
        Kind::Diameter => "diameter",
        Kind::Radius => "radius",
        Kind::Angle => "angle",
    };
    let near = |a: f64, b: &Value| b.as_f64().is_some_and(|b| (a - b).abs() < 1e-6);
    let limits = &truth["tolerance"];
    let same = match size.tolerance {
        Some(t) => near(t.upper, &limits[0]) && near(t.lower, &limits[1]),
        None => limits.is_null(),
    };
    let value = size.value.is_some_and(|v| near(v, &truth["value"]));
    truth["kind"] == kind && value && same && near(size.count as f64, &truth["count"])
}

#[derive(Debug, Default)]
struct Sums {
    all: usize,
    right: usize,
    /// Read as another size than any that stands there.
    wrong: usize,
    /// And nothing is said of it but that it is from a picture.
    silent: usize,
}

/// Reads these pictures and compares each with what stands on it.
fn judged(all: &[(String, Vec<u8>, Value)]) -> Sums {
    let one = |(name, png, truth): &(String, Vec<u8>, Value)| {
        let page = read(png);
        let mut left: Vec<&Value> = truth["sizes"].as_array().unwrap().iter().collect();
        let mut sums = Sums {
            all: left.len(),
            ..Sums::default()
        };
        let inches = truth["scale"][1] == "inch";
        let unit = if inches { Unit::Inch } else { Unit::Mm };
        let (sizes, notes) = page
            .sizes_in(Some(unit))
            .map(|s| (s.sizes, s.notes))
            .unwrap_or_default();
        let mut sizes = sizes;
        // Of two that are read alike, the one without a doubt is the right one: else it would count as silent.
        sizes.sort_by_key(|s| s.doubts.len());
        let mut said = String::new();
        for note in &notes {
            assert!(note.doubts.contains(&Doubt::Picture), "{name}: {note:?}");
        }
        for size in &sizes {
            assert!(size.doubts.contains(&Doubt::Picture), "{name}: {size:?}");
            if let Some(at) = left.iter().position(|t| is_it(size, t)) {
                left.remove(at);
                sums.right += 1;
            } else if size.value.is_some() {
                sums.wrong += 1;
                let silent = size.doubts.iter().all(|d| *d == Doubt::Picture);
                sums.silent += usize::from(silent);
                said += &format!("\n    wrong {:?} {:?}", size.text, size.doubts);
            }
        }
        for t in left {
            said += &format!(
                "\n    not read {} {} {}",
                t["kind"], t["value"], t["tolerance"]
            );
        }
        println!("{name}: {sums:?}{said}");
        sums
    };
    let each: Vec<Sums> = std::thread::scope(|scope| {
        let some: Vec<_> = all
            .chunks(5)
            .map(|some| scope.spawn(|| some.iter().map(one).collect::<Vec<_>>()))
            .collect();
        let done = some.into_iter().flat_map(|t| t.join().unwrap());
        done.collect()
    });
    each.into_iter().fold(Sums::default(), |a, b| Sums {
        all: a.all + b.all,
        right: a.right + b.right,
        wrong: a.wrong + b.wrong,
        silent: a.silent + b.silent,
    })
}

fn sums(dpi: f32) -> Sums {
    let paint = |(name, bytes, truth)| (format!("{name} at {dpi}"), painted(bytes, dpi), truth);
    judged(&drawings().into_iter().map(paint).collect::<Vec<_>>())
}

/// Screenshots with each size in two units, as 40 [1.575in]. The page reads the same ones.
#[test]
fn in_two_units() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../tests/shots");
    let truth = std::fs::read(folder.join("truth.json")).unwrap();
    let truth: serde_json::Map<String, Value> = serde_json::from_slice(&truth).unwrap();
    let picture = |(name, truth): (&String, &Value), dpi: u32| {
        let file = format!("{name}-{dpi}.png");
        let mut truth = truth.clone();
        truth["scale"] = serde_json::json!([1, "mm"]);
        let bytes = std::fs::read(folder.join(&file)).unwrap();
        (file, bytes, truth)
    };
    let each = truth
        .iter()
        .flat_map(|t| [100, 150, 200].map(|dpi| picture(t, dpi)));
    let sums = judged(&each.collect::<Vec<_>>());
    println!("{sums:?}");
    // The two at 100 dpi are texts whose own unit sign is misread or left alone: they get a value in that unit (301-unit-kinds.md).
    assert!(
        sums.right >= 95 && sums.wrong <= 2 && sums.silent == 0,
        "{sums:?}"
    );
}

#[test]
fn at_100_dpi() {
    let sums = sums(100.0);
    println!("{sums:?}");
    assert!(
        sums.right >= 126 && sums.wrong <= 8 && sums.silent == 0,
        "{sums:?}"
    );
}

#[test]
fn at_150_dpi() {
    let sums = sums(150.0);
    println!("{sums:?}");
    assert!(
        sums.right >= 139 && sums.wrong <= 7 && sums.silent == 0,
        "{sums:?}"
    );
}

#[test]
fn at_200_dpi() {
    let sums = sums(200.0);
    println!("{sums:?}");
    assert!(
        sums.right >= 145 && sums.wrong <= 3 && sums.silent == 0,
        "{sums:?}"
    );
}
