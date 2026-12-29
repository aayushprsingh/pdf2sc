//! The sheet is solved as a whole: what fits one way is sure, what fits two ways is handed on with both, and what does not
//! fit is marked. Each test draws a small made-up view at 2 points for one unit.
//! Provenance: original code.

mod common;

use common::{Pad, doubts};
use pdf2sc_sheet::{Margin, Sort};
use pdf2sc_ties::{STEPS, solve};

/// A plate 60 wide and 40 high with a row of two sizes below it, the size over both, and its height at the left.
fn plate() -> (Pad, [usize; 4]) {
    let mut pad = Pad::new();
    pad.view([100.0, 100.0, 220.0, 180.0], &[]);
    let a = pad.size(0, [100.0, 150.0], 180.0, 200.0, "25", 25.0);
    let b = pad.size(0, [150.0, 220.0], 180.0, 200.0, "35", 35.0);
    let all = pad.size(0, [100.0, 220.0], 180.0, 220.0, "60", 60.0);
    let high = pad.size(1, [100.0, 180.0], 100.0, 80.0, "40", 40.0);
    (pad, [a, b, all, high])
}

#[test]
fn each_size_of_a_plate_is_sure_and_its_scale_is_found() {
    let (pad, numbers) = plate();
    let solved = solve(&pad.sheet, STEPS).unwrap();
    assert_eq!(solved.ties.len(), 4);
    for n in numbers {
        let tie = &solved.ties[n];
        assert!(tie.is_sure(), "{n}: {:?}", doubts(tie));
        assert_eq!((tie.value().stands, tie.value().fits), (true, Some(true)));
    }
    // The row of two and the size over both lie between the right tips.
    let place = |n: usize| &solved.places[solved.ties[n].value().span.unwrap()];
    assert_eq!(place(numbers[1]).tips.map(|t| t[0]), [150.0, 220.0]);
    assert_eq!(place(numbers[2]).tips.map(|t| t[0]), [100.0, 220.0]);
    // One unit of the numbers is 2 points, so one point is half a unit.
    let scale = &solved.scales[0];
    assert!(scale.is_sure() && (scale.value().unwrap() - 0.5).abs() < 1e-3);
    assert!(solved.bare.is_empty() && solved.proven);
}

#[test]
fn a_number_that_is_not_as_long_as_its_line_is_marked_with_what_the_line_says() {
    let (mut pad, numbers) = plate();
    // The height was read as 48.
    let mut wrong = pad.sheet.numbers[numbers[3]].value().clone();
    wrong.reading.value = Some(48.0);
    pad.sheet.numbers[numbers[3]] = pdf2sc_sheet::Claim::only(wrong);
    let solved = solve(&pad.sheet, STEPS).unwrap();
    let tie = &solved.ties[numbers[3]];
    assert_eq!(tie.value().fits, Some(false));
    assert_eq!(doubts(tie), ["not-as-long"]);
    let says = match &tie.doubts()[0].what {
        pdf2sc_sheet::What::Doubt(pdf2sc_ties::Doubt::NotAsLong { line_says }) => *line_says,
        _ => 0.0,
    };
    assert!((says - 40.0).abs() < 0.2);
    // The other three stay sure.
    assert!(numbers[..3].iter().all(|n| solved.ties[*n].is_sure()));
}

#[test]
fn one_size_alone_fits_its_own_line_and_proves_nothing() {
    let mut pad = Pad::new();
    pad.view([100.0, 100.0, 220.0, 180.0], &[]);
    let only = pad.size(0, [100.0, 220.0], 180.0, 200.0, "60", 60.0);
    let solved = solve(&pad.sheet, STEPS).unwrap();
    assert_eq!(doubts(&solved.ties[only]), ["no-scale"]);
    assert_eq!(solved.ties[only].value().fits, None);
    assert_eq!(doubts(&solved.scales[0]), ["no-scale"]);
    // When the sheet names its scale, one size is enough.
    pad.sheet.said = vec![2.0, 2.0 / 25.4];
    let solved = solve(&pad.sheet, STEPS).unwrap();
    assert!(solved.ties[only].is_sure() && solved.scales[0].is_sure());
}

