//! The second witness (#301): which number belongs to which place, by the marks first and the length after. Each sheet is drawn here,
//! so that the true places are known. Original code.

mod common;

use common::drawn::{arm, leader, length, two};
use common::{text, with};
use pdf2sc_reader::sizes::Sizes;
use pdf2sc_reader::sizes::witness::{By, Length, Source, Span, Tie, Unsure, Way, Witness};
use pdf2sc_reader::sizes::witness::{both, witness};

struct Seen {
    sizes: Sizes,
    by: Witness,
}

fn see(content: &str) -> Seen {
    let page = with(content).read().unwrap();
    let sizes = page.sizes().unwrap();
    let by = witness(&page, &sizes).unwrap();
    Seen { sizes, by }
}

/// The ties of this number.
fn all<'a>(seen: &'a Seen, number: &str) -> Vec<(&'a Tie, &'a Span)> {
    let w = &seen.by;
    let its = w.ties.iter().filter(|t| w.claims[t.claim].text == number);
    its.map(|t| (t, &w.spans[t.span])).collect()
}

fn one<'a>(seen: &'a Seen, number: &str) -> (&'a Tie, &'a Span) {
    let found = all(seen, number);
    assert_eq!(found.len(), 1, "{number}: {:#?}", seen.by.claims);
    found[0]
}

/// Between these two x.
fn is_from(span: &Span, from: f64, to: f64) -> bool {
    let mut x = [span.from[0], span.to[0]];
    x.sort_by(f64::total_cmp);
    (x[0] - from).abs() < 1.0 && (x[1] - to).abs() < 1.0
}

/// An arrow head with its tip here. `way`: +1 points to the right.
fn head(x: f64, y: f64, way: f64) -> String {
    let back = x - 7.0 * way;
    format!("{x} {y} m {back} {} l {back} {} l f\n", y + 1.2, y - 1.2)
}

fn upright(x: f64, y: f64) -> String {
    format!("{x} {} m {x} {} l S\n", y - 30.0, y + 4.0)
}

/// A narrow place with its arrows from outside; its line goes on to the right up to `end`.
fn narrow(x: f64, y: f64, long: f64, end: f64) -> String {
    let to = x + long;
    format!("{} {y} m {end} {y} l S\n", x - 22.0)
        + &upright(x, y)
        + &upright(to, y)
        + &head(x, y, 1.0)
        + &head(to, y, -1.0)
}

#[test]
fn clear_lengths_are_sure_and_give_the_scale() {
    let seen = see(&two());
    for (number, from, to) in [("100", 60.0, 260.0), ("50", 340.0, 440.0)] {
        let (tie, span) = one(&seen, number);
        assert!(is_from(span, from, to), "{span:?}");
        assert_eq!(span.way, Way::Inside);
        assert_eq!(tie.evidence.length, Length::Fits);
        assert!(tie.unsure.is_empty(), "{:?}", tie.unsure);
    }
    let (scale, by) = seen.by.scale.unwrap();
    assert!((scale - 0.5).abs() < 0.002 && by == By::Sizes, "{scale}");
    let joint = both(&seen.sizes, &seen.by);
    let agree = |j: &pdf2sc_reader::sizes::witness::Joint| j.source == Source::Agree && !j.marked;
    assert!(joint.iter().all(agree), "{joint:#?}");
}

#[test]
fn a_number_beside_a_narrow_place_belongs_to_it() {
    let seen = see(&(two() + &narrow(100.0, 200.0, 16.0, 150.0) + &text("8", 152.0, 196.5)));
    let (tie, span) = one(&seen, "8");
    assert!(is_from(span, 100.0, 116.0), "{span:?}");
    assert_eq!(span.way, Way::Outside);
    assert!(tie.unsure.is_empty(), "{:?}", tie.unsure);
}

#[test]
fn slashes_mark_a_length_as_arrows_do() {
    let slash = |x: f64| format!("{} 197 m {} 203 l S\n", x - 3.0, x + 3.0);
    let line =
        "100 200 m 180 200 l S\n".to_owned() + &upright(100.0, 200.0) + &upright(180.0, 200.0);
    let marks = slash(100.0) + &slash(180.0);
    let seen = see(&(two() + &line + &marks + &text("40", 135.0, 203.0)));
    let (tie, span) = one(&seen, "40");
    assert!(is_from(span, 100.0, 180.0), "{span:?}");
    assert_eq!(span.way, Way::Slash);
    assert!(tie.unsure.is_empty(), "{:?}", tie.unsure);
}

/// Three lengths in one row: each number stands on its own part of the chain.
#[test]
fn a_chain_gives_each_number_its_own_part() {
    let row = length("20", 100.0, 200.0, 40.0)
        + &length("30", 140.0, 200.0, 60.0)
        + &length("25", 200.0, 200.0, 50.0);
    let seen = see(&(two() + &row));
    for (number, from, to) in [
        ("20", 100.0, 140.0),
        ("30", 140.0, 200.0),
        ("25", 200.0, 250.0),
    ] {
        let (tie, span) = one(&seen, number);
        assert!(is_from(span, from, to), "{number}: {span:?}");
        assert!(tie.unsure.is_empty(), "{number}: {:?}", tie.unsure);
    }
}

