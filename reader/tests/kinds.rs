//! What kind of sheet it is (#301): in inch, in mm, with both, or mixed, and in which unit each size is then. Original code; all
//! sheets are made up. More of them are in tests/charts/units/kinds.

mod common;

use common::drawn::{leader, length, one, sizes_of};
use common::{text, with};
use pdf2sc_reader::sizes::{Doubt, Kind, Proof, SheetKind, Sizes, Unit};

const MM: &str = "ALL DIMENSIONS IN MM";
const INCH: &str = "ALL DIMENSIONS IN INCHES";

/// Each number with its true length in mm. Two points are one mm.
fn sheet(sizes: &[(&str, f64)], words: &str) -> Sizes {
    let mut out = text(words, 60.0, 40.0);
    for (i, (number, mm)) in sizes.iter().enumerate() {
        let (x, y) = ([60.0, 330.0][i % 2], 350.0 - 60.0 * (i / 2) as f64);
        out += &length(number, x, y, 2.0 * mm);
    }
    sizes_of(&with(&out))
}

/// The plain sizes on a sheet in mm, with this too.
fn sheet_with(more: &str) -> Sizes {
    let mut out = text(MM, 60.0, 40.0) + more;
    for (i, (number, mm)) in PLAIN.iter().enumerate() {
        out += &length(number, 60.0, 360.0 - 45.0 * i as f64, 2.0 * mm);
    }
    sizes_of(&with(&out))
}

fn near(value: Option<f64>, to: f64) -> bool {
    value.is_some_and(|v| (v - to).abs() < 1e-9)
}

const PLAIN: [(&str, f64); 3] = [("100", 100.0), ("60", 60.0), ("40", 40.0)];

#[test]
fn a_size_with_its_own_sign_has_that_unit_and_no_mark() {
    for (text, own) in [
        ("1/2\"", "1/2\""),
        ("0.500 IN", "0.500 in"),
        (".500\"", ".500\""),
    ] {
        let all = sheet(&[PLAIN.as_slice(), &[(text, 12.7)]].concat(), MM);
        assert_eq!(all.kinds.kind, Some(SheetKind::Mixed), "{all:#?}");
        let size = one(&all, own);
        assert!(size.sure() && near(size.value, 12.7), "{size:?}");
        assert!(size.told.iter().any(|t| t.contains("12.7 mm")), "{size:?}");
        let [other] = all.kinds.others.as_slice() else {
            panic!("{:?}", all.kinds);
        };
        assert_eq!((other.unit, other.by), (Unit::Inch, Proof::OwnSign));
        assert!(all.sizes.iter().all(|s| s.sure()), "{all:#?}");
    }
}

/// The limits stand in inches too: .005 in is 0.127 mm.
#[test]
fn the_tolerance_goes_with_its_size() {
    let sizes = [PLAIN.as_slice(), &[("2.500\" \\261.005", 63.5)]].concat();
    let all = sheet(&sizes, MM);
    let limits = one(&all, "2.500\"").tolerance.expect("a tolerance");
    assert!((limits.upper - 0.127).abs() < 1e-9 && (limits.lower + 0.127).abs() < 1e-9);
}

/// No word says the unit of 100, 60 and 40. Their lines have the scale of the half inch only when they are mm.
#[test]
fn the_lines_say_the_unit_of_the_others() {
    let all = sheet(&[PLAIN.as_slice(), &[("1/2\"", 12.7)]].concat(), "PLATE");
    assert_eq!(
        (all.unit, all.kinds.kind),
        (Some(Unit::Mm), Some(SheetKind::Mixed))
    );
    let inch = [("4.000", 101.6), ("2.000", 50.8), ("22 mm", 22.0)];
    let all = sheet(&inch, "PLATE");
    assert_eq!(
        (all.unit, all.kinds.kind),
        (Some(Unit::Inch), Some(SheetKind::Mixed))
    );
    // A line that fits in neither unit: nobody can say it.
    let off = [("100", 100.0), ("60", 60.0), ("1/2\"", 40.0)];
    assert_eq!(sheet(&off, "PLATE").unit, None);
}

#[test]
fn a_size_without_a_sign_changes_its_unit_only_with_a_mark() {
    let all = sheet(&[PLAIN.as_slice(), &[(".500", 12.7)]].concat(), MM);
    let size = one(&all, ".500");
    assert!(near(size.value, 12.7), "{size:?}");
    assert_eq!(size.doubts, [Doubt::TakenIn(Unit::Inch)]);
    assert_eq!(all.kinds.others[0].by, Proof::Line);
    for (text, _) in PLAIN {
        assert!(one(&all, text).sure(), "{all:#?}");
    }
    let bearing = [
        ("4.000", 101.6),
        ("2.000", 50.8),
        ("1.500", 38.1),
        ("22", 22.0),
    ];
    let all = sheet(&bearing, INCH);
    let size = one(&all, "22");
    assert!(near(size.value, 22.0 / 25.4), "{size:?}");
    assert_eq!(size.doubts, [Doubt::TakenIn(Unit::Mm)]);
}

