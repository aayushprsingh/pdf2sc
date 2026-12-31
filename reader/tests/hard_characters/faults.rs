//! What is wrong with a character on a scan: each fault draws one character that has it. The numbers (how many pixels a capital is high,
//! how thick the pen, how soft the edge) are ranges that were counted on private scans; no picture and no form of one is here.
//! Provenance: original code.

use crate::draw::{Ink, Lot, Picture, Point, Shape, block, letter, placed, sides};

const PLAIN: [&str; 4] = ["Arimo", "Questrial", "Cousine", "RoutedGothic"];
const OLD: [&str; 2] = ["CourierPrime", "OldStandard"];
const HAND: [&str; 2] = ["ArchitectsDaughter", "ReenieBeanie"];
const DIGITS: [char; 10] = ['0', '1', '2', '3', '4', '5', '6', '7', '8', '9'];
/// So much of a capital is seen around the character.
const AROUND: f64 = 0.2;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Fault {
    /// It touches the character beside it.
    Joined,
    /// A line or an arrow goes through it.
    Crossed,
    /// A line touches it at one side.
    Line,
    /// It is a part of a small fraction with a slanted bar.
    Fraction,
    /// Lettered by hand with a thick pen.
    Hand,
    /// Its holes are full.
    Filled,
    /// A gap goes through its strokes.
    Broken,
    /// Few pixels.
    Small,
    /// Soft and pale.
    Blurred,
    /// A decimal point: few pixels, not round, and its row is not sure.
    Point,
    /// The letters of an old typewriter or an old book, with too much ink.
    OldType,
}

pub const ALL: [Fault; 11] = [
    Fault::Joined,
    Fault::Crossed,
    Fault::Line,
    Fault::Fraction,
    Fault::Hand,
    Fault::Filled,
    Fault::Broken,
    Fault::Small,
    Fault::Blurred,
    Fault::Point,
    Fault::OldType,
];

/// A window around a shape.
fn around(s: &Shape) -> [f64; 4] {
    let [x0, y0, x1, y1] = sides(s);
    [x0 - AROUND, y0 - AROUND, x1 + AROUND, y1 + AROUND]
}

/// How much the edges have to go out, so that a stroke is so thick. The strokes of the fonts are about a ninth of a capital.
fn out(stroke: f64) -> f64 {
    ((stroke - 0.11) / 2.0).max(0.0)
}

/// Digits that touch it at one side or at both.
fn neighbours(own: &Shape, font: &str, wide: f64, both: f64, lot: &mut Lot) -> Shape {
    let [x0, _, x1, _] = sides(own);
    let mut beside = |right: bool| {
        let s = placed(&letter(font, lot.of(&DIGITS)), [wide, 1.0], [0.0, 0.0]);
        let over = lot.between(0.0, 0.1);
        let to = if right {
            x1 - over
        } else {
            x0 - sides(&s)[2] + over
        };
        placed(&s, [1.0, 1.0], [to, 0.0])
    };
    let mut out = beside(true);
    let left = beside(false);
    if lot.often(both) {
        out.extend(left);
    } else if lot.often(0.5) {
        out = left;
    }
    out
}

/// A level or upright line through it, or at its foot, its head or its side; some have the head of an arrow.
fn line(own: &Shape, through: bool, lot: &mut Lot) -> Shape {
    let [x0, y0, x1, y1] = sides(own);
    let half = lot.between(0.03, 0.09);
    let far = 0.5;
    let level = |y: f64| block(x0 - far, y - half, x1 + far, y + half);
    let upright = |x: f64| block(x - half, y0 - far, x + half, y1 + far);
    let head = |x: f64, y: f64| vec![[x - 0.35, y], [x + 0.35, y - 0.15], [x + 0.35, y + 0.15]];
    let x = x0 + lot.between(0.3, 0.7) * (x1 - x0);
    let y = y0 + lot.between(0.45, 0.95) * (y1 - y0);
    let on = half - lot.between(0.0, 0.05);
    match (through, lot.of(&[0, 1, 2, 3])) {
        (true, 0) => level(y),
        (true, 1) => upright(x),
        (true, _) => [level(y), vec![head(x, y)]].concat(),
        (false, 0 | 1) => level(y1 + on),
        (false, 2) => [level(y1 + on + 0.08), vec![head(x, y1 + on + 0.08)]].concat(),
        (false, _) => upright(if lot.often(0.5) { x0 - on } else { x1 + on }),
    }
}

