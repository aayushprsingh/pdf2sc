//! What the view of the edge says against one flat plate that is cut right through (#201): a floor or a wall that ends inside, also when
//! it is only dashed. And what is named after a yes, though it is drawn in another line. All drawings are made up.
//! Provenance: original code.

mod common;

use common::sheet::{Drawing, L, across, box_of, down, round};
use common::{depth, draw};
use pdf2sc_plugin::answers::thick;
use pdf2sc_plugin::build::plan::{Which, plan_with};
use pdf2sc_plugin::file::{File, read};
use pdf2sc_plugin::plate::{Plate, is_plate, plate_of};
use serde_json::Value;

const X: f64 = 100.0;
const Y: f64 = 150.0;
const WHOLE: f64 = std::f64::consts::TAU;
/// The view of the edge, 10 mm thick.
const E: [f64; 2] = [440.0, 470.0];

/// A plate of 80 x 40 x 10 mm, 3 points for a mm, with a hole of 6 mm and a window of 20 x 10 mm, and its edge at the right with
/// these dashed lines.
fn plate(dashed: &[L]) -> Drawing {
    let mut d = Drawing::new();
    d.solid.extend(box_of(X, Y, X + 240.0, Y + 120.0));
    d.solid
        .extend(box_of(X + 120.0, Y + 45.0, X + 180.0, Y + 75.0));
    d.solid.extend(box_of(E[0], Y, E[1], Y + 120.0));
    let hole = [X + 60.0, Y + 30.0];
    d.arcs.push([hole[0], hole[1], 9.0, 0.0, WHOLE]);
    d.dashed.extend(dashed);
    d.sizes.extend([
        across(80.0, X, X + 240.0, 300.0),
        down(40.0, Y, Y + 120.0, 60.0),
        round("diameter", 6.0, hole, 9.0, [0.3, 2.4, 4.5]),
        across(20.0, X, X + 60.0, 130.0),
        down(10.0, Y, Y + 30.0, 70.0),
        across(40.0, X, X + 120.0, 120.0),
        across(20.0, X + 120.0, X + 180.0, 120.0),
        down(15.0, Y, Y + 45.0, 80.0),
        down(10.0, Y + 45.0, Y + 75.0, 80.0),
        across(10.0, E[0], E[1], 300.0),
    ]);
    d
}

/// The walls of the hole and of the window, from face to face or as far as these places.
fn walls(hole: f64, window: f64) -> Vec<L> {
    let wall = |(y, to): (f64, f64)| [E[0], Y + y, to, Y + y];
    let all = [(21.0, hole), (39.0, hole), (45.0, window), (75.0, window)];
    all.map(wall).to_vec()
}

fn seen(json: &Value) -> File {
    let mut file = read(json.to_string().as_bytes()).ok().unwrap();
    file.unread = Some(Vec::new());
    file
}

fn asked(d: &Drawing) -> Option<Plate> {
    plate_of(&mut seen(&d.file()), true)
}

/// What a yes leaves out, and what it takes for granted.
fn answered(json: &Value) -> [String; 2] {
    let mut file = seen(json);
    let plate = plate_of(&mut file, true).expect("a question");
    is_plate(&mut file, &plate);
    thick(&mut file, 10.0);
    let plan = plan_with(&file, Which::None).unwrap();
    [plan.not.join("; "), plan.assumed.join("; ")]
}

#[test]
fn dashed_walls_from_face_to_face_are_asked_about() {
    let mut whole = walls(E[1], E[1]);
    assert!(asked(&plate(&whole)).expect("a question").edges_only);
    // The gap of a dashed line at the face, and one that is drawn in two pieces.
    whole[0] = [E[0] + 2.0, Y + 21.0, E[1] - 2.0, Y + 21.0];
    whole[3] = [E[0], Y + 75.0, 453.0, Y + 75.0];
    whole.push([455.0, Y + 75.0, E[1], Y + 75.0]);
    assert!(asked(&plate(&whole)).is_some());
}