/// Nobody writes a fraction of a mm. Its line proves the inch where it can; where it says nothing, the way of writing does.
#[test]
fn a_fraction_on_a_sheet_in_mm_is_inch_with_a_mark() {
    let (by_line, by_look) = (Doubt::TakenIn(Unit::Inch), Doubt::Fraction);
    for (long, doubt, by) in [
        (12.7, by_line, Proof::Line),
        (33.0, by_look, Proof::Written),
    ] {
        let all = sheet(&[PLAIN.as_slice(), &[("1/2", long)]].concat(), MM);
        let size = one(&all, "1/2");
        assert!(near(size.value, 12.7), "{size:?}");
        assert!(size.doubts.contains(&doubt), "{size:?}");
        assert_eq!(all.kinds.kind, Some(SheetKind::Mixed), "{all:#?}");
        let [other] = all.kinds.others.as_slice() else {
            panic!("{:?}", all.kinds);
        };
        assert_eq!((other.unit, other.by), (Unit::Inch, by));
        for (text, _) in PLAIN {
            assert!(one(&all, text).sure(), "{all:#?}");
        }
    }
    // No line says a scale: the same.
    let all = sheet(&[("100", 100.0), ("3/8", 61.0)], MM);
    let size = one(&all, "3/8");
    assert!(near(size.value, 9.525), "{size:?}");
    assert!(size.doubts.contains(&Doubt::Fraction), "{size:?}");
}

/// Many fractions do not outvote the sheet: they are no numbers in mm that ask for its unit.
#[test]
fn fractions_do_not_vote_about_the_unit_of_the_others() {
    let more = [("1/2", 12.7), ("3/4", 19.05), ("1 1/4", 31.75)];
    let all = sheet(&[PLAIN.as_slice(), &more].concat(), MM);
    for (text, mm) in more {
        let size = one(&all, text);
        assert!(near(size.value, mm), "{size:?}");
        assert_eq!(size.doubts, [Doubt::TakenIn(Unit::Inch)]);
    }
    for (text, _) in PLAIN {
        assert!(one(&all, text).sure(), "{all:#?}");
    }
}

#[test]
fn a_fraction_whose_line_fits_in_mm_stays_in_mm() {
    let all = sheet(&[PLAIN.as_slice(), &[("12 1/2", 12.5)]].concat(), MM);
    let size = one(&all, "12 1/2");
    assert!(size.sure() && near(size.value, 12.5), "{size:?}");
    // Fractions alone agree with each other in any unit: that proves nothing.
    let all = sheet(&[("1 1/2", 38.1), ("3/4", 19.05), ("1/2", 12.7)], MM);
    for size in &all.sizes {
        assert!(!size.doubts.is_empty(), "{size:?}");
    }
}

/// A .500 can be a careless mm: it keeps the unit of the sheet, with a mark, as long as no line says more.
#[test]
fn a_point_without_a_zero_is_no_fraction() {
    let all = sheet(&[("100", 100.0), (".500", 61.0)], MM);
    let size = one(&all, ".500");
    assert!(near(size.value, 0.5), "{size:?}");
    assert!(
        size.doubts.contains(&Doubt::LooksLike(Unit::Inch)),
        "{size:?}"
    );
}

/// As many lines fit in mm as in inches: each number asks, and the kind is open.
#[test]
fn two_readings_that_fit_as_well_are_a_question() {
    let half = [
        ("100", 100.0),
        ("60", 60.0),
        ("2.000", 50.8),
        (".500", 12.7),
    ];
    for words in [MM, INCH] {
        let all = sheet(&half, words);
        assert!(all.kinds.is_open && all.kinds.kind.is_none(), "{all:#?}");
        let asks = |d: &Doubt| matches!(d, Doubt::WhichUnit | Doubt::DoesNotFit);
        for size in &all.sizes {
            assert!(size.doubts.iter().any(asks), "{size:?}");
        }
    }
}

/// What is bought says nothing about the unit of a sheet.
#[test]
fn a_thread_or_a_note_makes_no_mixed_sheet() {
    for (words, note, kind) in [
        (MM, "4X 1/4-20 UNC", SheetKind::Mm),
        (MM, "PLUG WITH 1/8 NPT", SheetKind::Mm),
        (MM, "MAKE FROM 1/2\" BAR STOCK", SheetKind::Mm),
        (MM, "USE A 1/4\" DRILL", SheetKind::Mm),
        (INCH, "4X M6", SheetKind::Inch),
        (INCH, "FITS 22 MM BEARING", SheetKind::Inch),
    ] {
        let sizes: Vec<(String, f64)> = match kind {
            SheetKind::Inch => vec![("4.000".into(), 101.6), ("2.000".into(), 50.8)],
            _ => vec![("100".into(), 100.0), ("60".into(), 60.0)],
        };
        let mut out = text(words, 60.0, 40.0) + &text(note, 330.0, 200.0);
        for (i, (number, mm)) in sizes.iter().enumerate() {
            out += &length(number, 60.0, 350.0 - 60.0 * i as f64, 2.0 * mm);
        }
        let all = sizes_of(&with(&out));
        assert_eq!(all.kinds.kind, Some(kind), "{note}: {all:#?}");
    }
}

