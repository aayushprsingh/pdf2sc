//! A bent strip whose outer round has no size (#108): it follows from the wall and the inside radius, or it is a question.
//! Provenance: original code.

mod common;

use common::sheet::{Drawing, Said, across, box_of, down, round};
use common::{asked, built, told};
use serde_json::Value;
use std::f64::consts::{FRAC_PI_2, PI};

const TOLD: &str = "has the middle of the round";
const WALL: &str = "each wall without a size beside the round";

/// A strip bent to an L. Lengths in mm; `by`: points for a mm.
struct Strip {
    by: f64,
    long: f64,
    /// The wall and the two rounds as they are drawn.
    wall: f64,
    inner: f64,
    outer: f64,
    /// The sizes of its two walls.
    said: [Option<f64>; 2],
}

impl Strip {
    fn middle(&self) -> [f64; 2] {
        let off = self.by * (self.wall + self.inner);
        [100.0 + off, 150.0 + self.by * self.long - off]
    }

    /// Without a size at its rounds.
    fn bare(&self) -> Drawing {
        let [l, w, s] = [self.long, self.wall, self.outer].map(|v| v * self.by);
        let (x, y, r, wide) = (100.0, 150.0, self.by * self.inner, l / 4.0);
        let mut d = Drawing::new();
        d.solid = vec![
            [x, y, x, y + l - s],
            [x + s, y + l, x + l, y + l],
            [x + l, y + l, x + l, y + l - w],
            [x + l, y + l - w, x + w + r, y + l - w],
            [x + w, y + l - w - r, x + w, y],
            [x + w, y, x, y],
            [440.0, y + l - w, 440.0 + wide, y + l - w],
        ];
        d.solid.extend(box_of(440.0, y, 440.0 + wide, y + l));
        let inner = self.middle();
        d.arcs = vec![
            [x + s, y + l - s, s, FRAC_PI_2, FRAC_PI_2],
            [inner[0], inner[1], r, FRAC_PI_2, FRAC_PI_2],
        ];
        d.sizes = vec![
            across(self.long, x, x + l, 300.0),
            down(self.long, y, y + l, 80.0),
            across(self.long / 4.0, 440.0, 440.0 + wide, 300.0),
        ];
        let walls = [
            self.said[0].map(|v| across(v, x, x + w, 130.0)),
            self.said[1].map(|v| down(v, y + l - w, y + l, 240.0)),
        ];
        d.sizes.extend(walls.into_iter().flatten());
        d
    }

    /// A radius at the round that is drawn with it.
    fn radius(&self, value: f64) -> Said {
        round("radius", value, self.middle(), self.by * value, MARKS)
    }

    fn drawing(&self) -> Drawing {
        let mut d = self.bare();
        d.sizes.push(self.radius(self.inner));
        d
    }
}

const MARKS: [f64; 3] = [1.7, 2.3, 3.0];

/// 40 x 40 x 10 with the inside radius 5, 3 points for a mm.
fn strip(wall: f64, outer: f64, said: [Option<f64>; 2]) -> Drawing {
    let [by, long, inner] = [3.0, 40.0, 5.0];
    let strip = Strip {
        by,
        long,
        wall,
        inner,
        outer,
        said,
    };
    strip.drawing()
}

/// The drawing with its arcs in this order and in the other one.
fn both_orders(d: Drawing) -> [Value; 2] {
    let mut other = d.clone();
    other.arcs.reverse();
    [d.file(), other.file()]
}

#[test]
fn the_outer_round_follows_from_the_wall_and_the_inside_radius() {
    // One size for the wall is enough: the other leg follows from the outer round.
    for said in [[Some(4.0); 2], [Some(4.0), None], [None, Some(4.0)]] {
        let file = strip(4.0, 9.0, said).file();
        built(&file, TOLD);
        assert_eq!(told(&file).matches(TOLD).count(), 1);
        let one_open = said.contains(&None);
        assert_eq!(told(&file).contains(WALL), one_open, "{}", told(&file));
    }
}