/// The same length is there twice, and the number stands far from both: the length alone must not choose one without a mark.
#[test]
fn the_length_alone_never_ties() {
    let bare = |x: f64| length("", x, 200.0, 80.0);
    let seen = see(&(two() + &bare(60.0) + &bare(300.0) + &text("40", 215.0, 120.0)));
    for (tie, _) in all(&seen, "40") {
        assert!(!tie.unsure.is_empty(), "{tie:?}");
    }
    let joint = both(&seen.sizes, &seen.by);
    let is_it = |claim: usize| seen.by.claims[claim].text == "40";
    assert!(joint.iter().any(|j| is_it(j.claim)), "{joint:#?}");
    let mut its = joint.iter().filter(|j| is_it(j.claim));
    assert!(its.all(|j| j.marked), "{joint:#?}");
}

/// The same number at two equal places: each stands at its own, and neither takes the other's.
#[test]
fn equal_numbers_stay_at_their_own_places() {
    let two_more = length("40", 60.0, 200.0, 80.0) + &length("40", 300.0, 200.0, 80.0);
    let seen = see(&(two() + &two_more));
    let mut found = all(&seen, "40");
    found.sort_by(|a, b| a.1.from[0].total_cmp(&b.1.from[0]));
    assert_eq!(found.len(), 2);
    assert!(is_from(found[0].1, 60.0, 140.0) && is_from(found[1].1, 300.0, 380.0));
    assert!(found.iter().all(|(t, _)| t.unsure.is_empty()));
}

/// One number that its line does not show is marked, and the sheet keeps its scale.
#[test]
fn a_length_that_is_not_so_long_is_marked() {
    let seen = see(&(two() + &length("70", 60.0, 200.0, 80.0)));
    let (tie, span) = one(&seen, "70");
    assert!(is_from(span, 60.0, 140.0), "{span:?}");
    assert_eq!(tie.evidence.length, Length::Off);
    assert!(tie.unsure.contains(&Unsure::Length));
    assert!(!seen.by.not_to_scale);
}

/// The sheet says it: then no length is asked, and the places come from where the numbers stand.
#[test]
fn a_sheet_that_is_not_to_scale_is_noticed() {
    let content = length("100", 60.0, 340.0, 200.0)
        + &length("90", 340.0, 340.0, 100.0)
        + &length("12", 60.0, 200.0, 130.0)
        + &text("NOT TO SCALE", 60.0, 60.0);
    let seen = see(&content);
    assert!(seen.by.not_to_scale);
    for (number, from, to) in [
        ("100", 60.0, 260.0),
        ("90", 340.0, 440.0),
        ("12", 60.0, 190.0),
    ] {
        let (tie, span) = one(&seen, number);
        assert!(is_from(span, from, to), "{number}: {span:?}");
        assert_eq!(tie.evidence.length, Length::Unknown);
    }
}

#[test]
fn a_leader_ties_a_diameter_and_a_radius_to_their_round() {
    let content =
        two() + &leader("\\33020", 120.0, 200.0, 20.0) + &leader("R15", 320.0, 200.0, 30.0);
    let seen = see(&content);
    for (number, x, r) in [("Ø20", 120.0, 20.0), ("R15", 320.0, 30.0)] {
        let (tie, span) = one(&seen, number);
        let (centre, radius) = span.round.unwrap();
        let is_its = (centre[0] - x).abs() < 0.5 && (radius - r).abs() < 0.5;
        assert!(is_its, "{number}: {span:?}");
        assert_eq!(span.way, Way::Leader);
        assert_eq!(tie.evidence.length, Length::Fits, "{number}");
    }
}

/// The diameter stands on the side view, between two straight edges.
#[test]
fn a_diameter_on_the_side_view_is_between_its_edges() {
    let seen = see(&(two() + &length("\\33040", 100.0, 200.0, 80.0)));
    let (tie, span) = one(&seen, "Ø40");
    assert!(is_from(span, 100.0, 180.0) && span.way == Way::Inside);
    assert!(tie.unsure.is_empty(), "{:?}", tie.unsure);
}

/// A leader without a text: a number far away is not given to it without a mark, though it fits its round.
#[test]
fn a_leader_without_its_text_takes_no_far_number() {
    let seen = see(&(two() + &arm(120.0, 200.0, 20.0) + &text("\\33020", 400.0, 120.0)));
    for (tie, _) in all(&seen, "Ø20") {
        assert!(!tie.unsure.is_empty(), "{tie:?}");
    }
}

/// The places come from the marks alone: a number more changes none of them.
#[test]
fn the_places_are_the_same_without_any_number() {
    let lines = narrow(100.0, 200.0, 16.0, 150.0) + &arm(320.0, 200.0, 20.0);
    let places = |content: &str| {
        let seen = see(content);
        let all = seen.by.spans.iter();
        all.map(|s| (s.way, s.from, s.to)).collect::<Vec<_>>()
    };
    let without = places(&lines);
    assert!(without.len() >= 2, "{without:?}");
    assert_eq!(without, places(&(lines.clone() + &text("8", 152.0, 196.5))));
}