#[test]
fn a_number_between_two_lines_takes_the_one_that_it_fits() {
    // Two dimension lines close under each other. The number of each stands nearer to the other line than to its own, as
    // on a crowded sheet: one by one, each would take the wrong line.
    let mut pad = Pad::new();
    pad.view([100.0, 100.0, 300.0, 180.0], &[]);
    for (from, to, y) in [(100.0, 200.0, 200.0), (100.0, 300.0, 214.0)] {
        pad.line([from, 182.0], [from, y + 4.0], pdf2sc_ties::Pen::Thin);
        pad.line([to, 182.0], [to, y + 4.0], pdf2sc_ties::Pen::Thin);
        pad.line([from, y], [to, y], pdf2sc_ties::Pen::Thin);
        pad.arrow([from, y], [-1.0, 0.0]);
        pad.arrow([to, y], [1.0, 0.0]);
    }
    let long = pad.just_number([150.0, 205.0], "100", 100.0);
    let short = pad.just_number([170.0, 209.0], "50", 50.0);
    let high = pad.size(1, [100.0, 180.0], 100.0, 80.0, "40", 40.0);
    let solved = solve(&pad.sheet, STEPS).unwrap();
    let far = |n: usize| {
        let p = &solved.places[solved.ties[n].value().span.unwrap()];
        (p.tips[1][0] - p.tips[0][0]).abs()
    };
    assert_eq!((far(short), far(long)), (100.0, 200.0));
    for n in [long, short, high] {
        assert!(
            solved.ties[n].is_sure(),
            "{n}: {:?}",
            doubts(&solved.ties[n])
        );
        assert_eq!(
            solved.ties[n].margin(),
            if n == high {
                Margin::Only
            } else {
                Margin::Clear
            }
        );
    }
}

#[test]
fn a_number_that_fits_two_places_is_handed_on_with_both() {
    // Two lines of the same length under each other, and one number between them.
    let mut pad = Pad::new();
    pad.view([100.0, 100.0, 220.0, 180.0], &[]);
    for y in [200.0, 214.0] {
        pad.line([100.0, 182.0], [100.0, y + 4.0], pdf2sc_ties::Pen::Thin);
        pad.line([220.0, 182.0], [220.0, y + 4.0], pdf2sc_ties::Pen::Thin);
        pad.line([100.0, y], [220.0, y], pdf2sc_ties::Pen::Thin);
        pad.arrow([100.0, y], [-1.0, 0.0]);
        pad.arrow([220.0, y], [1.0, 0.0]);
    }
    let between = pad.just_number([160.0, 207.0], "60", 60.0);
    pad.size(1, [100.0, 180.0], 100.0, 80.0, "40", 40.0);
    let solved = solve(&pad.sheet, STEPS).unwrap();
    let tie = &solved.ties[between];
    assert_eq!(tie.margin(), Margin::Narrow);
    assert!(doubts(tie).contains(&"as-good") && !tie.is_sure());
    let (first, second) = (tie.value().span.unwrap(), tie.others()[0].span.unwrap());
    assert_ne!(
        solved.places[first].tips[0][1],
        solved.places[second].tips[0][1]
    );
}

#[test]
fn two_numbers_that_say_the_same_may_change_places() {
    // A row of two equal steps: whichever 30 stands at whichever step, the part is the same.
    let mut pad = Pad::new();
    pad.view([100.0, 100.0, 220.0, 180.0], &[]);
    let a = pad.size(0, [100.0, 160.0], 180.0, 200.0, "30", 30.0);
    let b = pad.size(0, [160.0, 220.0], 180.0, 200.0, "30", 30.0);
    let solved = solve(&pad.sheet, STEPS).unwrap();
    assert!(solved.ties[a].is_sure() && solved.ties[b].is_sure());
}

