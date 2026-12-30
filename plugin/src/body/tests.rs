//! The outer body from made-up views: what each witness says, what a missing or a contradicting size costs, and the candidates.
//! All views are drawn so that a point of the page is half a mm of the part.

use super::*;
use crate::build::page::{Arc, Line, P};
use crate::file::Kind as Size;
use std::f64::consts::TAU;

/// A size that says nothing yet.
fn given(size: usize, kind: Size) -> Given {
    Given {
        size,
        kind,
        value: 0.0,
        through: false,
        noted: false,
        other: None,
        count: 1,
        points: Vec::new(),
        depth: None,
        typical: false,
        centered: None,
        wider: false,
        tap: None,
        own: None,
        general: false,
        measured: false,
        one_reading: true,
    }
}

pub(super) fn rectangle(x: f64, y: f64, wide: f64, high: f64) -> Vec<Line> {
    let corners = [[x, y], [x + wide, y], [x + wide, y + high], [x, y + high]];
    (0..4).map(|i| (corners[i], corners[(i + 1) % 4])).collect()
}

fn circle_at(centre: P, radius: f64) -> Arc {
    Arc {
        centre,
        radius,
        from: 0.0,
        sweep: TAU,
        id: 0,
        other: None,
    }
}

/// The front view, 200 by 100 points, with a step so that it is more than an edge.
fn front() -> View {
    let mut lines = rectangle(100.0, 100.0, 200.0, 100.0);
    lines.push(([180.0, 100.0], [180.0, 200.0]));
    View::new(lines, &[])
}

/// The view from above, in line below the front view: 200 by 60 points.
fn above() -> View {
    View::new(rectangle(100.0, 260.0, 200.0, 60.0), &[])
}

fn length(size: usize, value: f64, p: P, q: P) -> Given {
    Given {
        value,
        points: vec![p, q],
        ..given(size, Size::Length)
    }
}

pub(super) fn diameter(size: usize, value: f64, centre: P, r: f64) -> Given {
    let [x, y] = centre;
    Given {
        value,
        points: vec![[x + r, y], [x - r, y], [x, y + r]],
        ..given(size, Size::Diameter)
    }
}

pub(super) fn wide(value: f64) -> Given {
    length(0, value, [100.0, 80.0], [300.0, 80.0])
}

fn high(value: f64) -> Given {
    length(1, value, [80.0, 100.0], [80.0, 200.0])
}

fn deep(value: f64) -> Given {
    length(2, value, [80.0, 260.0], [80.0, 320.0])
}

/// From the left end to the step, and from the step to the right end.
fn row(first: f64, second: f64) -> [Given; 2] {
    [
        length(3, first, [100.0, 90.0], [180.0, 90.0]),
        length(4, second, [180.0, 90.0], [300.0, 90.0]),
    ]
}

pub(super) fn body_of(views: &[View], sizes: &[Given], thick: Option<&Given>) -> Body {
    let sizes: Vec<&Given> = sizes.iter().collect();
    of_views(views, &sizes, thick, Unit::Mm)
}

fn sorted(body: &Body) -> Vec<f64> {
    let mut all = body.mm().expect("three lengths").to_vec();
    all.sort_by(f64::total_cmp);
    all
}

#[test]
fn three_numbers_from_end_to_end_are_the_box_and_nothing_is_asked() {
    let body = body_of(
        &[front(), above()],
        &[wide(100.0), high(50.0), deep(30.0)],
        None,
    );
    assert_eq!(body.kind, Some(Kind::Flat));
    assert_eq!(body.state(), State::Sure);
    assert_eq!(sorted(&body), [30.0, 50.0, 100.0]);
    assert!(body.says().is_empty());
}

#[test]
fn a_row_that_adds_up_from_end_to_end_says_the_length_too() {
    let [a, b] = row(40.0, 60.0);
    let body = body_of(&[front(), above()], &[a, b, high(50.0), deep(30.0)], None);
    assert_eq!(body.state(), State::Sure);
    assert_eq!(sorted(&body), [30.0, 50.0, 100.0]);
    assert_eq!(body.long[0].sizes, [3, 4]);
}

#[test]
fn a_hole_without_a_size_costs_the_body_nothing() {
    let mut face = front();
    face.arcs.push(circle_at([150.0, 150.0], 10.0));
    let body = body_of(
        &[face, above()],
        &[wide(100.0), high(50.0), deep(30.0)],
        None,
    );
    assert_eq!(body.state(), State::Sure);
}

#[test]
fn a_length_without_a_number_is_measured_and_marked_and_the_others_stay() {
    let body = body_of(&[front(), above()], &[wide(100.0), high(50.0)], None);
    assert_eq!(body.state(), State::Marked);
    assert_eq!(sorted(&body), [30.0, 50.0, 100.0]);
    let measured: Vec<&Claim> = body
        .long
        .iter()
        .filter(|c| c.how == How::Measured)
        .collect();
    assert_eq!(measured.len(), 1);
    assert!(
        measured[0]
            .says
            .contains("the lines of view 2 measure 30 mm"),
        "{}",
        measured[0].says
    );
}

