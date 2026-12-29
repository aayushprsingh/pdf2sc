//! What holds for all of a sheet: its general tolerance, its title block, the numbers of an inspection plan, and lines without a
//! number. Original code.

mod common;

use common::drawn::{length, one, others_are_sure, read, round};
use common::text;
use pdf2sc_reader::sizes::{For, General, Open, Sizes, Unit};

fn general(said: &[&str]) -> General {
    let rows = said.iter().enumerate();
    let rows = rows.map(|(i, t)| text(t, 300.0, 200.0 - 14.0 * i as f64));
    let all = read(&rows.collect::<String>());
    others_are_sure(&all);
    assert!(all.sizes.iter().all(|s| s.tolerance.is_none()));
    all.general
}

#[test]
fn a_general_tolerance_is_read_and_written_into_no_size() {
    let one = general(&["GENERAL TOLERANCE \\2610.2"]);
    assert!(one.sure(), "{one:?}");
    let [rule] = one.rules[..] else {
        panic!("{one:?}")
    };
    assert_eq!(rule.of, For::All);
    assert_eq!((rule.tolerance.upper, rule.tolerance.lower), (0.2, -0.2));

    let table = general(&[
        "TOLERANCES:",
        ".XX \\261.01",
        ".XXX \\261.005",
        "ANGLES \\2611\\260",
    ]);
    assert!(table.sure(), "{table:?}");
    let of = |of: For| {
        table
            .rules
            .iter()
            .find(|r| r.of == of)
            .map(|r| r.tolerance.upper)
    };
    assert_eq!(of(For::Decimals(Some(2))), Some(0.01));
    assert_eq!(of(For::Decimals(Some(3))), Some(0.005));
    assert_eq!(of(For::Angles), Some(1.0));

    let iso = general(&["GENERAL TOLERANCES ISO 2768-mK"]);
    assert!(iso.sure() && iso.rules.is_empty(), "{iso:?}");
    assert!(iso.standard.is_some_and(|s| s.contains("2768")));
}

#[test]
fn a_general_tolerance_with_a_question_is_never_sure() {
    let why = |said: &[&str], why: Open| {
        let found = general(said);
        assert!(!found.sure(), "{said:?}: {found:?}");
        let mut all = found.questions.iter();
        assert!(all.any(|q| q.why == why), "{said:?}: {found:?}");
    };
    let two = ["GENERAL TOLERANCE \\2610.2", "GENERAL TOLERANCE \\2610.5"];
    why(&two, Open::Two);
    why(&["GENERAL TOLERANCE \\2610.2 BEFORE PLATING"], Open::Words);
    why(&["TOLERANCES: SEE SHEET 2 \\2610.2"], Open::Words);
    let none = general(&["DEBUR ALL EDGES"]);
    assert!(!none.sure() && none.questions.is_empty() && none.rules.is_empty());
}

/// The two agree for 100 and 50, and not for a size with three decimals. The text that is not read could be one.
#[test]
fn a_text_that_is_not_read_leaves_the_general_tolerance_open() {
    let said = text("TOLERANCES: \\2610.2", 300.0, 100.0) + &text(".XXX \\261.010", 300.0, 30.0);
    let known = read(&said).general;
    assert!(known.sure() && known.in_part, "{known:?}");
    let all = read(&(said + &length("A 40.0mm", 60.0, 200.0, 80.0)));
    assert!(all.sizes.iter().any(|s| s.value.is_none()), "{all:#?}");
    assert!(!all.general.sure(), "{:?}", all.general);
}

fn title(rows: &[(&str, f64, f64)]) -> Sizes {
    let all = read(
        &rows
            .iter()
            .map(|(t, x, y)| text(t, *x, *y))
            .collect::<String>(),
    );
    others_are_sure(&all);
    all
}

#[test]
fn a_title_block_gives_what_stands_at_its_labels() {
    let all = title(&[
        ("PART NAME: BEARING PLATE", 330.0, 60.0),
        ("DRAWING NO: 4711-02", 330.0, 45.0),
        ("REV: B", 480.0, 45.0),
        ("MATERIAL: 6061-T6", 330.0, 30.0),
    ]);
    let t = &all.title;
    let text = [&t.part_name, &t.drawing_number, &t.revision, &t.material];
    let text = text.map(|f| f.text.as_deref());
    assert_eq!(
        text,
        [
            Some("BEARING PLATE"),
            Some("4711-02"),
            Some("B"),
            Some("6061-T6")
        ]
    );
    assert_eq!(all.sizes.len(), 2, "no number of it is a size: {all:#?}");
    // The letter n is no sign there, and the number stays as it is (#126).
    let all = title(&[
        ("PART NAME: BEARING PLATE", 330.0, 60.0),
        ("DRAWING NO:", 330.0, 45.0),
        ("n1042-7", 420.0, 45.0),
        ("MATERIAL: 6061-T6", 330.0, 30.0),
    ]);
    assert_eq!(all.title.drawing_number.text.as_deref(), Some("n1042-7"));
}

