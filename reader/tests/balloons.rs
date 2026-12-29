//! Circles of an inspection plan and their lines are no rules of a table (#64). Original code.

mod common;

use common::drawn::{leader, length, one, others_are_sure, read, round, two};
use common::{Sheet, text, with};
use pdf2sc_reader::sizes::{About, Sizes, Why};

fn balloon(x: f64, y: f64, r: f64, n: &str) -> String {
    round(x, y, r) + &text(n, x - 2.6 * n.len() as f64, y - 3.5)
}

/// Length with text above its unbroken line (no gap), so `no_cells` alone cannot rescue it from a false table.
fn over_line(number: &str, x: f64, y: f64, long: f64, ext_down: f64) -> String {
    let end = x + long;
    let head = |px: f64, way: f64| {
        let back = px - 7.0 * way;
        format!("{px} {y} m {back} {} l {back} {} l f\n", y + 1.2, y - 1.2)
    };
    let mut out = format!("{x} {y} m {end} {y} l S\n");
    for at in [x, end] {
        out += &format!("{at} {} m {at} {} l S\n", y - ext_down, y + 4.0);
    }
    out += &(head(x, -1.0) + &head(end, 1.0));
    out + &text(number, x + long / 2.0 - 2.5 * number.len() as f64, y + 3.0)
}

fn plate_with_balloons(with_balloons: bool) -> Sizes {
    // View: 120 x 60 mm -> 240 x 120 pt at (80, 120)..(320, 240).
    // Without balloons, only 3 horizontal lines touch vertical ones (y=120, y=155, y=240 -> rows = 3 < 4), so no table.
    let mut s = "80 120 240 120 re S\n".to_string();
    s += &over_line("120", 80.0, 95.0, 240.0, 25.0);
    s += &over_line("40", 80.0, 155.0, 80.0, 35.0);
    s += &leader("\\33020", 220.0, 195.0, 20.0);
    s += &text("M6", 270.0, 145.0);
    if with_balloons {
        // Balloons with horizontal shelves and vertical legs touching the view / dimension lines:
        // Without filtering balloon lines, `rows` rises from 3 to 6 (>= 4) and `inside` >= 6.
        s += &balloon(110.0, 195.0, 8.0, "1");
        s += "118 195 m 130 195 l S 130 195 m 130 120 l S\n";
        s += &balloon(175.0, 215.0, 8.0, "2");
        s += "183 215 m 195 215 l S 195 215 m 195 240 l S\n";
        s += &balloon(240.0, 170.0, 8.0, "3");
        s += "248 170 m 260 170 l S 260 170 m 260 120 l S\n";
        // Balloon 4 has a crossbar inside its circle and a straight horizontal line to the left view edge.
        s += &balloon(110.0, 175.0, 8.0, "4");
        s += "102 175 m 80 175 l S\n";
    }
    read(&s)
}

#[test]
fn circles_and_their_leaders_are_no_rules_of_a_table() {
    let plain = plate_with_balloons(false);
    others_are_sure(&plain);
    assert!(one(&plain, "120").sure());
    assert!(one(&plain, "40").sure());
    assert!(one(&plain, "Ø20").sure());
    assert!(plain.notes.iter().any(|n| n.text == "M6"));

    let with_plan = plate_with_balloons(true);
    others_are_sure(&with_plan);
    assert_eq!(with_plan.plan, Some(4), "{with_plan:#?}");
    assert!(
        !with_plan.left.iter().any(|l| l.why == Why::Table),
        "{:#?}",
        with_plan.left
    );
    for name in ["120", "40", "Ø20"] {
        let s = one(&with_plan, name);
        assert!(s.sure(), "{name}: {:?}", s.doubts);
    }
    assert!(
        with_plan
            .notes
            .iter()
            .any(|n| n.about == About::Thread && n.text == "M6")
    );
}