#[test]
fn an_outer_round_with_its_size_is_as_before() {
    for (value, right) in [(9.0, true), (10.0, false)] {
        let mut d = strip(4.0, 9.0, [Some(4.0); 2]);
        d.sizes
            .push(round("radius", value, [127.0, 243.0], 27.0, MARKS));
        if right {
            built(&d.file(), "Will be built");
            assert!(!told(&d.file()).contains(TOLD));
        } else {
            asked(&d.file(), "do not add up");
        }
    }
}

#[test]
fn what_does_not_show_one_radius_is_a_question() {
    // No size for the wall, and another middle.
    asked(&strip(4.0, 9.0, [None; 2]).file(), "a round without a size");
    asked(
        &strip(4.0, 10.0, [Some(4.0); 2]).file(),
        "a round without a size",
    );
    // Two walls that are nearly equally thick, less apart than anybody can see on the paper.
    asked(
        &strip(4.0, 9.0, [Some(4.0), Some(4.05)]).file(),
        "do not add up",
    );
    // Drawn 10 mm, and the sizes say 9.
    let file = strip(5.0, 10.0, [Some(4.0); 2]).file();
    asked(&file, "not drawn as large as the wall makes it");
    for words in ["about 10 mm in radius", "is 9 mm"] {
        assert!(told(&file).contains(words), "{words}: {}", told(&file));
    }
}

#[test]
fn on_a_thin_wall_a_size_goes_to_the_round_it_stands_at() {
    // 1:4, so the two rounds are 0.71 points apart.
    let thin = Strip {
        by: 0.709,
        long: 40.0,
        wall: 1.0,
        inner: 5.0,
        outer: 6.0,
        said: [Some(1.0); 2],
    };
    let mut only_outer = thin.bare();
    only_outer.sizes.push(thin.radius(6.0));
    for file in both_orders(only_outer) {
        asked(&file, "a round without a size");
    }
    for file in both_orders(thin.drawing()) {
        built(&file, TOLD);
    }
}

/// The three marks of a radius on the quarter round about this middle, each this many points too far out.
fn by_hand(value: f64, middle: [f64; 2], r: f64, off: [f64; 3]) -> Said {
    let mut said = round("radius", value, middle, r, [FRAC_PI_2, 0.75 * PI, PI]);
    for (p, off) in said.points.iter_mut().zip(off) {
        for k in 0..2 {
            p[k] += off * (p[k] - middle[k]) / r;
        }
    }
    said
}

#[test]
fn marks_that_can_mean_either_round_of_a_wall_are_a_question() {
    // The size is that of the outer round. In both cases the circle through its marks is nearer to the inner one.
    let cases = [
        (0.709, 5.0, [0.0, 0.2, 0.0]),
        (1.9, 10.0, [-0.7, -0.5, -0.7]),
    ];
    for (by, inner, off) in cases {
        let thin = Strip {
            by,
            long: 40.0,
            wall: 1.0,
            inner,
            outer: inner + 1.0,
            said: [Some(1.0); 2],
        };
        let mut d = thin.bare();
        let outer = thin.outer;
        d.sizes.push(by_hand(outer, thin.middle(), by * outer, off));
        for file in both_orders(d) {
            asked(&file, "fits more than one group of equal rounds");
        }
    }
    // On a thick wall such marks can mean only one of the two.
    let thick = Strip {
        by: 3.0,
        long: 40.0,
        wall: 4.0,
        inner: 5.0,
        outer: 9.0,
        said: [Some(4.0); 2],
    };
    let mut d = thick.bare();
    d.sizes
        .push(by_hand(5.0, thick.middle(), 15.0, [0.0, 0.2, 0.0]));
    for file in both_orders(d) {
        built(&file, TOLD);
    }
}