/// A numerator, a slanted bar and a denominator; which of them is the character is said by `c`: the bar, or a digit above or below.
fn fraction(c: char, lot: &mut Lot) -> (Shape, Shape, [f64; 2]) {
    let font = lot.of(&["Arimo", "Questrial"]);
    let bar = |x: f64| {
        vec![vec![
            [x, 0.0],
            [x + 0.13, 0.0],
            [x + 0.83, -1.35],
            [x + 0.7, -1.35],
        ]]
    };
    let upper = c == '1' || c != '/' && lot.often(0.3);
    let digit = |c: char, to: Point| placed(&letter(font, c), [1.0, 1.0], to);
    let one = digit(
        if upper {
            c
        } else {
            lot.of(&['1', '3', '5', '7'])
        },
        [0.0, -0.4],
    );
    let x = sides(&one)[2] - lot.between(0.0, 0.25);
    let two = digit(if upper { lot.of(&['2', '4', '8']) } else { c }, [0.0, 0.0]);
    let x2 = x + 0.42 - lot.between(-0.12, 0.1);
    let two = placed(&two, [1.0, 1.0], [x2, 0.0]);
    let (own, rest) = match (c, upper) {
        ('/', _) => (bar(x), [one, digit('8', [x2, 0.0])].concat()),
        (_, true) => (one, [bar(x), two].concat()),
        _ => (two, [bar(x), one].concat()),
    };
    // Half of the digits of the row stand higher than the others: its head and foot lie between.
    (own, rest, [-1.2, -0.2])
}

/// A little square or round spot, not quite even.
fn spot(lot: &mut Lot) -> Shape {
    let r = lot.between(0.05, 0.11);
    let y = -r - lot.between(-0.03, 0.05);
    let corners = [
        [1.0, 0.3],
        [0.5, 0.95],
        [-0.5, 0.95],
        [-1.0, 0.3],
        [-1.0, -0.4],
        [-0.4, -1.0],
        [0.5, -1.0],
        [1.0, -0.4],
    ];
    let mut one = |[a, b]: Point| {
        [
            r * a * lot.between(0.7, 1.25),
            y + r * b * lot.between(0.7, 1.25),
        ]
    };
    vec![corners.map(&mut one).to_vec()]
}

