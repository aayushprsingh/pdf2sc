//! The second witness (#301) at the less common ways to give a size: a bent line to the number, an angle, a detail with a scale of
//! its own, a middle line in place of an extension line. Each sheet is drawn here. Original code.

mod common;

use common::drawn::{leader, length, round, two};
use common::{text, with};
use pdf2sc_reader::sizes::witness::{Length, Span, Tie, Way, Witness, both, witness};

fn see(content: &str) -> Witness {
    let page = with(content).read().unwrap();
    witness(&page, &page.sizes().unwrap()).unwrap()
}

fn one<'a>(seen: &'a Witness, number: &str) -> (&'a Tie, &'a Span) {
    let is_it = |t: &&Tie| seen.claims[t.claim].text == number;
    let found: Vec<&Tie> = seen.ties.iter().filter(is_it).collect();
    assert_eq!(found.len(), 1, "{number}: {:#?}", seen.claims);
    (found[0], &seen.spans[found[0].span])
}

fn is_from(span: &Span, from: f64, to: f64) -> bool {
    let mut x = [span.from[0], span.to[0]];
    x.sort_by(f64::total_cmp);
    (x[0] - from).abs() < 1.0 && (x[1] - to).abs() < 1.0
}

/// A head with its tip here, that points along this way of length 1.
fn head([x, y]: [f64; 2], [dx, dy]: [f64; 2]) -> String {
    let [bx, by] = [x - 7.0 * dx, y - 7.0 * dy];
    let [sx, sy] = [-1.2 * dy, 1.2 * dx];
    let [a, b, c, d] = [bx + sx, by + sy, bx - sx, by - sy];
    format!("{x} {y} m {a} {b} l {c} {d} l f\n")
}

/// The number has no room between the arrows, and stands at the end of a bent line from the middle.
#[test]
fn a_bent_line_leads_from_the_number_to_its_place() {
    let mut place = String::from("78 200 m 138 200 l S\n108 200 m 125 235 l 145 235 l S\n");
    for x in [100.0, 116.0] {
        place += &format!("{x} 170 m {x} 204 l S\n");
    }
    place += &(head([100.0, 200.0], [1.0, 0.0]) + &head([116.0, 200.0], [-1.0, 0.0]));
    let seen = see(&(two() + &place + &text("8", 148.0, 231.5)));
    let (tie, span) = one(&seen, "8");
    assert!(is_from(span, 100.0, 116.0), "{span:?}");
    assert!(!span.arms.is_empty());
    assert_eq!(tie.evidence.length, Length::Fits);
}

/// 60 degrees between two edges, with arrows at both ends of the round line.
fn angle(number: &str) -> String {
    let (sin, cos) = 60_f64.to_radians().sin_cos();
    let (x, y, r) = (100.0, 150.0, 60.0);
    let end = [x + r * cos, y + r * sin];
    let k = 4.0 / 3.0 * 15_f64.to_radians().tan() * r;
    let edges = format!(
        "{x} {y} m {} {y} l S\n{x} {y} m {} {} l S\n",
        x + 80.0,
        x + 80.0 * cos,
        y + 80.0 * sin
    );
    let line = format!(
        "{} {y} m {} {} {} {} {} {} c S\n",
        x + r,
        x + r,
        y + k,
        end[0] + k * sin,
        end[1] - k * cos,
        end[0],
        end[1]
    );
    edges
        + &line
        + &head([x + r, y], [0.0, -1.0])
        + &head(end, [-sin, cos])
        + &text(number, x + 58.0, y + 33.0)
}

#[test]
fn an_angle_is_tied_to_its_two_edges() {
    let seen = see(&(two() + &angle("60\\260")));
    let (tie, span) = one(&seen, "60°");
    assert_eq!(span.way, Way::Angle);
    assert!((span.angle.unwrap() - 60.0).abs() < 0.5, "{span:?}");
    assert_eq!(tie.evidence.length, Length::Fits);
}