/// A person who chose mm for a sheet that says inches has the last word: nothing is turned back.
#[test]
fn the_choice_against_the_sheet_is_kept() {
    let mut out = text(INCH, 60.0, 40.0);
    for (i, (number, mm)) in [("4.000", 101.6), ("2.000", 50.8)].iter().enumerate() {
        out += &length(number, 60.0, 350.0 - 60.0 * i as f64, 2.0 * mm);
    }
    let page = with(&out).read().unwrap();
    let all = page.sizes_in(Some(Unit::Mm)).unwrap();
    assert!(all.sizes.iter().all(|s| s.sure()), "{all:#?}");
    assert!(near(one(&all, "4.000").value, 4.0));
}

/// A hole and its depth, or a counterbore, where one or both name a unit: each has the one that it names, without a mark. A number
/// that names none behind one that does is a question: it can be meant in both.
#[test]
fn a_depth_and_a_counterbore_have_the_unit_that_they_name() {
    let others = |said: &str| {
        let out = leader(said, 150.0, 180.0, 12.7);
        let all = sheet_with(&out);
        let round = all.sizes.iter().find(|s| s.kind == Kind::Diameter);
        let round = round.expect("a hole").clone();
        let named = all.kinds.others.iter();
        let named: Vec<String> = named.map(|o| format!("{} {}", o.text, o.unit)).collect();
        (round, named)
    };
    let (hole, named) = others("\\33012.7 X .375\" DEEP");
    assert!(hole.sure() && near(hole.value, 12.7), "{hole:?}");
    assert_eq!(named, [".375\" DEEP inch"]);
    for (said, text) in [
        ("\\3301/2\" X 9 MM DEEP", vec!["\u{d8}1/2\" inch"]),
        (
            "\\3301/2\" X 3/8\" DEEP",
            vec!["\u{d8}1/2\" inch", "3/8\" DEEP inch"],
        ),
        (
            "C'BORE \\330.500\" X .25 IN DEEP",
            vec!["\u{d8}.500\" inch", ".25 IN DEEP inch"],
        ),
    ] {
        let (hole, named) = others(said);
        assert!(near(hole.value, 12.7), "{said}: {hole:?}");
        assert!(hole.doubts.is_empty(), "{said}: {hole:?}");
        assert_eq!(named, text, "{said}");
    }
    let (hole, _) = others("\\3301/2\" X 9 DEEP");
    assert_eq!(hole.doubts, [Doubt::OtherUnit(Unit::Inch)]);
}

/// The doubts of the only note.
fn depth(all: &Sizes) -> Vec<Doubt> {
    let [note] = all.notes.as_slice() else {
        panic!("{all:#?}");
    };
    note.doubts.clone()
}

/// The unit of a hole was taken from its line or from its way of writing, or is open. A depth behind it that names no unit stays in
/// the unit of the sheet, and asks too.
#[test]
fn a_depth_without_a_unit_asks_when_the_unit_of_its_hole_does() {
    let by_line = || Doubt::TakenIn(Unit::Inch);
    for (said, wide, value, its) in [
        (".500 X .25 DEEP", 12.7, 12.7, by_line()),
        ("3/8 X .5 DEEP", 9.525, 9.525, by_line()),
        ("3/8 X .5 DEEP", 14.0, 9.525, Doubt::Fraction),
        // No line says more: it stays in mm.
        (".500 X .25 DEEP", 17.0, 0.5, Doubt::LooksLike(Unit::Inch)),
    ] {
        let all = sheet_with(&leader(&format!("\\330{said}"), 200.0, 130.0, wide));
        let hole = all.sizes.iter().find(|s| s.kind == Kind::Diameter);
        let hole = hole.expect("a hole");
        assert!(near(hole.value, value), "{said}: {hole:?}");
        assert!(hole.doubts.contains(&its), "{said}: {hole:?}");
        assert_eq!(depth(&all), [Doubt::DepthUnit], "{said}");
    }
    // Some lines fit in mm and as many in inches: the hole asks, and so does its depth.
    let mut open = text(MM, 60.0, 40.0) + &leader("\\330.500 X .25 DEEP", 200.0, 130.0, 12.7);
    let lines = [("100", 100.0), ("60", 60.0), ("2.000", 50.8)];
    for (i, (number, mm)) in lines.iter().enumerate() {
        open += &length(number, 60.0, 360.0 - 45.0 * i as f64, 2.0 * mm);
    }
    let open = sizes_of(&with(&open));
    assert!(open.kinds.is_open, "{open:#?}");
    assert_eq!(depth(&open), [Doubt::DepthUnit]);
}

/// A depth that names its unit, and one behind a hole in the unit of the sheet.
#[test]
fn a_depth_asks_nothing_when_its_unit_is_known() {
    for said in [
        ".500 X .25\" DEEP",
        ".500 X 6 MM DEEP",
        "12.7 X 6 DEEP",
        "1/2\" X .25\" DEEP",
    ] {
        let all = sheet_with(&leader(&format!("\\330{said}"), 200.0, 130.0, 12.7));
        assert!(depth(&all).is_empty(), "{said}: {all:#?}");
    }
}