#[test]
fn a_view_with_three_sizes_and_balloons_is_no_table() {
    // 4 horizontal lines x 3 vertical lines already form a grid, but only 3 texts are inside (< 6).
    // Adding 3 balloons inside must not push `inside` to 6 and turn the view into a table.
    let mut s = "80 120 240 120 re S\n".to_string();
    s += "80 160 m 320 160 l S 80 200 m 320 200 l S 160 120 m 160 240 l S\n";
    s += &over_line("30", 100.0, 140.0, 60.0, 20.0);
    s += &over_line("40", 100.0, 180.0, 80.0, 20.0);
    s += &text("M8", 240.0, 210.0);
    s += &balloon(200.0, 140.0, 8.0, "1");
    s += &balloon(240.0, 140.0, 8.0, "2");
    s += &balloon(280.0, 140.0, 8.0, "3");
    let all = read(&s);
    others_are_sure(&all);
    assert_eq!(all.plan, Some(3), "{all:#?}");
    assert!(
        !all.left.iter().any(|l| l.why == Why::Table),
        "{:#?}",
        all.left
    );
    assert!(one(&all, "30").sure());
    assert!(one(&all, "40").sure());
    assert!(all.notes.iter().any(|n| n.text == "M8"));
}

#[test]
fn balloons_inside_a_crowded_view_keep_the_inspection_plan() {
    // A crowded view with >= 6 arrow tips and >= 6 texts inside, plus an inspection plan whose balloon 2 sits inside it.
    let mut s = "80 120 260 160 re S\n".to_string();
    s += "80 160 m 340 160 l S 80 200 m 340 200 l S 180 120 m 180 280 l S\n";
    for (i, (v, y)) in ["25", "35", "45", "55"]
        .into_iter()
        .zip([135.0, 175.0, 215.0, 255.0])
        .enumerate()
    {
        let long = 50.0 + 20.0 * i as f64;
        s += &length(v, 100.0, y, long);
    }
    s += &text("M6", 280.0, 140.0);
    s += &text("M8", 280.0, 180.0);
    s += &balloon(420.0, 200.0, 8.0, "1");
    s += &balloon(260.0, 240.0, 8.0, "2");
    s += &balloon(460.0, 200.0, 8.0, "3");
    let all = read(&s);
    others_are_sure(&all);
    assert_eq!(all.plan, Some(3), "{all:#?}");
    assert!(one(&all, "25").sure());
}

#[test]
fn a_real_table_with_circled_numbers_stays_a_table() {
    // 4 rows x 3 columns BOM table at bottom-left, with circled item numbers 1, 2, 3 in column 1.
    let mut s = String::new();
    for r in 0..=4 {
        let y = 100.0 + 20.0 * f64::from(r);
        s += &format!("60 {y} m 300 {y} l S\n");
    }
    for c in [60.0, 110.0, 200.0, 300.0] {
        s += &format!("{c} 100 m {c} 180 l S\n");
    }
    s += &text("ITEM", 68.0, 166.0);
    s += &text("PART", 120.0, 166.0);
    s += &text("MATL", 210.0, 166.0);
    for (i, (part, matl)) in [("101", "STEEL"), ("102", "BRASS"), ("103", "ALUM")]
        .into_iter()
        .enumerate()
    {
        let y = 146.0 - 20.0 * f64::from(i as u32);
        s += &balloon(85.0, y + 3.5, 7.0, &(i + 1).to_string());
        s += &text(part, 120.0, y);
        s += &text(matl, 210.0, y);
    }
    let all = read(&s);
    others_are_sure(&all);
    assert_eq!(all.plan, None, "BOM items must not form an inspection plan");
    assert!(
        all.left
            .iter()
            .any(|l| l.text == "101" && l.why == Why::Table),
        "{:#?}",
        all.left
    );
    assert!(!all.sizes.iter().any(|sz| sz.text == "101"));
}

/// A list of screws with a rule around each cell: circled numbers, and what each of them is.
fn small_list(heads: bool) -> String {
    let rows = if heads { 4 } else { 3 };
    let mut s = String::new();
    for r in 0..=rows {
        let y = 100.0 + 32.0 * f64::from(r);
        s += &format!("60 {y} m 90 {y} l S 90 {y} m 170 {y} l S\n");
    }
    for c in [60.0, 90.0, 170.0] {
        for r in 0..rows {
            let y = 100.0 + 32.0 * f64::from(r);
            s += &format!("{c} {y} m {c} {} l S\n", y + 32.0);
        }
    }
    for (i, said) in ["\\3308", "M8", "M6"].into_iter().enumerate() {
        let y = 116.0 + 32.0 * i as f64;
        s += &balloon(75.0, y, 8.0, &(3 - i).to_string());
        s += &text(said, 100.0, y - 3.5);
    }
    if heads {
        s += &(text("NO", 66.0, 208.5) + &text("SCREW", 100.0, 208.5));
    }
    s
}

