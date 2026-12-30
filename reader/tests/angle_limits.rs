//! Angles with limits in degrees and minutes, as text and with signs that are drawn (#301). All sheets are made here.
//! Original code.

mod common;

use common::drawn::{round, sizes_of};
use common::{text, with};
use pdf2sc_reader::sizes::{Kind, Sizes};

/// Two edges with 30 degrees between them, and a round line with an arrow at each end.
fn wedge() -> String {
    let (x, y, r) = (100.0_f64, 100.0_f64, 150.0_f64);
    let at = |deg: f64, r: f64| {
        let t = deg.to_radians();
        [x + r * t.cos(), y + r * t.sin()]
    };
    let [ex, ey] = at(30.0, 230.0);
    let mut out = format!("{x} {y} m 330 {y} l S\n{x} {y} m {ex} {ey} l S\n");
    let k = 4.0 / 3.0 * (30.0_f64.to_radians() / 4.0).tan() * r;
    let (a, b) = (at(0.0, r), at(30.0, r));
    let (s, c) = 30.0_f64.to_radians().sin_cos();
    out += &format!(
        "{} {} m {} {} {} {} {} {} c S\n",
        a[0],
        a[1],
        a[0],
        a[1] + k,
        b[0] + k * s,
        b[1] - k * c,
        b[0],
        b[1]
    );
    for (deg, way) in [(0.0, 1.0), (30.0, -1.0)] {
        let tip = at(deg, r);
        let back = deg + way * 2.7;
        let (p, q) = (at(back, r + 1.2), at(back, r - 1.2));
        out += &format!(
            "{} {} m {} {} l {} {} l f\n",
            tip[0], tip[1], p[0], p[1], q[0], q[1]
        );
    }
    out
}

fn read(said: &str) -> Sizes {
    sizes_of(&with(&(wedge() + &text(said, 252.0, 136.0))))
}

fn angle(all: &Sizes, said: &str) -> (f64, [f64; 2], bool) {
    let mut found = all.sizes.iter().filter(|s| s.kind == Kind::Angle);
    let size = found.next().unwrap_or_else(|| panic!("{said}: {all:#?}"));
    let own = size.tolerance.unwrap_or_else(|| panic!("{said}: {size:?}"));
    let value = size.value.unwrap_or_else(|| panic!("{said}: {size:?}"));
    (value, [own.upper, own.lower], size.doubts.is_empty())
}

#[test]
fn an_angle_has_limits_in_degrees_and_minutes() {
    let minutes = 1.0 / 60.0;
    for (said, value, upper, lower) in [
        ("30\\260 \\2611\\260", 30.0, 1.0, -1.0),
        ("30\\260 \\261.5 DEG", 30.0, 0.5, -0.5),
        ("30\\260 +1\\260 -2\\260", 30.0, 1.0, -2.0),
        ("30\\260+1\\260-2\\260", 30.0, 1.0, -2.0),
        ("30\\260 +0\\260 -0\\26030'", 30.0, 0.0, -0.5),
        ("30\\260 \\2610\\26030'", 30.0, 0.5, -0.5),
        ("30\\260 \\26130'", 30.0, 0.5, -0.5),
        ("30\\26015' \\2615'", 30.25, 5.0 * minutes, -5.0 * minutes),
        ("30\\260 TYP", 30.0, f64::NAN, f64::NAN),
    ] {
        let all = read(said);
        if upper.is_nan() {
            assert!(all.sizes[0].tolerance.is_none(), "{said}: {all:#?}");
            continue;
        }
        let (own, limits, sure) = angle(&all, said);
        let near = |a: f64, b: f64| (a - b).abs() < 1e-9;
        assert!(near(own, value), "{said}: {own}");
        assert!(
            near(limits[0], upper) && near(limits[1], lower),
            "{said}: {limits:?}"
        );
        assert!(sure, "{said}: {:?}", all.sizes);
    }
}

/// What cannot be read as limits of an angle stands beside it, and asks. Nothing of it is only a note.
#[test]
fn limits_that_are_no_limits_of_an_angle_ask() {
    for said in [
        "30\\260 \\26175'",
        "30\\260 \\261.5 mm",
        "30\\260 +1\\260 -2\\260 -3\\260",
        "30\\26015' ~5'",
        "30\\260 0.5",
    ] {
        let all = read(said);
        let size = all
            .sizes
            .first()
            .unwrap_or_else(|| panic!("{said}: {all:#?}"));
        assert!(!size.doubts.is_empty(), "{said}: {size:?}");
    }
}

/// A ° as a small round, with its left side at x.
fn degree(x: f64) -> String {
    round(x + 2.0, 142.0, 1.3)
}

/// A ± as three strokes.
fn both_ways(x: f64) -> String {
    let (a, b, m) = (x + 0.7, x + 5.1, x + 2.9);
    format!("{a} 139.6 m {b} 139.6 l S\n{m} 137.6 m {m} 141.8 l S\n{a} 136.2 m {b} 136.2 l S\n")
}

/// Many programs have no letter for these signs and draw them.
#[test]
fn drawn_signs_are_read_as_the_letters_are() {
    let one = text("30", 252.0, 136.0)
        + &degree(263.1)
        + &both_ways(269.9)
        + &text("1\\260", 275.9, 136.0);
    let minutes = text("30", 252.0, 136.0)
        + &degree(263.1)
        + &text("15'", 267.1, 136.0)
        + &both_ways(282.9)
        + &text("5'", 288.9, 136.0);
    for (sheet, value, limit) in [(one, 30.0, 1.0), (minutes, 30.25, 5.0 / 60.0)] {
        let all = sizes_of(&with(&(wedge() + &sheet)));
        let (own, [upper, lower], sure) = angle(&all, "drawn");
        assert!((own - value).abs() < 1e-9, "{own}");
        assert!((upper - limit).abs() < 1e-9 && (lower + limit).abs() < 1e-9);
        assert!(sure, "{:?}", all.sizes);
    }
}