#[test]
fn a_counterbore_note_gives_each_round_its_number_and_the_depth_its_round() {
    let mut pad = Pad::new();
    pad.view([100.0, 100.0, 300.0, 240.0], &[]);
    pad.ring([200.0, 170.0], 10.0, pdf2sc_ties::Pen::Thick);
    pad.ring([200.0, 170.0], 18.0, pdf2sc_ties::Pen::Thick);
    // The arrow ends at the wide round, on the way to the middle.
    let tip = [200.0 + 18.0 * 0.6, 170.0 - 18.0 * 0.8];
    let rows: [&[(&str, Sort, Option<f64>)]; 2] = [
        &[("Ø10 THRU", Sort::Diameter, Some(10.0))],
        &[
            ("⌴ Ø18", Sort::Diameter, Some(18.0)),
            ("↧ 6", Sort::Depth, Some(6.0)),
        ],
    ];
    let note = pad.leader(tip, [245.0, 80.0], &rows);
    pad.size(0, [100.0, 300.0], 240.0, 262.0, "100", 100.0);
    pad.size(1, [100.0, 240.0], 100.0, 80.0, "70", 70.0);
    let solved = solve(&pad.sheet, STEPS).unwrap();
    let radius = |n: usize| match solved.places[solved.ties[n].value().span.unwrap()]
        .span
        .shows
    {
        pdf2sc_sheet::Shows::Round { radius, .. } => radius,
        _ => 0.0,
    };
    assert_eq!(
        [radius(note[0]), radius(note[1]), radius(note[2])],
        [10.0, 18.0, 18.0]
    );
    for n in &note {
        assert!(
            solved.ties[*n].is_sure(),
            "{n}: {:?}",
            doubts(&solved.ties[*n])
        );
    }
    // The depth is not drawn in this view: it stands there, and nothing checks its number.
    assert_eq!(solved.ties[note[2]].value().fits, None);
}

#[test]
fn a_dimension_line_without_a_number_is_handed_on() {
    let (mut pad, numbers) = plate();
    pad.sheet.numbers.remove(numbers[3]);
    let solved = solve(&pad.sheet, STEPS).unwrap();
    assert_eq!(solved.bare.len(), 1);
    let lost = &solved.places[solved.bare[0]];
    assert_eq!(lost.tips.map(|t| t[1]), [100.0, 180.0]);
    assert!(solved.ties.iter().all(|t| t.is_sure()));
}

#[test]
fn a_number_far_from_every_line_has_no_place_and_says_so() {
    let (mut pad, _) = plate();
    let alone = pad.just_number([400.0, 400.0], "12", 12.0);
    let solved = solve(&pad.sheet, STEPS).unwrap();
    assert_eq!(solved.ties[alone].value().span, None);
    assert_eq!(doubts(&solved.ties[alone]), ["no-place"]);
}

#[test]
fn a_spot_of_dirt_on_the_line_and_a_scratch_across_it_move_no_place() {
    let mut pad = Pad::new();
    pad.view([100.0, 100.0, 220.0, 180.0], &[]);
    let wide = pad.size(0, [100.0, 220.0], 180.0, 200.0, "60", 60.0);
    pad.size(1, [100.0, 180.0], 100.0, 80.0, "40", 40.0);
    // Two spots on the dimension line, one of them inside the left arrow, and a thin scratch through the right tip.
    for middle in [[101.5, 200.0], [190.0, 200.0]] {
        let turned = (0..8).map(|i| f64::from(i) * std::f64::consts::FRAC_PI_4);
        let points = turned.map(|a| [middle[0] + 0.7 * a.cos(), middle[1] + 0.7 * a.sin()]);
        pad.sheet.drawn.shapes.push(pdf2sc_ties::Shape {
            points: points.collect(),
            closed: true,
            filled: true,
        });
    }
    pad.line([110.0, 110.0], [238.0, 215.0], pdf2sc_ties::Pen::Thin);
    let solved = solve(&pad.sheet, STEPS).unwrap();
    let tie = &solved.ties[wide];
    assert!(tie.is_sure(), "{:?}", doubts(tie));
    let place = &solved.places[tie.value().span.unwrap()];
    let mut ends = [place.span.from, place.span.to];
    ends.sort_by(|a, b| a[0].total_cmp(&b[0]));
    assert_eq!(ends, [[100.0, 182.0], [220.0, 182.0]]);
}