#[test]
fn without_a_sure_scale_the_missing_length_is_asked_and_the_others_are_known() {
    // One number proves no scale.
    let body = body_of(&[front(), above()], &[wide(100.0)], None);
    assert_eq!(body.state(), State::Asked);
    assert_eq!(body.mm(), None);
    let known: Vec<f64> = body.long.iter().filter_map(|c| c.mm).collect();
    assert_eq!(known, [100.0]);
    assert_eq!(body.says().len(), 2);
}

#[test]
fn of_two_numbers_that_contradict_each_other_the_lines_choose_one_and_it_is_marked() {
    let [a, b] = row(40.0, 50.0);
    let sizes = [wide(100.0), a, b, high(50.0), deep(30.0)];
    let body = body_of(&[front(), above()], &sizes, None);
    assert_eq!(body.state(), State::Marked);
    assert_eq!(sorted(&body), [30.0, 50.0, 100.0]);
    let says = body.says();
    assert_eq!(says.len(), 1);
    assert_eq!(
        says[0],
        "across view 1, across view 2: {0} says 100 mm, {3} + {4} says 90 mm; the lines fit 100 mm"
    );
    assert_eq!(body.long[0].others, [90.0]);
}

#[test]
fn two_numbers_that_contradict_each_other_are_a_question_when_no_line_can_tell() {
    // No other size of this view: only the two that differ, and the row has no part of its own that could prove a scale.
    let other = length(5, 90.0, [100.0, 70.0], [300.0, 70.0]);
    let body = body_of(
        &[front()],
        &[wide(100.0), other],
        Some(&Given {
            value: 5.0,
            ..given(9, Size::Length)
        }),
    );
    assert_eq!(body.state(), State::Asked);
    assert_eq!(body.long[0].how, How::Open);
    assert_eq!(body.long[0].others, [100.0, 90.0]);
}

#[test]
fn a_number_goes_before_lines_that_are_shorter_and_says_so() {
    // The view is broken: its lines are 200 points, and the number says three times as much as the other sizes let expect.
    let [a, _] = row(40.0, 60.0);
    let sizes = [wide(300.0), a, high(50.0), deep(30.0)];
    let body = body_of(&[front(), above()], &sizes, None);
    assert_eq!(body.state(), State::Marked);
    assert_eq!(sorted(&body), [30.0, 50.0, 300.0]);
    assert!(
        body.says()[0].contains("a piece of the view is left out"),
        "{:?}",
        body.says()
    );
}

#[test]
fn one_view_with_a_diameter_across_it_is_turned() {
    let side = View::new(rectangle(100.0, 100.0, 200.0, 80.0), &[]);
    let sizes = [wide(100.0), diameter(1, 40.0, [320.0, 140.0], 40.0)];
    let body = body_of(&[side], &sizes, None);
    assert_eq!(body.kind, Some(Kind::Turned));
    assert_eq!(body.state(), State::Sure);
    assert_eq!(body.mm(), Some([100.0, 40.0, 40.0]));
}

#[test]
fn a_view_of_circles_in_line_with_a_side_view_is_turned() {
    let side = View::new(rectangle(100.0, 100.0, 200.0, 80.0), &[]);
    let end = View::new(
        Vec::new(),
        &[
            circle_at([400.0, 140.0], 40.0),
            circle_at([400.0, 140.0], 10.0),
        ],
    );
    let sizes = [wide(100.0), diameter(1, 40.0, [400.0, 140.0], 40.0)];
    let body = body_of(&[side, end], &sizes, None);
    assert_eq!(body.kind, Some(Kind::Turned));
    assert_eq!(body.mm(), Some([100.0, 40.0, 40.0]));
    // The block with the same box is a candidate too, and nothing is asked: the outer size is the same.
    let block = body.candidates.iter().find(|c| c.kind == Kind::Prismatic);
    assert!(block.is_some_and(|c| c.against.is_empty()));
    assert_eq!(body.ask, None);
}

#[test]
fn one_view_alone_is_a_plate_only_with_a_thickness() {
    let thick = Given {
        value: 5.0,
        ..given(9, Size::Length)
    };
    let sizes = [wide(100.0), high(50.0)];
    let plate = body_of(&[front()], &sizes, Some(&thick));
    assert_eq!(plate.kind, Some(Kind::Flat));
    assert_eq!(plate.mm(), Some([100.0, 50.0, 5.0]));
    let open = body_of(&[front()], &sizes, None);
    assert_eq!(open.kind, None);
    assert_eq!(open.state(), State::Asked);
    // What is known is not lost with the question.
    assert_eq!(
        open.long.iter().filter_map(|c| c.mm).collect::<Vec<_>>(),
        [100.0, 50.0]
    );
    assert!(open.ask.is_some_and(|ask| ask.contains("only one view")));
}

#[test]
fn views_that_do_not_line_up_are_a_question_about_the_kind() {
    let beside = View::new(rectangle(400.0, 130.0, 60.0, 90.0), &[]);
    let body = body_of(&[front(), beside], &[wide(100.0), high(50.0)], None);
    assert_eq!(body.state(), State::Asked);
    assert!(
        body.ask
            .is_some_and(|ask| ask.contains("lines up with no other view"))
    );
}