#[test]
fn beside_a_dashed_pocket_or_a_dashed_blind_hole_nothing_is_asked() {
    let half = 455.0;
    let floor = |from: f64, to: f64| [half, Y + from, half, Y + to];
    let mut pocket = walls(E[1], half);
    pocket.push(floor(45.0, 75.0));
    let mut blind = walls(half, E[1]);
    blind.push(floor(21.0, 39.0));
    // The end of a drill, with and without the line across it.
    let mut drilled = walls(half, E[1]);
    let tip = [half + 5.0, Y + 30.0];
    drilled.extend([21.0, 39.0].map(|y| [half, Y + y, tip[0], tip[1]]));
    // Nothing is drawn where the walls end.
    let open = walls(half, E[1]);
    // The floor goes on beyond the walls, as in a channel from the side.
    let mut channel = walls(E[1], E[1]);
    channel.push(floor(0.0, 120.0));
    for (dashed, what) in [
        (pocket, "a pocket"),
        (blind, "a blind hole"),
        (drilled, "a drilled hole"),
        (open, "walls that end inside"),
        (channel, "a channel"),
    ] {
        assert!(asked(&plate(&dashed)).is_none(), "{what}");
    }
    // A hole from the side, seen from behind.
    let mut side = plate(&walls(E[1], E[1]));
    side.dashed_arcs.push([455.0, Y + 100.0, 6.0, 0.0, WHOLE]);
    assert!(asked(&side).is_none());
}

/// The walls are solid, and the floor dashed: the side of the plate is cut open there.
#[test]
fn a_solid_wall_with_a_dashed_floor_is_a_pocket_too() {
    let mut d = plate(&[[455.0, Y + 45.0, 455.0, Y + 75.0]]);
    d.solid
        .extend([45.0, 75.0].map(|y| [E[0], Y + y, 455.0, Y + y]));
    assert!(asked(&d).is_none());
}

#[test]
fn what_the_edge_shows_in_a_thin_line_is_named_after_a_yes() {
    let d = plate(&walls(E[1], E[1]));
    assert!(!answered(&d.file())[0].contains("view 2"));
    let circle = [455.0, Y + 100.0, 6.0, 0.0, WHOLE];
    let line = [452.0, Y, 452.0, Y + 120.0];
    let (circle, line): (&[_], &[_]) = (&[circle], &[line]);
    for (lines, arcs) in [(&[][..], circle), (line, &[][..])] {
        let mut json = d.file();
        draw(&mut json, 0.5, "none", lines, arcs);
        let plate = plate_of(&mut seen(&json), true).expect("a question");
        assert!(!plate.edges_only);
        assert_eq!(plate.thick, Some(10.0), "the edge says it all the same");
        let [not, _] = answered(&json);
        assert!(not.contains("what the other views show"), "{not}");
        assert!(not.contains("view 2"), "{not}");
    }
}

#[test]
fn the_lines_of_a_size_and_the_hatching_are_nothing_of_the_part() {
    let mut json = plate(&walls(E[1], E[1])).file();
    let size = [E[0], 300.0, E[1], 300.0];
    let extension = [E[0], Y + 120.0, E[0], 305.0];
    let hatch = (0..8).map(|i| {
        let y = Y + 5.0 + 12.0 * f64::from(i);
        [E[0], y + 25.0, E[0] + 25.0, y]
    });
    let all: Vec<L> = [size, extension].into_iter().chain(hatch).collect();
    draw(&mut json, 0.5, "none", &all, &[]);
    assert!(plate_of(&mut seen(&json), true).unwrap().edges_only);
    assert!(!answered(&json)[0].contains("view 2"));
}

/// As deep as it is wide, a view from the side is no other face of the plate: its round is none of the plate.
#[test]
fn a_hole_from_the_side_of_a_cube_is_heard() {
    let mut d = Drawing::new();
    let hole = [X + 30.0, Y + 30.0];
    d.solid.extend(box_of(X, Y, X + 120.0, Y + 120.0));
    d.solid.extend(box_of(300.0, Y, 420.0, Y + 120.0));
    d.arcs.push([hole[0], hole[1], 9.0, 0.0, WHOLE]);
    d.sizes.extend([
        across(40.0, X, X + 120.0, 300.0),
        down(40.0, Y, Y + 120.0, 60.0),
        round("diameter", 6.0, hole, 9.0, [0.3, 2.4, 4.5]),
        across(10.0, X, X + 30.0, 130.0),
        down(10.0, Y, Y + 30.0, 70.0),
    ]);
    // Behind it the same hole is seen again.
    d.arcs.push([390.0, Y + 30.0, 9.0, 0.0, WHOLE]);
    assert!(asked(&d).is_some());
    d.arcs.push([360.0, Y + 80.0, 12.0, 0.0, WHOLE]);
    assert!(asked(&d).is_none());
}

