//! What real scans have and clean drawings have not: a made-up sheet for each fault that was found on them (#163). What is on the
//! sheets stands in common/faulty.rs. Original code.
#![cfg(feature = "picture")]

mod common;
#[path = "common/faulty.rs"]
mod faulty;
#[path = "common/worn.rs"]
mod worn;

use faulty::{End, FACES, Made, length, made, print};
use pdf2sc_reader::scan::Shot;
use pdf2sc_reader::sizes::{Doubt, Size, Sizes, Unit};
use worn::{painted, worn};

/// The sheet, painted and worn, as it is read.
fn read(of: &Made, dpi: f64, look: &str) -> Sizes {
    let clean = painted(of.sheet().bytes(), dpi);
    let page = Shot::open(&worn(&clean, look, dpi, 7).png()).and_then(|s| s.read());
    page.and_then(|p| p.sizes_in(Some(Unit::Mm))).unwrap()
}

/// How many of its ten numbers are read right. A wrong one always has a doubt of its own.
fn right(of: &Made, got: &Sizes) -> usize {
    let mut left = of.values();
    for s in &got.sizes {
        match left.iter().position(|v| s.value == Some(*v)) {
            Some(at) => drop(left.remove(at)),
            None => assert!(is_asked(s), "{} {s:?}", of.name),
        }
    }
    10 - left.len()
}

fn is_asked(s: &Size) -> bool {
    s.value.is_none() || s.doubts.iter().any(|d| *d != Doubt::Picture)
}

/// Ten lines of small print stand below ten sizes, whose letters are more than twice as high.
#[test]
fn sizes_are_read_beside_much_small_print() {
    for (name, look) in [("small print", "clean"), ("small print and points", "gray")] {
        let sheet = made(name);
        assert_eq!(right(sheet, &read(sheet, 150.0, look)), 10, "{name}");
    }
}

/// Signs of a script that nobody taught to the reader, as large as the sizes: the report says where they are.
#[test]
fn letters_that_nobody_read_are_named_with_their_place() {
    let mut sheet = made("plain").sheet();
    let quiet = asides(&sheet);
    assert!(!quiet.contains("could not be read"), "{quiet}");
    for x in [520.0, 531.0] {
        let [a, b, c] = [x + 3.5, x + 7.0, x + 9.0];
        sheet.content += &format!("1 w {x} 500 m {a} 508 l {b} 500 l S {x} 508 m {b} 508 l S\n");
        sheet.content += &format!("{a} 508 m {a} 500 l {c} 504 l S\n");
    }
    let said = asides(&sheet);
    let want = "could not be read: at the top right.";
    assert!(said.contains(want), "{said}");
}

/// An old scan in black and white, with sixty specks for each square inch: some are as large as a point.
#[test]
fn sizes_are_read_among_specks() {
    for (name, dpi, least) in [
        ("plain", 200.0, 7),
        ("small print and points", 300.0, 7),
        ("slashes", 200.0, 8),
    ] {
        let sheet = made(name);
        assert!(right(sheet, &read(sheet, dpi, "specks")) >= least, "{name}");
    }
}

/// With far too many of them it is refused, and the sentence says what to do.
#[test]
fn a_scan_that_is_full_of_specks_says_what_to_do() {
    let clean = painted(made("plain").sheet().bytes(), 200.0);
    let scan = clean.specked(9000.0, 200.0, 2, 7);
    let shot = Shot::open(&scan.png());
    let why = shot.and_then(|s| s.read()).err().map(|e| e.to_string());
    assert!(why.is_some_and(|w| w.contains("Scan it again")));
}

/// An A3 sheet at 300 dpi has more pixels than are worked on. Halved, its letters would be 7 pixels high.
#[test]
fn a_large_sheet_is_not_halved() {
    let small = Made {
        size: 5.0,
        ..*made("points without a scale")
    };
    let mut sheet = small.sheet();
    sheet.box_ = "0 0 1190 842";
    let shot = Shot::open(&painted(sheet.bytes(), 300.0).png());
    let page = shot.and_then(|s| s.read()).unwrap();
    assert!(right(&small, &page.sizes_in(Some(Unit::Mm)).unwrap()) >= 9);
}