#[test]
fn how_far_a_round_may_be_off_goes_by_its_size() {
    // 1:20, where a mm is 0.14 points.
    let small = |wall: f64, outer: f64| {
        let strip = Strip {
            by: 0.1417,
            long: 400.0,
            wall,
            inner: 10.0,
            outer,
            said: [Some(10.0); 2],
        };
        let mut d = strip.drawing();
        // As a file that rounds its places.
        for v in d.solid.iter_mut().flatten() {
            *v = (*v * 100.0).round() / 100.0;
        }
        for v in d.arcs.iter_mut().flat_map(|a| a[..3].iter_mut()) {
            *v = (*v * 100.0).round() / 100.0;
        }
        d.file()
    };
    built(&small(10.0, 20.0), TOLD);
    // About a middle 1.4 mm beside the inner one, and about the same middle.
    asked(&small(10.0, 19.0), "a round without a size");
    asked(&small(9.0, 19.0), "not drawn as large as the wall makes it");
}

/// A strip of 4 bent twice, 60 x 40 x 10, 3 points for a mm: a size for the wall at its upper leg only.
fn twice() -> Drawing {
    let at = |x: f64, y: f64| [100.0 + 3.0 * x, 150.0 + 3.0 * y];
    let line = |a: [f64; 2], b: [f64; 2]| [a[0], a[1], b[0], b[1]];
    let mut d = Drawing::new();
    d.solid = vec![
        line(at(37.0, 0.0), at(60.0, 0.0)),
        line(at(60.0, 0.0), at(60.0, 4.0)),
        line(at(60.0, 4.0), at(37.0, 4.0)),
        line(at(32.0, 9.0), at(32.0, 31.0)),
        line(at(23.0, 40.0), at(0.0, 40.0)),
        line(at(0.0, 40.0), at(0.0, 36.0)),
        line(at(0.0, 36.0), at(23.0, 36.0)),
        line(at(28.0, 31.0), at(28.0, 9.0)),
        [440.0, 162.0, 470.0, 162.0],
    ];
    d.solid.extend(box_of(440.0, 150.0, 470.0, 270.0));
    d.dashed = vec![[440.0, 258.0, 470.0, 258.0]];
    let (upper, lower) = (at(37.0, 9.0), at(23.0, 31.0));
    for (middle, from) in [(upper, PI), (lower, 0.0)] {
        for r in [27.0, 15.0] {
            d.arcs.push([middle[0], middle[1], r, from, FRAC_PI_2]);
        }
    }
    d.sizes = vec![
        across(60.0, 100.0, 280.0, 300.0),
        across(32.0, 100.0, 196.0, 290.0),
        down(40.0, 150.0, 270.0, 80.0),
        down(4.0, 150.0, 162.0, 290.0),
        across(10.0, 440.0, 470.0, 300.0),
        round("radius", 5.0, upper, 15.0, [3.3, 3.9, 4.5]).times(2),
    ];
    d
}

/// The inside radius of the lower bend is 9 mm, and the outer round of the upper one follows from its wall: 4 + 5. That one is
/// drawn 0.05 mm larger, and the size of the other one says nothing about it (#127).
#[test]
fn an_outer_round_nearly_as_large_as_another_round_follows_from_its_wall() {
    let mut d = twice();
    let [y27, x19] = [150.0 + 81.0, 100.0 + 57.0];
    (d.solid[3][3], d.solid[7][1]) = (y27, y27);
    (d.solid[4][0], d.solid[6][2]) = (x19, x19);
    d.arcs[0][2] = 27.15;
    for (arc, r) in [(2, 39.0), (3, 27.0)] {
        (d.arcs[arc][0], d.arcs[arc][1], d.arcs[arc][2]) = (x19, y27, r);
    }
    d.sizes[5].count = 1;
    let marks = [0.3, 0.8, 1.3];
    d.sizes.push(round("radius", 9.0, [x19, y27], 27.0, marks));
    for file in both_orders(d) {
        built(&file, TOLD);
        assert_eq!(told(&file).matches(TOLD).count(), 2, "{}", told(&file));
    }
}

#[test]
fn two_bends_follow_in_any_order() {
    for file in both_orders(twice()) {
        built(&file, TOLD);
        assert!(told(&file).contains(WALL), "{}", told(&file));
    }
}
