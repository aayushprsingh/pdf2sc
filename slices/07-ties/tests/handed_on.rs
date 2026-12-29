//! What the slice owes to the slices around it: a doubt that comes in goes out, a row that does not add up and two views
//! that disagree are marked, the same sheet gives the same answer, the limit of steps marks what it could not prove, a
//! sheet with 150 sizes is done in under two seconds, and a broken sheet ends with a sentence.
//! Provenance: original code.

mod common;

use common::{Pad, doubts};
use pdf2sc_sheet::{Carries, Claim, Raised, Slice, lost, open};
use pdf2sc_ties::{Doubt, Pen, STEPS, Solved, solve, told};

/// Ten views in two rows, each with a row of four sizes, the size over all, a height and a hole with its note: 150 numbers.
fn large() -> Pad {
    let mut pad = Pad::new();
    for v in 0..10 {
        let (x, y) = (
            100.0 + 400.0 * f64::from(v % 5),
            100.0 + 400.0 * f64::from(v / 5),
        );
        let wide = [22.0, 31.0, 27.0, 40.0 + f64::from(v)];
        let all: f64 = wide.iter().sum();
        pad.view([x, y, x + 2.0 * all, y + 160.0], &[]);
        let mut at = x;
        for w in wide {
            pad.size(
                0,
                [at, at + 2.0 * w],
                y + 160.0,
                y + 180.0,
                &format!("{w}"),
                w,
            );
            at += 2.0 * w;
        }
        pad.size(0, [x, at], y + 160.0, y + 200.0, &format!("{all}"), all);
        pad.size(1, [y, y + 160.0], x, x - 20.0, "80", 80.0);
        pad.size(1, [y, y + 60.0], x, x - 40.0, "30", 30.0);
        pad.size(1, [y + 60.0, y + 160.0], x, x - 40.0, "50", 50.0);
        for (i, r) in [(0, 9.0), (1, 12.0)] {
            let middle = [x + 60.0 + 90.0 * f64::from(i), y + 70.0];
            pad.ring(middle, r, Pen::Thick);
            let tip = [middle[0] + 0.6 * r, middle[1] - 0.8 * r];
            let words = format!("Ø{r}");
            let rows: [&[(&str, pdf2sc_sheet::Sort, Option<f64>)]; 2] = [
                &[(words.as_str(), pdf2sc_sheet::Sort::Diameter, Some(r))],
                &[
                    ("↧ 5", pdf2sc_sheet::Sort::Depth, Some(5.0)),
                    ("M4", pdf2sc_sheet::Sort::Thread, None),
                ],
            ];
            pad.leader(
                tip,
                [middle[0] + 30.0, y - 30.0 - 30.0 * f64::from(i)],
                &rows,
            );
        }
        pad.just_number([x + 150.0, y + 300.0], "7", 7.0);
    }
    pad
}

fn printed(solved: &Solved<Doubt>) -> String {
    let ties: Vec<String> = solved
        .ties
        .iter()
        .map(|t| format!("{:?} {:?} {:?}", t.value(), t.others(), t.doubts()))
        .collect();
    let scales: Vec<String> = solved
        .scales
        .iter()
        .map(|s| format!("{:?} {:?}", s.value(), s.doubts()))
        .collect();
    format!("{ties:?} {scales:?} {:?}", solved.bare)
}

#[test]
fn a_row_that_does_not_add_up_is_marked_at_each_of_its_sizes() {
    // 25 and 35 under 70: nothing says which of the three is wrong. Each has its own line, so each one stands.
    let mut pad = Pad::new();
    pad.view([100.0, 100.0, 220.0, 180.0], &[]);
    let a = pad.size(0, [100.0, 150.0], 180.0, 200.0, "25", 25.0);
    let b = pad.size(0, [150.0, 220.0], 180.0, 200.0, "35", 35.0);
    let all = pad.size(0, [100.0, 220.0], 180.0, 220.0, "70", 70.0);
    let high = pad.size(1, [100.0, 180.0], 100.0, 80.0, "40", 40.0);
    let solved = solve(&pad.sheet, STEPS).unwrap();
    for n in [a, b, all] {
        assert!(
            doubts(&solved.ties[n]).contains(&"row-off"),
            "{n}: {:?}",
            doubts(&solved.ties[n])
        );
    }
    // The number over all is also not as long as its line, and it alone.
    assert_eq!(doubts(&solved.ties[all]), ["not-as-long", "row-off"]);
    assert!(solved.ties[high].is_sure());
}

#[test]
fn the_same_edges_with_another_number_in_the_view_below_are_marked() {
    let mut pad = Pad::new();
    pad.view([100.0, 100.0, 220.0, 180.0], &[1]);
    pad.view([100.0, 300.0, 220.0, 340.0], &[0]);
    let above = pad.size(0, [100.0, 220.0], 180.0, 200.0, "60", 60.0);
    let below = pad.size(0, [100.0, 220.0], 340.0, 360.0, "62", 62.0);
    pad.size(1, [100.0, 180.0], 100.0, 80.0, "40", 40.0);
    let solved = solve(&pad.sheet, STEPS).unwrap();
    assert!(doubts(&solved.ties[above]).contains(&"other-view"));
    assert!(doubts(&solved.ties[below]).contains(&"other-view"));
    assert!(doubts(&solved.ties[below]).contains(&"not-as-long"));
}