#[test]
fn a_section_is_not_offered_as_the_plate() {
    let d = plate(&walls(E[1], E[1]));
    let mut json = d.file();
    let hatch = |i: i32| {
        let x = X + 5.0 + 12.0 * f64::from(i);
        [x, Y + 118.0, x + 20.0, Y + 98.0]
    };
    let hatch: Vec<L> = (0..8).map(hatch).collect();
    draw(&mut json, 0.5, "none", &hatch, &[]);
    assert!(plate_of(&mut seen(&json), true).is_none());
}

/// What the person has said is not told as something that was assumed, also in a file with lines of one kind only.
#[test]
fn a_yes_is_no_assumption() {
    let mut d = Drawing::new();
    let hole = [X + 60.0, Y + 60.0];
    d.solid.extend(box_of(X, Y, X + 240.0, Y + 120.0));
    d.arcs.push([hole[0], hole[1], 9.0, 0.0, WHOLE]);
    d.sizes.extend([
        across(80.0, X, X + 240.0, 300.0),
        down(40.0, Y, Y + 120.0, 60.0),
        round("diameter", 6.0, hole, 9.0, [0.3, 2.4, 4.5]),
        across(20.0, X, X + 60.0, 130.0),
        down(20.0, Y, Y + 60.0, 70.0),
    ]);
    let mut file = seen(&d.file());
    file.plate = Some([X + 120.0, Y + 60.0]);
    thick(&mut file, 8.0);
    let plan = plan_with(&file, Which::None).unwrap();
    assert!(plan.assumed.is_empty(), "{:?}", plan.assumed);
}

/// A depth that has its own size keeps its hole blind, whatever is said about the plate.
#[test]
fn a_depth_at_a_hole_is_never_cut_through() {
    let mut json = plate(&walls(E[1], E[1])).file();
    depth(&mut json, "\u{21a7}5", 2);
    let mut file = seen(&json);
    assert!(plate_of(&mut file, true).is_none());
}

/// Cut from behind: the view of the face shows it dashed.
#[test]
fn what_the_face_shows_dashed_is_a_question_or_named() {
    let mut pocket = plate(&walls(E[1], E[1]));
    let from_behind = box_of(X + 20.0, Y + 85.0, X + 50.0, Y + 105.0);
    pocket.dashed.extend(from_behind);
    assert!(asked(&pocket).is_none());
    let mut round = plate(&walls(E[1], E[1]));
    let hole = [X + 210.0, Y + 60.0, 12.0, 0.0, WHOLE];
    round.dashed_arcs.push(hole);
    let found = asked(&round).map(|p| (p.whole, p.bounds));
    assert!(found.is_none(), "{found:?}");
    // Around a hole it can be a thread, or the wide end from behind. And lines that run on from a window look explained.
    let said = "inside of the front view, though it was made as one flat plate";
    let mut around = plate(&walls(E[1], E[1]));
    let wide = [X + 60.0, Y + 30.0, 14.0, 0.0, WHOLE];
    around.dashed_arcs.push(wide);
    let mut beside = plate(&walls(E[1], E[1]));
    let level = [45.0, 75.0].map(|y| [X + 190.0, Y + y, X + 230.0, Y + y]);
    beside.dashed.extend(level);
    for (d, many) in [(around, "1 dashed line "), (beside, "2 dashed lines ")] {
        let mut file = seen(&d.file());
        let plate = plate_of(&mut file, true).expect("a question");
        is_plate(&mut file, &plate);
        thick(&mut file, 10.0);
        let over = plan_with(&file, Which::None).unwrap().over.join("; ");
        assert!(over.contains(many) && over.contains(said), "{over}");
    }
}