/// The number says another angle than the one that is drawn.
#[test]
fn an_angle_that_is_drawn_otherwise_is_marked() {
    let seen = see(&(two() + &angle("45\\260")));
    let (tie, _) = one(&seen, "45°");
    assert_eq!(tie.evidence.length, Length::Off);
    assert!(!tie.unsure.is_empty());
}

/// A detail is drawn four times as large as the sheet: its sizes agree with each other on a scale of their own.
#[test]
fn a_detail_has_its_own_scale() {
    let edge = |x: f64, long: f64| format!("{x} 90 {long} 70 re S\n");
    let detail = edge(300.0, 160.0)
        + &length("20", 300.0, 190.0, 160.0)
        + &length("7", 300.0, 170.0, 56.0)
        + &text("DETAIL A SCALE 4:1", 320.0, 70.0);
    let main = "60 250 200 60 re S\n".to_owned();
    let more = length("15", 60.0, 230.0, 30.0);
    let seen = see(&(two() + &main + &more + &detail));
    assert!(!seen.not_to_scale);
    assert!((seen.scale.unwrap().0 - 0.5).abs() < 0.002);
    assert_eq!(seen.details.len(), 1, "{:?}", seen.details);
    assert!((seen.details[0] - 0.125).abs() < 0.001);
    for (number, to) in [("20", 460.0), ("7", 356.0)] {
        let (tie, span) = one(&seen, number);
        assert!(is_from(span, 300.0, to), "{number}: {span:?}");
        assert_eq!(tie.evidence.length, Length::Fits, "{number}");
    }
}

/// From an edge to the middle of a hole: the middle line itself runs up to the arrow.
#[test]
fn a_middle_line_can_be_the_extension_line() {
    let hole = common::drawn::round(180.0, 130.0, 12.0);
    let plate = "100 90 160 80 re S\n";
    let middle = "[12 3 3 3] 0 d 180 105 m 180 208 l S [] 0 d\n";
    let edge = "100 173 m 100 208 l S\n";
    let line = "100 200 m 180 200 l S\n".to_owned()
        + &head([100.0, 200.0], [-1.0, 0.0])
        + &head([180.0, 200.0], [1.0, 0.0])
        + &text("40", 135.0, 203.0);
    let seen = see(&(two() + &hole + plate + middle + edge + &line));
    let (tie, span) = one(&seen, "40");
    assert!(is_from(span, 100.0, 180.0), "{span:?}");
    assert!(tie.unsure.is_empty(), "{:?}", tie.unsure);
    // Points from the top of the paper: the middle of the hole is at 270, the corner of the plate at 230.
    let mut feet = span.feet;
    feet.sort_by(|a, b| a[0].total_cmp(&b[0]));
    assert!((feet[0][1] - 230.0).abs() < 2.0, "{feet:?}");
    assert!((feet[1][1] - 270.0).abs() < 2.0, "{feet:?}");
}

/// A counterbore alone on a sheet: its leader shows the large round, and the number is that of the hole in it. No other size says the
/// scale, so that nothing tells which of the two rounds it is: it must be marked. With a scale the length tells it.
#[test]
fn a_leader_to_two_rounds_with_one_middle_is_marked_without_a_scale() {
    let holes = leader("\\33010", 120.0, 200.0, 20.0) + &round(120.0, 200.0, 10.0);
    let marks = |content: &str| {
        let page = with(content).read().unwrap();
        let sizes = page.sizes().unwrap();
        let seen = witness(&page, &sizes).unwrap();
        let all = both(&sizes, &seen).into_iter();
        let its = all.filter(|j| seen.claims[j.claim].text == "Ø10");
        its.map(|j| (j.marked, j.points)).collect::<Vec<_>>()
    };
    let alone = marks(&holes);
    assert!(alone.len() == 1 && alone[0].0, "{alone:?}");
    let scaled = marks(&(two() + &holes));
    assert_eq!(scaled.len(), 1);
    for p in &scaled[0].1 {
        let r = (p[0] - 120.0).hypot(p[1] - 200.0);
        assert!((r - 10.0).abs() < 0.5, "{scaled:?}");
    }
}
