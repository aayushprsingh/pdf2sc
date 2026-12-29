//! The numbers that ask for a place: what each says, where it stands, and which of them stand in one callout.
//! Provenance: original code.

use super::super::doubt::Doubt;
use super::super::geometry::{cross, dot, minus, unit};
use super::super::pattern::patterns;
use super::super::value::decimal;
use super::super::{About, Kind, Size, Sizes, Why};
use crate::shapes::{Point, distance};

patterns! {
    NUMBER = new(r"(\d+(?:[.,]\d+)?|[.,]\d+)");
    ALONE = new(r"^[ØR⌀]? ?(?:\d+(?:[.,]\d+)?|[.,]\d+)$");
    CHAMFER = any_case(r"[X×] ?45 ?°|CHAM|CSK");
}

/// What the number is by its sign or its words.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sort {
    Length,
    Diameter,
    Radius,
    Angle,
    Chamfer,
    Thread,
    Depth,
}

impl Sort {
    /// Is it as long as something that is drawn in this view?
    pub fn is_drawn(self) -> bool {
        matches!(self, Self::Length | Self::Diameter | Self::Radius)
    }

    /// Does it usually stand at a leader?
    pub fn is_led(self) -> bool {
        !matches!(self, Self::Length | Self::Angle)
    }
}

/// Which of the reader's lists it is from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum From {
    Size(usize),
    Note(usize),
    Left(usize),
}

#[derive(Clone, Debug)]
pub struct Claim {
    pub from: From,
    pub text: String,
    pub sort: Sort,
    /// What it can say, the likeliest first.
    pub values: Vec<f64>,
    /// The number was read for sure.
    pub is_read: bool,
    /// Around its text: the lower left corner first, along the letters.
    pub corners: [Point; 4],
    /// Of the numbers of one callout the same.
    pub block: usize,
}

impl Claim {
    /// The way of its letters, and how high a line of them is.
    pub fn along(&self) -> Point {
        unit(minus(self.corners[1], self.corners[0]))
    }

    pub fn em(&self) -> f64 {
        (distance(self.corners[0], self.corners[3]) / 0.9).max(1.0)
    }

    /// The box in its own axes: from the left to the right, and from below to above.
    pub fn row(&self, along: Point) -> [f64; 4] {
        let up = unit(minus(self.corners[3], self.corners[0]));
        let on = self.corners.map(|c| [dot(c, along), dot(c, up)]);
        super::super::geometry::box_of(&on)
    }
}

fn numbers(text: &str) -> Vec<f64> {
    let first = NUMBER.find(text).and_then(|m| m.group(1));
    first.and_then(|n| decimal(&n).ok()).into_iter().collect()
}

fn of_size(n: usize, s: &Size) -> Claim {
    // A length at a round gets the sign of a diameter from the reader: that is a tie, and not looked at here.
    let is_length = s.doubts.contains(&Doubt::NoSign);
    let mut values: Vec<f64> = s.value.into_iter().collect();
    if values.is_empty() {
        let signs = |t: &str| t.trim_start_matches(['Ø', '⌀', 'R', ' ']).to_string();
        values.extend(s.others.iter().filter_map(|t| decimal(&signs(t)).ok()));
    }
    if values.is_empty() {
        values = numbers(&s.text);
    }
    Claim {
        from: From::Size(n),
        text: if is_length {
            s.text.trim_start_matches('Ø').into()
        } else {
            s.text.clone()
        },
        sort: match s.kind {
            _ if is_length => Sort::Length,
            Kind::Length => Sort::Length,
            Kind::Diameter => Sort::Diameter,
            Kind::Radius => Sort::Radius,
            Kind::Angle => Sort::Angle,
        },
        is_read: s.value.is_some(),
        values,
        corners: s.corners,
        block: 0,
    }
}

/// Is this row right below that one, with letters of the same height, as in a callout?
fn is_below(low: &Claim, high: &Claim) -> bool {
    let along = high.along();
    if dot(along, low.along()) < 0.999 {
        return false;
    }
    let ([a0, l, a1, h], [b0, m, b1, i]) = (low.row(along), high.row(along));
    let em = low.em();
    let over = a1.min(b1) - a0.max(b0);
    let apart = |x: f64, y: f64| (x - y).abs() < 0.2 * em;
    // The same text gave both, or they stand in one row, or in two that follow each other.
    let same = apart(l, m) && apart(h, i) && over > -1.5 * em;
    let next = (high.em() - em).abs() < 0.2 * em
        && (-0.5 * em..=0.8 * em).contains(&(m - h))
        && over > 0.4 * (a1 - a0).min(b1 - b0);
    same || next
}

/// Every number of the page that can be tied. A depth and a thread stand in the callout of their hole.
pub fn of(sizes: &Sizes) -> Vec<Claim> {
    let mut out: Vec<Claim> = Vec::new();
    out.extend(sizes.sizes.iter().enumerate().map(|(i, s)| of_size(i, s)));
    for (i, n) in sizes.notes.iter().enumerate() {
        let sort = match n.about {
            About::Thread => Sort::Thread,
            About::Depth => Sort::Depth,
            About::Other if CHAMFER.is(&n.text) => Sort::Chamfer,
            About::Other => continue,
        };
        out.push(Claim {
            from: From::Note(i),
            text: n.text.clone(),
            sort,
            values: numbers(&n.text),
            is_read: true,
            corners: n.corners,
            block: 0,
        });
    }
    for (i, l) in sizes.left.iter().enumerate() {
        let may = matches!(l.why, Why::Note | Why::Letter | Why::Tolerance);
        if !may || l.used || !ALONE.is(&l.text) {
            continue;
        }
        out.push(Claim {
            from: From::Left(i),
            text: l.text.clone(),
            sort: match l.text.chars().next() {
                Some('Ø' | '⌀') => Sort::Diameter,
                Some('R') => Sort::Radius,
                _ => Sort::Length,
            },
            values: numbers(&l.text),
            is_read: false,
            corners: l.corners,
            block: 0,
        });
    }
    out.retain(|c| {
        cross(
            minus(c.corners[1], c.corners[0]),
            minus(c.corners[3], c.corners[0]),
        ) != 0.0
    });
    blocks(&mut out);
    out
}

fn blocks(all: &mut [Claim]) {
    for (i, c) in all.iter_mut().enumerate() {
        c.block = i;
    }
    for i in 0..all.len() {
        for k in 0..all.len() {
            if i != k && all[i].block != all[k].block && is_below(&all[i], &all[k]) {
                let (a, b) = (all[i].block, all[k].block);
                let one = a.min(b);
                for c in all.iter_mut().filter(|c| c.block == a || c.block == b) {
                    c.block = one;
                }
            }
        }
    }
}