/// When a shaded picture is taken out, the pieces behind it keep their numbers: a sign that is no letter by its size stays.
#[test]
fn a_tolerance_is_read_below_a_shaded_picture() {
    let mut sheet = made("plain").sheet();
    sheet.content = format!("0.6 w q 1 0 0 1 0 250 cm {FACES} Q\n");
    for (i, number) in ["40", "62", "85", "96"].into_iter().enumerate() {
        let text = format!("{number} \\2610.2");
        let at = [60.0, 400.0 - 60.0 * i as f64];
        sheet.content += &length(&text, at, 200.0, End::Head(7.0, 2.4), 10.0);
    }
    let shot = Shot::open(&painted(sheet.bytes(), 200.0).png());
    let page = shot.and_then(|s| s.read()).unwrap();
    let got = page.sizes_in(Some(Unit::Mm)).unwrap();
    let mut all: Vec<_> = got
        .sizes
        .iter()
        .map(|s| (s.value, s.tolerance.map(|t| t.upper)))
        .collect();
    all.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let want = [40.0, 62.0, 85.0, 96.0].map(|v| (Some(v), Some(0.2)));
    assert_eq!(all, want);
}

/// What the report says besides the sizes.
fn asides(sheet: &common::Sheet) -> String {
    let shot = Shot::open(&painted(sheet.bytes(), 150.0).png());
    let page = shot.and_then(|s| s.read()).unwrap();
    let sizes = page.sizes_in(Some(Unit::Mm)).unwrap();
    let all = page.asides(&sizes).into_iter().map(|a| a.text);
    all.collect::<Vec<_>>().join("\n")
}

/// Heads that are wider than long, slashes, dots, and lines that only end: those ask, as an edge of the part looks the same.
#[test]
fn lines_that_end_without_slim_arrows_have_their_sizes() {
    let wide = Made {
        name: "very wide heads",
        ends: End::Head(3.2, 5.4),
        ..*made("plain")
    };
    let all = [&wide, made("slashes"), made("dots"), made("bare")];
    for (sheet, look) in all.into_iter().zip(["clean", "gray", "noise", "tilt"]) {
        let got = read(sheet, 200.0, look);
        assert!(right(sheet, &got) >= 9, "{}: {got:?}", sheet.name);
        let asks = got.sizes.iter().filter(|s| is_asked(s)).count();
        assert!(sheet.name != "bare" || asks == got.sizes.len(), "{got:?}");
    }
}

/// At 100 dpi the point of small letters has a pixel or two. It is read, or the size asks: 95.6 is never a plain 956.
#[test]
fn a_small_decimal_point_is_read_or_asked_about() {
    let sheet = made("points without a scale");
    for (look, least) in [("clean", 7), ("tilt", 4)] {
        assert!(right(sheet, &read(sheet, 100.0, look)) >= least, "{look}");
    }
}

/// 1 3/4 with small digits above each other: the bar between them is what makes them a fraction.
#[test]
fn a_small_stacked_fraction_is_one_number() {
    let mut sheet = made("plain").sheet();
    sheet.content = String::from("0.6 w 1.4 w 60 180 180 60 re S 0.6 w\n");
    let numbers = [("1", "3", "4"), ("2", "1", "2"), ("3", "5", "8")];
    for (i, (whole, above, below)) in numbers.into_iter().enumerate() {
        let (y, long) = (470.0 - 60.0 * i as f64, [105.0, 150.0, 217.5][i]);
        sheet.content += &length("", [60.0, y], long, End::Head(7.0, 2.4), 10.0);
        let x = 60.0 + long / 2.0;
        sheet.content +=
            &(print(whole, x - 6.0, y + 6.0, 10.0) + &print(above, x + 1.0, y + 10.5, 6.5));
        sheet.content += &print(below, x + 1.0, y + 3.0, 6.5);
        sheet.content += &format!("{} {} m {} {} l S\n", x, y + 9.0, x + 5.6, y + 9.0);
    }
    let shot = Shot::open(&painted(sheet.bytes(), 200.0).png());
    let page = shot.and_then(|s| s.read()).unwrap();
    let got = page.sizes_in(Some(Unit::Inch)).unwrap();
    let mut all: Vec<_> = got.sizes.iter().filter_map(|s| s.value).collect();
    all.sort_by(f64::total_cmp);
    assert_eq!(all, [1.75, 2.5, 3.625], "{got:?}");
}

/// The sheet with these texts drawn in the middle of level lines, and what is read of it.
fn drawn(texts: &[(f64, String)], unit: Unit) -> Sizes {
    let mut sheet = made("plain").sheet();
    sheet.content = String::from("0.6 w 1.4 w 420 60 120 60 re S 0.6 w\n");
    for (i, (long, text)) in texts.iter().enumerate() {
        let y = 480.0 - 50.0 * i as f64;
        sheet.content += &length("", [60.0, y], *long, End::Head(7.0, 2.4), 10.0);
        let [x, y] = [60.0 + long / 2.0 - 6.0, y + 3.0];
        sheet.content += &format!("q 1 0 0 1 {x} {y} cm {text} Q\n");
    }
    let shot = Shot::open(&painted(sheet.bytes(), 200.0).png());
    let page = shot.and_then(|s| s.read()).unwrap();
    page.sizes_in(Some(unit)).unwrap()
}