#[test]
fn a_small_table_with_circled_numbers_stays_a_table() {
    for heads in [false, true] {
        let all = read(&small_list(heads));
        others_are_sure(&all);
        assert_eq!(all.plan, None, "{heads}");
        assert_eq!(all.sizes.len(), 2, "{heads}: {:#?}", all.sizes);
        assert!(all.notes.is_empty(), "{heads}: {:#?}", all.notes);
        for name in ["M6", "M8", "Ø8", "1", "2", "3"] {
            let mut of = all.left.iter().filter(|l| l.text == name);
            assert!(
                of.any(|l| l.why == Why::Table),
                "{heads} {name}: {:#?}",
                all.left
            );
        }
    }
}

#[test]
fn a_rotated_sheet_with_balloon_leaders_is_no_table() {
    let mut s = two();
    s += "80 120 240 120 re S\n";
    s += &over_line("120", 80.0, 95.0, 240.0, 25.0);
    s += &over_line("40", 80.0, 155.0, 80.0, 35.0);
    s += &text("M6", 270.0, 145.0);
    s += &balloon(110.0, 195.0, 8.0, "1");
    s += "118 195 m 130 195 l S 130 195 m 130 120 l S\n";
    s += &balloon(175.0, 215.0, 8.0, "2");
    s += "183 215 m 195 215 l S 195 215 m 195 240 l S\n";
    s += &balloon(240.0, 170.0, 8.0, "3");
    s += "248 170 m 260 170 l S 260 170 m 260 120 l S\n";
    s += &balloon(110.0, 175.0, 8.0, "4");
    s += "102 175 m 80 175 l S\n";
    let sheet = Sheet {
        page: "/Rotate 90",
        ..with(&s)
    };
    let all = sheet.read().unwrap().sizes().unwrap();
    others_are_sure(&all);
    assert_eq!(all.plan, Some(4), "{all:#?}");
    assert!(!all.left.iter().any(|l| l.why == Why::Table));
    assert!(one(&all, "120").sure());
    assert!(one(&all, "40").sure());
}

#[test]
fn stroke_circles_and_crossbars_are_no_rules_of_a_table() {
    use std::f64::consts::TAU;
    let mut s = "80 120 240 120 re S\n".to_string();
    s += &over_line("40", 80.0, 155.0, 80.0, 35.0);
    s += &text("M6", 270.0, 145.0);
    // 8-sided stroke circles with horizontal crossbars and shelf+leg leaders.
    for (i, (cx, cy, lx, ty)) in [
        (110.0, 195.0, 130.0, 120.0),
        (180.0, 210.0, 200.0, 240.0),
        (250.0, 180.0, 270.0, 120.0),
        (285.0, 210.0, 300.0, 240.0),
    ]
    .into_iter()
    .enumerate()
    {
        let r = 9.0;
        for k in 0..8 {
            let (a, b) = (TAU * k as f64 / 8.0, TAU * (k + 1) as f64 / 8.0);
            s += &format!(
                "{:.2} {:.2} m {:.2} {:.2} l S\n",
                cx + r * a.cos(),
                cy + r * a.sin(),
                cx + r * b.cos(),
                cy + r * b.sin()
            );
        }
        s += &format!("{:.2} {cy} m {:.2} {cy} l S\n", cx - r, cx + r);
        s += &format!(
            "{:.2} {cy} m {lx} {cy} l S {lx} {cy} m {lx} {ty} l S\n",
            cx + r
        );
        s += &text(&(i + 1).to_string(), cx - 2.6, cy - 3.5);
    }
    let all = read(&s);
    others_are_sure(&all);
    assert!(
        !all.left.iter().any(|l| l.why == Why::Table),
        "{:#?}",
        all.left
    );
    assert!(one(&all, "40").sure());
    assert!(all.notes.iter().any(|n| n.text == "M6"));
}
