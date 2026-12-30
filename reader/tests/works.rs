//! A finish, a hardness, a coat, a torque and a weight are no sizes, also when a line of the drawing carries them, and they mark no
//! size beside them (#311). Original code.

mod common;

use common::drawn::{leader, length, one, others_are_sure, read, two};
use common::{text, with};
use pdf2sc_reader::sizes::{Topic, Why, Work};

const ALL: [(&str, Work); 6] = [
    ("Ra 3.2", Work::Finish),
    ("60 HRC", Work::Hardness),
    ("CASE DEPTH 0.8", Work::Skin),
    ("12 Nm", Work::Torque),
    ("1.8 KG", Work::Weight),
    ("ANNEAL 650", Work::Heat),
];

#[test]
fn no_line_and_no_leader_makes_a_size_of_them() {
    for (said, kind) in ALL {
        let at_line = length(said, 60.0, 200.0, 160.0);
        let at_round = leader(said, 400.0, 200.0, 20.0);
        for more in [at_line, at_round] {
            let all = read(&more);
            others_are_sure(&all);
            assert_eq!(all.sizes.len(), 2, "{said}: {:?}", all.sizes);
            let kinds: Vec<Why> = all.left.iter().map(|l| l.why).collect();
            assert!(kinds.contains(&Why::Work(kind)), "{said}: {kinds:?}");
        }
    }
}

#[test]
fn a_size_beside_one_is_not_marked() {
    for (said, _) in ALL {
        let all = read(&text(said, 340.0, 355.0));
        others_are_sure(&all);
    }
    // Another text there still asks.
    let all = read(&text("SEE NOTE", 340.0, 355.0));
    assert!(!one(&all, "50").doubts.is_empty());
}

#[test]
fn the_list_says_what_each_is() {
    let sheet = with(&(two() + &text("Ra 3.2", 60.0, 200.0) + &text("60 HRC", 60.0, 150.0)));
    let page = sheet.read().unwrap();
    let asides = page.asides(&page.sizes().unwrap());
    let works = asides.iter().find(|a| a.topic == Topic::Works).unwrap();
    assert!(works.text.contains("finish Ra 3.2"), "{}", works.text);
    assert!(works.text.contains("hardness 60 HRC"), "{}", works.text);
}