fn values(got: &Sizes) -> Vec<f64> {
    let mut all: Vec<_> = got.sizes.iter().filter_map(|s| s.value).collect();
    all.sort_by(f64::total_cmp);
    all
}

/// 1/8 as one small sign, as printers set it: its digits touch the slanted bar, and no upright cut parts them.
#[test]
fn a_small_fraction_with_a_slanted_bar_is_cut_along_the_bar() {
    let small = |whole: &str, above: &str, below: &str| {
        let x = if whole.is_empty() { 0.0 } else { 7.4 };
        let foot = x + 3.4 * above.len() as f64 - 1.6;
        let bar = format!("0.8 w {} 0 m {} 7.2 l S\n", foot, foot + 4.4);
        print(whole, 0.0, 0.0, 10.0)
            + &print(above, x, 2.9, 6.0)
            + &bar
            + &print(below, foot + 2.7, 0.0, 6.0)
    };
    let all = [
        ("", "1", "8"),
        ("", "3", "4"),
        ("1", "1", "2"),
        ("2", "5", "8"),
    ];
    let mut texts: Vec<_> = all.map(|(w, a, b)| small(w, a, b)).into();
    // The other numbers of the sheet say how high its letters are.
    texts.extend(["12", "24", "36", "48"].map(|n| print(n, 0.0, 0.0, 10.0)));
    let long = (0..8).map(|i| 110.0 + 37.0 * i as f64);
    let got = drawn(&long.zip(texts).collect::<Vec<_>>(), Unit::Inch);
    let want = [0.125, 0.75, 1.5, 2.625, 12.0, 24.0, 36.0, 48.0];
    assert_eq!(values(&got), want, "{got:?}");
    let mut small = got.sizes.iter().filter(|s| s.text.contains('/'));
    assert!(small.all(is_asked), "{got:?}");
}

/// A worn point is a ragged spot. It is read, or the size asks: 2.75 is never a plain 275.
#[test]
fn a_worn_decimal_point_is_read_and_asks() {
    let spot = |x: f64| {
        let [a, b, c, d] = [x, x + 0.9, x + 1.6, x + 2.3];
        format!("{a} 0 m {a} 2.2 l {b} 1.1 l {c} 2.4 l {d} 0.9 l {c} 0 l f\n")
    };
    let number = |before: &str, after: &str| {
        let x = 5.56 * before.len() as f64;
        print(before, 0.0, 0.0, 10.0) + &spot(x + 0.6) + &print(after, x + 3.6, 0.0, 10.0)
    };
    let texts = [("2", "75"), ("4", "25"), ("", "625"), ("3", "50")];
    let texts = texts.map(|(a, b)| number(a, b));
    let long = [150.0, 210.0, 100.0, 180.0];
    let got = drawn(&long.into_iter().zip(texts).collect::<Vec<_>>(), Unit::Inch);
    assert_eq!(values(&got), [0.625, 2.75, 3.5, 4.25], "{got:?}");
    assert!(got.sizes.iter().all(is_asked), "{got:?}");
}

/// A speck beside one number looks like the mark of a foot, and the sheet is not in feet for that. When many have it, it is.
#[test]
fn one_mark_of_a_foot_is_not_the_unit_of_a_scan() {
    let numbers = made("plain").numbers;
    for (marked, foreign) in [(1, None), (10, Some("feet"))] {
        let mut sheet = made("plain").sheet();
        sheet.content = String::from("0.6 w 1.4 w 60 180 180 60 re S 0.6 w\n");
        for (i, number) in numbers.iter().enumerate() {
            let mark = if i < marked { "'" } else { "" };
            let at = [[50.0, 320.0][i % 2], 480.0 - 45.0 * (i / 2) as f64];
            let long = 2.0 * number.parse::<f64>().unwrap();
            let text = format!("{number}{mark}");
            sheet.content += &length(&text, at, long, End::Head(7.0, 2.4), 10.0);
        }
        let shot = Shot::open(&painted(sheet.bytes(), 200.0).png());
        let page = shot.and_then(|s| s.read()).unwrap();
        let marks = page.texts.iter().filter(|t| t.text.contains('\'')).count();
        assert!(marks >= marked.min(5), "{:?}", page.texts);
        assert_eq!(page.sizes_in(None).unwrap().foreign, foreign);
    }
}