#[test]
fn a_view_that_stands_for_itself_is_set_aside_and_marked_when_the_others_line_up() {
    // A picture of the part between the two views in line: its number is that of the sheet.
    let picture = View::new(rectangle(400.0, 130.0, 70.0, 90.0), &[]);
    let sizes = [wide(100.0), high(50.0), deep(30.0)];
    let body = body_of(&[front(), picture, above()], &sizes, None);
    assert_eq!(body.kind, Some(Kind::Flat));
    assert_eq!(sorted(&body), [30.0, 50.0, 100.0]);
    assert_eq!(body.aside, [1]);
    assert_eq!(body.state(), State::Marked);
    let says = body.says();
    assert!(
        says.iter()
            .any(|s| s.starts_with("view 2 lines up with no other view"))
    );
}

#[test]
fn three_views_show_three_ways_and_the_third_is_joined_by_the_front_view() {
    let right = View::new(rectangle(360.0, 100.0, 60.0, 100.0), &[]);
    let found = axes(&[front(), above(), right]);
    assert_eq!(found.count, 3);
    assert!(found.against.is_empty());
    // From front to back: down in the view from above, and across in the view from the right.
    assert_eq!(found.of[1][1], found.of[2][0]);
}

#[test]
fn a_size_that_fits_no_scale_is_named_and_the_others_still_say_it() {
    let [a, b] = row(40.0, 77.0);
    let all = [wide(100.0), a, b, high(50.0)];
    let sizes: Vec<&Given> = all.iter().collect();
    let fit = fit(&front(), &sizes).expect("sizes at the view");
    assert!(fit.sure);
    assert_eq!(fit.by, 0.5);
    let odd = scale::Misfit {
        size: 4,
        says: 77.0,
        lines: 60.0,
        off: 0.2 * (1.0 + 120.0 / 200.0) * 0.5,
        along: [true, false],
        views: vec![[200.0, 150.0]],
    };
    assert_eq!(fit.against, [odd]);
}

/// The view from the right, 60 by 100 points, with a line at 20: what is across it stands in no other view.
fn right() -> View {
    let mut lines = rectangle(360.0, 100.0, 60.0, 100.0);
    lines.push(([380.0, 100.0], [380.0, 200.0]));
    View::new(lines, &[])
}

/// The sizes that do not fit the one scale of the front view and the view from the right.
fn off(sizes: &[Given]) -> Vec<usize> {
    let sizes: Vec<&Given> = sizes.iter().collect();
    let all = scale::misfits(&[front(), right()], &sizes);
    all.iter().map(|m| m.size).collect()
}

#[test]
fn the_sheet_has_one_scale_or_nobody_says_which_size_is_off() {
    let deep = |value: f64| length(7, value, [360.0, 80.0], [420.0, 80.0]);
    let part = |value: f64| length(8, value, [360.0, 90.0], [380.0, 90.0]);
    let [a, b] = row(40.0, 77.0);
    let four = [wide(100.0), a, b, high(50.0)];
    let with = |more: &[Given]| [&four, more].concat();
    assert_eq!(off(&with(&[deep(30.0), part(10.0)])), [4]);
    // One size alone proves no scale of its view, but it is off by that of the front view.
    let own = length(9, 33.0, [360.0, 80.0], [420.0, 80.0]);
    assert_eq!(off(&with(&[own])), [4, 9]);
    // The two of the other view agree with each other in another scale: is that view off, or the front view?
    let up = length(10, 55.0, [440.0, 100.0], [440.0, 200.0]);
    let other = [deep(33.0), part(11.0)];
    assert!(scale::misfits(&[right()], &other.iter().collect::<Vec<_>>()).is_empty());
    let apart = [other[0].clone(), other[1].clone(), up];
    assert!(off(&with(&apart)).is_empty());
    // Nothing proves a scale: two sizes, and each says another one.
    assert!(off(&[wide(100.0), high(55.0)]).is_empty());
}

#[test]
fn a_view_with_a_circle_around_it_is_as_wide_as_it_is_high() {
    // A flange from its side, and its end with holes beside the axis: only the side view has the diameter.
    let side = View::new(rectangle(100.0, 100.0, 60.0, 80.0), &[]);
    let holes = [[400.0, 110.0], [400.0, 170.0]].map(|at| circle_at(at, 5.0));
    let end = View::new(
        Vec::new(),
        &[circle_at([400.0, 140.0], 40.0), holes[0], holes[1]],
    );
    let long = length(0, 30.0, [100.0, 80.0], [160.0, 80.0]);
    let body = body_of(
        &[side, end],
        &[long, diameter(1, 40.0, [80.0, 140.0], 40.0)],
        None,
    );
    assert_eq!(body.kind, Some(Kind::Turned));
    assert_eq!(body.state(), State::Sure);
    assert_eq!(body.mm(), Some([30.0, 40.0, 40.0]));
    let block = body.candidates.iter().find(|c| c.kind == Kind::Prismatic);
    assert_eq!(
        block.and_then(Candidate::sorted),
        Some(vec![30.0, 40.0, 40.0])
    );
}