#[test]
fn two_answers_in_a_title_block_are_only_offered() {
    let all = title(&[
        ("MATERIAL: 6061-T6", 330.0, 60.0),
        ("MATERIAL: 304 STAINLESS", 330.0, 30.0),
    ]);
    assert_eq!(all.title.material.text, None);
    assert_eq!(all.title.material.others.len(), 2, "{:?}", all.title);
    assert_eq!(title(&[]).title, pdf2sc_reader::sizes::Title::default());
}

/// Numbers 1 to 4 in circles of one size are those of an inspection plan: no sizes, and no size asks because of them.
#[test]
fn the_numbers_of_an_inspection_plan_are_no_sizes() {
    let places = [
        (40.0, 250.0),
        (180.0, 250.0),
        (320.0, 250.0),
        (460.0, 250.0),
    ];
    let plan = |numbers: [&str; 4]| {
        let one = |((x, y), n): ((f64, f64), &str)| round(x, y, 8.0) + &text(n, x - 2.8, y - 3.5);
        read(&places.into_iter().zip(numbers).map(one).collect::<String>())
    };
    let all = plan(["1", "2", "3", "4"]);
    assert_eq!(all.plan, Some(4), "{all:#?}");
    assert_eq!(all.sizes.len(), 2);
    others_are_sure(&all);
    assert_eq!(plan(["1", "2", "2", "4"]).plan, None, "one is there twice");
}

#[test]
fn view_detail_and_section_letters_make_no_size_doubtful() {
    let mut s = length("40", 60.0, 220.0, 80.0);
    s += &text("VIEW C", 450.0, 100.0);
    s += &text("C", 102.0, 240.0);
    s += &text("DETAIL B", 450.0, 120.0);
    s += &text("B", 130.0, 220.0);
    s += &text("SECTION A-A", 450.0, 140.0);
    s += "200 180 m 200 280 l S\n";
    s += &text("A", 196.0, 168.0);
    s += &text("A", 196.0, 286.0);
    let all = read(&s);
    others_are_sure(&all);
    assert!(common::drawn::one(&all, "40").sure());
}

#[test]
fn a_dimension_line_without_a_number_is_told() {
    assert!(read("").bare.is_empty());
    let all = read(&length("", 60.0, 200.0, 80.0));
    let [[a, b]] = all.bare[..] else {
        panic!("{:?}", all.bare)
    };
    // The page is 400 points high, y down.
    let ends = [a[0].min(b[0]), a[1], a[0].max(b[0]), b[1]];
    for (is, should) in ends.iter().zip([60.0, 200.0, 140.0, 200.0]) {
        assert!((is - should).abs() < 0.1, "{ends:?}");
    }
    others_are_sure(&all);
}

#[test]
fn a_table_in_inches_on_a_sheet_in_mm_is_a_question() {
    let found = general(&["TOLERANCES ARE IN INCHES: .XX \\261.01"]);
    let is_unit = |q: &pdf2sc_reader::sizes::Question| q.why == Open::Unit;
    assert!(!found.sure(), "{found:?}");
    assert!(found.unit == Some(Unit::Inch) || found.questions.iter().any(is_unit));
}

/// 40 with no tolerance and 30 with its own, a general tolerance, and these rows of a note.
fn noted(rows: &[&str]) -> Sizes {
    let row = |(i, t): (usize, &&str)| text(t, 300.0, 280.0 - 12.0 * i as f64);
    let rows: String = rows.iter().enumerate().map(row).collect();
    let more = length("40", 60.0, 200.0, 80.0) + &length("30 \\2610.2", 60.0, 160.0, 60.0);
    read(&(more + &text("GENERAL TOLERANCE \\2610.1", 330.0, 60.0) + &rows))
}

#[test]
fn a_note_makes_the_sizes_without_a_tolerance_exact() {
    let exact = |all: &Sizes, text: &str| one(all, text).basic;
    for rows in [
        &["1. UNTOLERANCED DIMENSIONS ARE BASIC."][..],
        &["UNTOLERANCED DIMENSIONS", "ARE BASIC", "2. DEBURR"],
    ] {
        let all = noted(rows);
        assert!(all.general.sure(), "{all:#?}");
        assert!(
            exact(&all, "40") && !exact(&all, "30"),
            "{rows:?}: {all:#?}"
        );
        assert!(all.by_note.exact.is_some_and(|e| e.all));
    }
    // Words that can limit it: nobody is told a tolerance that may be wrong, and no size is called exact.
    let all = noted(&["UNTOLERANCED DIMENSIONS ARE BASIC", "EXCEPT HOLES"]);
    assert!(!all.general.sure() && !exact(&all, "40"), "{all:#?}");
    assert!(all.by_note.exact.is_some_and(|e| !e.all));
    let all = noted(&["UNTOLERANCED DIMENSIONS ARE NOT BASIC"]);
    assert!(all.general.sure() && all.by_note.exact.is_none());
}