#[test]
fn each_doubt_that_comes_in_goes_out() {
    let mut pad = large();
    for (i, number) in pad
        .sheet
        .numbers
        .iter_mut()
        .enumerate()
        .filter(|(i, _)| i % 7 == 0)
    {
        number.doubt(
            Slice::Letters,
            Doubt::RowOff {
                parts_say: i as f64,
            },
        );
    }
    for view in pad.sheet.views.views.iter_mut().step_by(3) {
        view.doubt(Slice::Views, Doubt::NoPlace);
    }
    let mut before: Vec<&Raised<Doubt>> = open(&pad.sheet.numbers);
    pad.sheet.views.doubts_into(&mut before);
    assert!(before.len() > 20);
    let solved = solve(&pad.sheet, STEPS).unwrap();
    let mut after: Vec<&Raised<Doubt>> = open(&solved.ties);
    solved.scales.doubts_into(&mut after);
    assert!(lost(&before, &after, &[]).is_empty());
    // And the test finds a doubt that is dropped.
    let dropped: Vec<Claim<_, Doubt>> = solved
        .ties
        .iter()
        .map(|t| Claim::only(t.value().clone()))
        .collect();
    assert!(!lost(&before, &open(&dropped), &[]).is_empty());
}

#[test]
fn the_same_sheet_gives_the_same_answer_and_150_sizes_take_less_than_two_seconds() {
    let pad = large();
    assert_eq!(pad.sheet.numbers.len(), 150);
    let start = std::time::Instant::now();
    let first = solve(&pad.sheet, STEPS).unwrap();
    let took = start.elapsed();
    assert!(took.as_secs_f64() < 2.0, "{took:?}");
    assert!(first.proven);
    for _ in 0..3 {
        assert_eq!(printed(&first), printed(&solve(&pad.sheet, STEPS).unwrap()));
    }
    // What was drawn rightly is sure, but for the seven that stand at no line and the notes without a number.
    let sure = first.ties.iter().filter(|t| t.is_sure()).count();
    let no_place = first
        .ties
        .iter()
        .filter(|t| doubts(t) == ["no-place"])
        .count();
    assert_eq!((sure, no_place), (140, 10));
}

#[test]
fn when_the_steps_are_used_up_nothing_is_sure_that_was_not_proven() {
    let pad = large();
    for steps in [0, 10, 5_000] {
        let solved = solve(&pad.sheet, steps).unwrap();
        assert!(!solved.proven, "{steps}");
        for tie in solved.ties.iter().filter(|t| t.is_sure()) {
            // Sure with too few steps are only the notes that go with nothing, and those whose part of the sheet was done.
            assert!(!doubts(tie).contains(&"not-proven"));
        }
        let open_ones = solved
            .ties
            .iter()
            .filter(|t| doubts(t).contains(&"not-proven"))
            .count();
        assert!(open_ones > 0, "{steps}");
        // The same limit, the same answer.
        assert_eq!(
            printed(&solved),
            printed(&solve(&pad.sheet, steps).unwrap())
        );
    }
}

#[test]
fn a_broken_sheet_ends_with_a_sentence() {
    let mut pad = Pad::new();
    pad.view([100.0, 100.0, 220.0, 180.0], &[]);
    pad.line([0.0, f64::NAN], [1.0, 1.0], Pen::Thin);
    let no = solve(&pad.sheet, STEPS).unwrap_err();
    assert!(no.0.contains("was not read"));
    let no = told::sheet("view 1 2 3 4 0\nline 1 2 3 thin\n").unwrap_err();
    assert!(no.0.starts_with("Line 2 of the file is broken"));
    let no = told::sheet("number 1 2 3 4 0 length inf 1 12\n").unwrap_err();
    assert!(no.0.starts_with("Line 1"));
    // A file that says nothing is a sheet without anything on it.
    let empty = solve(&told::sheet("# nothing\n\n").unwrap(), STEPS).unwrap();
    assert!(empty.ties.is_empty() && empty.places.is_empty() && empty.proven);
}

#[test]
fn the_text_of_a_sheet_is_read_as_it_was_written() {
    let text = "view 100 100 220 180 0\nline 100 200 220 200 thin\nshape closed filled 100 200 108 198.6 108 201.4\n\
                shape closed filled 220 200 212 198.6 212 201.4\nsaid 2\nnumber 150 188 170 196 0 length 60 1 60 REF\n";
    let sheet = told::sheet(text).unwrap();
    assert_eq!(sheet.numbers[0].value().reading.text, "60 REF");
    let solved = solve(&sheet, STEPS).unwrap();
    assert!(solved.ties[0].is_sure(), "{:?}", doubts(&solved.ties[0]));
    assert_eq!(solved.places.len(), 1);
}
