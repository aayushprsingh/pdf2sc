//! A crowded sheet in one width of line (#312): how often its lines are compared with each other is counted, not timed, so that the
//! numbers are the same on each computer. A drawing is hostile input.
//! Provenance: original code.

mod common;

use common::sheet::{Drawing, L, across, box_of, down};
use pdf2sc_plugin::answers::thick;
use pdf2sc_plugin::build::Stop;
use pdf2sc_plugin::build::one_width::NOT_LOOKED_FOR;
use pdf2sc_plugin::build::page::MOST;
use pdf2sc_plugin::build::plan::{Plan, plan};
use pdf2sc_plugin::build::work::done;
use pdf2sc_plugin::file::read;
use serde_json::json;

const NOT_LOOKED: &str = "they are too many to look for those of the sizes";

/// A flat plate of 100 x 60 with the lines of its two sizes, and these lines more. All have one width.
fn planned(more: &[L]) -> (Result<Plan, Stop>, u64) {
    let mut d = Drawing::new();
    d.solid.extend(box_of(100.0, 100.0, 500.0, 340.0));
    d.solid.extend([
        [100.0, 344.0, 100.0, 386.0],
        [500.0, 344.0, 500.0, 386.0],
        [100.0, 380.0, 500.0, 380.0],
        [96.0, 100.0, 54.0, 100.0],
        [96.0, 340.0, 54.0, 340.0],
        [60.0, 100.0, 60.0, 340.0],
    ]);
    d.solid.extend(more);
    d.sizes.extend([
        across(100.0, 100.0, 500.0, 380.0),
        down(60.0, 100.0, 340.0, 60.0),
    ]);
    let mut file = d.file();
    for group in file["drawing"]["lines"].as_array_mut().unwrap() {
        group["width"] = json!(0.5);
    }
    let mut file = read(file.to_string().as_bytes()).ok().unwrap();
    file.plate = Some([300.0, 220.0]);
    thick(&mut file, 3.0);
    let before = done().compared;
    let plan = plan(&file);
    (plan, done().compared - before)
}

/// Lines on one straight line, each over a stretch of the next one.
fn chain(n: usize) -> Vec<L> {
    let one = |i: usize| 20.0 + 0.1 * i as f64;
    (0..n)
        .map(|i| [one(i), 500.0, one(i) + 0.75, 500.0])
        .collect()
}

/// Strokes from one place: many two of them have the form of an arrow head, and none has a line behind it.
fn fan(n: usize) -> Vec<L> {
    let way = |i: usize| (0.6 * i as f64 / n as f64).sin_cos();
    let one = |(y, x): (f64, f64)| [300.0, 500.0, 300.0 + 10.0 * x, 500.0 + 10.0 * y];
    (0..n).map(|i| one(way(i))).collect()
}

/// Each two lines may be compared a few times, and never each two with each third one: that would be 400 million and more. The fan is a
/// pattern that nobody looks through to its end, and that is said.
#[test]
fn below_the_limit_the_work_grows_with_the_second_power() {
    let n = MOST - 100;
    let most = 6 * (n * n) as u64;
    for (lines, is_pattern) in [(chain(n), false), (fan(n), true)] {
        let (plan, compared) = planned(&lines);
        assert!(0 < compared && compared < most, "{compared} of {most}");
        let said = match plan {
            Ok(plan) => plan.not.join("; "),
            Err(why) => why.about,
        };
        let is_said = said.contains(NOT_LOOKED) || said.contains(NOT_LOOKED_FOR);
        assert_eq!(is_said, is_pattern, "{said}");
    }
}

#[test]
fn above_the_limit_nobody_looks_and_the_reason_says_so() {
    let lines = [chain(MOST), vec![[300.0, 100.0, 300.0, 340.0]]].concat();
    let (plan, compared) = planned(&lines);
    assert_eq!(compared, 0);
    let why = plan.err().expect("a line of a size is among the edges");
    assert!(why.about.contains(NOT_LOOKED), "{why:?}");
}