/// The character with this fault. The same seed gives the same picture.
pub fn drawn(fault: Fault, c: char, seed: u64) -> Picture {
    let mut lot = Lot::new(seed * 64 + fault as u64 + u64::from(c) * 4096);
    let lot = &mut lot;
    let font = lot.of(&match fault {
        Fault::OldType => [OLD[0], OLD[1], OLD[0], OLD[1]],
        Fault::Hand => [HAND[0], HAND[1], HAND[0], HAND[0]],
        _ => PLAIN,
    });
    let row = [-1.0, 0.0];
    let soft = |lot: &mut Lot| lot.of(&[0, 1, 1, 2]);
    let scan = |ink: &Ink, ragged: f64, lot: &mut Lot| {
        let soft = lot.of(&[0, 0, 1]);
        ink.scanned(ragged, soft, row, lot)
    };
    match fault {
        Fault::Joined => {
            let own = letter(font, c);
            let beside = neighbours(&own, font, 1.0, 0.16, lot);
            let mut ink = Ink::new(around(&own), lot.between(9.0, 24.0));
            ink.fill(&own);
            ink.fill(&beside);
            ink.thicker(out(lot.between(0.19, 0.29)));
            scan(&ink, 0.55, lot)
        }
        Fault::Crossed | Fault::Line => {
            let own = letter(font, c);
            let [x0, y0, x1, y1] = around(&own);
            let mut ink = Ink::new([x0 - 0.1, y0, x1 + 0.1, y1], lot.between(11.0, 30.0));
            ink.fill(&own);
            ink.thicker(out(lot.between(0.12, 0.26)));
            ink.fill(&line(&own, fault == Fault::Crossed, lot));
            ink.picture(lot.of(&[0, 1, 2, 4]), lot.between(0.0, 60.0), row)
        }
        Fault::Fraction => {
            let (own, rest, row) = fraction(c, lot);
            let mut ink = Ink::new(around(&own), lot.between(13.0, 23.0));
            ink.fill(&own);
            ink.fill(&rest);
            ink.thicker(out(lot.between(0.14, 0.26)));
            ink.picture(lot.of(&[1, 2]), lot.between(5.0, 28.0), row)
        }
        Fault::Hand => {
            // Lettering by hand on old sheets is wide.
            let wide = lot.between(1.0, 1.2);
            let own = placed(&letter(font, c), [wide, 1.0], [0.0, 0.0]);
            let mut ink = Ink::new(around(&own), lot.between(12.0, 15.0));
            ink.fill(&own);
            if lot.often(0.35) {
                ink.fill(&neighbours(&own, font, wide, 0.3, lot));
            }
            ink.thicker(lot.between(0.04, 0.09));
            scan(&ink, 0.3, lot)
        }
        Fault::Filled => {
            let own = letter(font, c);
            let mut ink = Ink::new(around(&own), lot.between(9.0, 15.0));
            ink.fill(&own);
            ink.thicker(lot.between(0.12, 0.18));
            scan(&ink, 0.5, lot)
        }
        Fault::Broken => {
            let own = letter(font, c);
            let mut ink = Ink::new(around(&own), lot.between(12.0, 30.0));
            ink.fill(&own);
            ink.thicker(out(lot.between(0.11, 0.2)));
            let mut gaps = ink.empty();
            let [x0, y0, x1, y1] = sides(&own);
            for _ in 0..lot.of(&[1, 1, 2]) {
                let half = lot.between(0.04, 0.09);
                if lot.often(0.5) {
                    let y = lot.between(y0 + 0.15, y1 - 0.15);
                    gaps.fill(&block(x0 - 1.0, y - half, x1 + 1.0, y + half));
                } else {
                    let x = lot.between(x0 + 0.1, x1 - 0.1);
                    gaps.fill(&block(x - half, y0 - 1.0, x + half, y1 + 1.0));
                }
            }
            ink.without(&gaps);
            scan(&ink, 0.5, lot)
        }
        Fault::Small => {
            let own = letter(font, c);
            let mut ink = Ink::new(around(&own), lot.between(7.0, 13.5));
            ink.fill(&own);
            ink.thicker(out(lot.between(0.12, 0.26)));
            scan(&ink, 0.6, lot)
        }
        Fault::Blurred => {
            let own = letter(font, c);
            let mut ink = Ink::new(around(&own), lot.between(18.0, 34.0));
            ink.fill(&own);
            ink.thicker(out(lot.between(0.11, 0.2)));
            ink.picture(lot.of(&[4, 6, 9, 14]), lot.between(20.0, 160.0), row)
        }
        Fault::Point => {
            let own = spot(lot);
            let mut ink = Ink::new(around(&own), lot.between(14.0, 27.0));
            ink.fill(&own);
            let off = [lot.between(-0.05, 0.05), lot.between(-0.05, 0.05)];
            let row = [row[0] + off[0], row[1] + off[1]];
            if lot.often(0.5) {
                ink.scanned(0.5, soft(lot), row, lot)
            } else {
                ink.picture(soft(lot), lot.between(0.0, 100.0), row)
            }
        }
        Fault::OldType => {
            let own = letter(font, c);
            let mut ink = Ink::new(around(&own), lot.between(14.0, 27.0));
            ink.fill(&own);
            ink.thicker(lot.between(0.02, 0.07));
            scan(&ink, 0.6, lot)
        }
    }
}
