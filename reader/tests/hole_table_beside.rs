//! What a sheet says beside a table of holes (#201), in more columns, at the circles or about the whole file, on a made-up sheet:
//! none of it gets lost. Original code.

mod common;

use common::drawn::{arm, length, round, sizes_of, strokes};
use common::holes::{HEADS, ORIGIN, ROWS, Row, origin, plate, table};
use common::{text, with};
use pdf2sc_reader::sizes::{Doubt, Holes, Kind, Size, Sizes};

/// One more column of the table: its head and its cells, those of the rows from the first one on.
fn column(x: f64, cells: &[&str]) -> String {
    let at = |(i, said): (usize, &&str)| text(said, x, 280.0 - 16.0 * i as f64);
    cells.iter().enumerate().map(at).collect()
}

fn read(rows: &[Row], more: &str) -> Sizes {
    sizes_of(&with(&(plate() + &origin() + &table(HEADS, rows) + more)))
}

fn holes(rows: &[Row], more: &str) -> Option<Holes> {
    read(rows, more).holes
}

fn named(names: [&'static str; 4]) -> [Row<'static>; 4] {
    let mut rows = ROWS;
    rows.iter_mut().zip(names).for_each(|(r, n)| r[0] = n);
    rows
}

fn round_ones(all: &Sizes) -> Vec<&Size> {
    let its = all.sizes.iter();
    its.filter(|s| s.kind == Kind::Diameter).collect()
}

/// An arrow at a circle that is drawn already, from its right side.
fn arrow(x: f64, y: f64, r: f64) -> String {
    arm(x, y, r).replace(&round(x, y, r), "")
}

#[test]
fn a_thread_in_one_more_column_is_not_lost() {
    let threads = ["TYPE", "M6", "M8", "M10", "M12"];
    let as_names = named(["M6", "M8", "M10", "M12"]);
    assert!(holes(&ROWS, "").is_some());
    // Between the name and X: the thread is the nearest one to X.
    let left = column(395.0, &["HOLE", "A", "B", "C", "D"]);
    assert_eq!(holes(&as_names, &left), None);
    // It stands where the name should be.
    assert_eq!(holes(&as_names, ""), None);
    // On the right, whatever its head says, and in one row only.
    for head in ["REMARK", "GEWINDE", ""] {
        let right = column(565.0, &[&[head], &threads[1..]].concat());
        assert_eq!(holes(&ROWS, &right), None, "{head}");
        assert_eq!(holes(&ROWS, &column(565.0, &[head, "", "M6"])), None);
    }
    // Far away: in line with another row, or between the same lines.
    let far = |cells: &[&str]| column(340.0, cells);
    assert_eq!(holes(&ROWS, &far(&["", "M6", "M8"])), None);
    assert!(holes(&ROWS, &far(&["", "M6"])).is_some());
    let ruled = far(&["", "M6"]) + "335 260 m 590 260 l S\n";
    assert_eq!(holes(&ROWS, &ruled), None);
    // Turned, or a word without a number.
    let turned = "BT /F1 10 Tf 0 1 -1 0 570 250 Tm (M6) Tj ET\n";
    assert_eq!(holes(&ROWS, turned), None);
    assert_eq!(holes(&ROWS, &column(560.0, &["", "TAPPED"])), None);
}

#[test]
fn numbers_that_do_not_count_on_are_no_names() {
    assert!(holes(&named(["3", "4", "5", "6"]), "").is_some());
    for names in [["5", "10", "12", "15"], ["2X", "3X", "4X", "5X"]] {
        assert_eq!(holes(&named(names), ""), None, "{names:?}");
    }
}

/// Nobody knows what it says about the hole: the person looks.
#[test]
fn another_word_in_a_row_is_a_doubt_about_its_hole() {
    let all = read(
        &ROWS,
        &column(560.0, &["USE", "THRU", "CABLE", "-", "PI 5B"]),
    );
    assert!(all.holes.is_some());
    let doubts: Vec<_> = round_ones(&all).iter().map(|s| &s.doubts[..]).collect();
    let row = |t: &str| Doubt::Row(t.into());
    assert_eq!(doubts, [&[][..], &[row("CABLE")], &[], &[row("PI 5B")]]);
}

#[test]
fn a_circle_keeps_the_size_that_it_has() {
    let ten = |said: &str| arrow(320.0, 210.0, 10.0) + &text(said, 373.0, 206.5);
    let across = |all: &Sizes| {
        let its = round_ones(all).into_iter();
        let mut its: Vec<_> = its.map(|s| (s.value.unwrap(), s.count)).collect();
        its.sort_by(|a, b| a.partial_cmp(b).unwrap());
        its
    };
    let all = read(&ROWS, &ten("2X \\33010 THRU"));
    assert_eq!(across(&all), [(8.0, 1), (8.0, 1), (10.0, 2)]);
    assert_eq!(all.holes.as_ref().unwrap().off, [""; 0]);
    // It speaks of one hole only: the table gives the other one.
    let all = read(&ROWS, &ten("\\33010"));
    assert_eq!(across(&all), [(8.0, 1), (8.0, 1), (10.0, 1), (10.0, 1)]);
    // Two sizes that differ both stay: the builder asks.
    let mut rows = ROWS;
    rows[1][3] = "\\33010.2";
    let all = read(&rows, &ten("2X \\33010 THRU"));
    let both = [(10.0, 2), (10.2, 1)];
    assert!(both.iter().all(|s| across(&all).contains(s)));
    // What else its row says is asked at the size that counts.
    let all = read(
        &ROWS,
        &(ten("2X \\33010 THRU") + &column(560.0, &["", "", "CABLE"])),
    );
    let asks = round_ones(&all).into_iter().filter(|s| s.count == 2);
    let asks: Vec<_> = asks.flat_map(|s| s.doubts.clone()).collect();
    assert!(asks.contains(&Doubt::Row("CABLE".into())), "{asks:?}");
}

/// The numbers 39 to 42 beside their holes.
fn labels() -> String {
    let at = [
        (160.0, 220.0),
        (330.0, 190.0),
        (330.0, 118.0),
        (160.0, 118.0),
    ];
    let one = |(i, (x, y)): (usize, (f64, f64))| text(&format!("{}", 39 + i), x, y);
    at.into_iter().enumerate().map(one).collect()
}

#[test]
fn a_number_at_a_line_is_no_name_of_a_hole() {
    let rows = named(["39", "40", "41", "42"]);
    let forty = length("40", 280.0, 232.0, 80.0);
    let lengths = |all: &Sizes| {
        let its = all.sizes.iter();
        let its = its.filter(|s| s.kind == Kind::Length && s.text == "40" && !s.points.is_empty());
        its.count()
    };
    let is_named = |all: &Sizes, said: &str| {
        let lost = all.sizes.iter().filter(|s| s.points.is_empty());
        let left = all.left.iter().map(|l| &l.text);
        left.chain(lost.map(|s| &s.text)).any(|t| t == said)
    };
    // The names go, the length beside the hole stays.
    let all = read(&rows, &(labels() + &forty));
    assert_eq!((lengths(&all), all.bare.len()), (3, 0), "{:#?}", all.sizes);
    assert!(!is_named(&all, "40") && !is_named(&all, "41"));
    // No names in the view: a number beside a hole is something else, and is still said.
    let all = read(&rows, &text("41", 330.0, 118.0));
    assert!(all.holes.is_some() && is_named(&all, "41"));
    // Letters are no number.
    let all = read(&ROWS, &text("H3", 330.0, 118.0));
    assert!(all.holes.is_some() && !is_named(&all, "H3"));
}

#[test]
fn a_doubt_about_the_file_is_one_about_each_row() {
    let sheet = with(&(plate() + &origin() + &table(HEADS, &ROWS)));
    let mut page = sheet.read().unwrap();
    (page.font_missing, page.comments_left, page.unsure) = (true, 1, 1);
    let all = page.sizes().unwrap();
    assert!(all.holes.is_some());
    assert_eq!(round_ones(&all).len(), 4);
    for s in &all.sizes {
        for d in [Doubt::FontMissing, Doubt::MoreComments, Doubt::UnsureLines] {
            assert!(s.doubts.contains(&d), "{} {:?}", s.text, s.doubts);
        }
    }
}

#[test]
fn a_hole_at_the_origin_is_no_mark() {
    let [x, y] = ORIGIN;
    let at = |r: f64, more: &str| {
        let own = round(x, y, r) + &text("REF \\(0,0\\)", 212.0, 163.0);
        let all = plate() + "1.2 w " + &own + "0.5 w " + &table(HEADS, &ROWS) + more;
        sizes_of(&with(&all)).holes.expect("a table").radius
    };
    assert!((at(2.0, "") - 2.0).abs() < 0.1);
    // As large as a hole of the table.
    assert_eq!(at(8.0, ""), 0.0);
    // A size, a thread or any other text points at it.
    let up = |said: &str| {
        let head = format!(
            "{x} {} m {} {} l {} {} l f\n",
            y - 2.0,
            x - 1.2,
            y - 9.0,
            x + 1.2,
            y - 9.0
        );
        format!("{x} {} m {x} {} l S\n{head}", y - 2.0, y - 40.0) + &text(said, x - 5.0, y - 52.0)
    };
    for said in ["\\3302", "M2", "PIN"] {
        assert_eq!(at(2.0, &up(said)), 0.0, "{said}");
    }
}

/// They can be a thread or a depth: only the hole of that row asks (#50).
#[test]
fn letters_drawn_as_lines_in_a_row_mark_its_hole() {
    let asking = |more: &str| -> Vec<usize> {
        let all = read(&ROWS, more);
        assert!(all.holes.is_some() && all.drawn.len() == 1, "{all:#?}");
        let is_marked = |s: &Size| s.doubts.contains(&Doubt::DrawnText);
        let its = round_ones(&all).into_iter().enumerate();
        its.filter(|(_, s)| is_marked(s)).map(|(i, _)| i).collect()
    };
    assert_eq!(asking(&strokes("205", 565.0, 248.0)), [1]);
    // Far below the table it is a note.
    assert!(asking(&strokes("205", 565.0, 120.0)).is_empty());
}
