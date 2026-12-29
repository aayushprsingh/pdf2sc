//! Makes a page of what was found on a picture, as the rules for the sizes know it from a PDF: in points, with letters as high as the
//! rules expect them.
//! Provenance: original code; the size of the letters is that of `web/page/scan.js`, of this repository.

use super::arrows::Arrow;
use super::fit::{Circle, minus};
use super::lines::Bow;
use super::pens::{Drawn, Pens};
use super::text::Said;
use crate::pen::Pen;
use crate::shapes::{Arc, Point, distance};
use crate::{Page, Text};
use std::f64::consts::TAU;

/// Points: the letters of a drawing are about this large, with the part of it that a capital is high.
const EM: f64 = 9.0;
const CAPITAL: f64 = 0.72;

/// A sign of a text that is not sure, where it stands, and what else it can be.
#[derive(Clone, Debug, PartialEq)]
pub struct Doubtful {
    pub at: Point,
    pub sign: char,
    pub other: Option<char>,
    /// It does not stand in the text: there is room for it, and it can be lost.
    pub lost: bool,
}

/// All that was found on a picture, in its own pixels.
pub struct Trace {
    pub size: [usize; 2],
    /// How high a capital is.
    pub cap: f64,
    pub lines: Vec<Drawn>,
    pub bows: Vec<Bow>,
    pub arrows: Vec<Arrow>,
    /// Dots at the ends of lines, with their radius.
    pub dots: Vec<(Point, f64)>,
    /// The ends of dimension lines that have no arrows.
    pub bare: Vec<[Point; 2]>,
    pub said: Vec<Said>,
    pub pens: Pens,
    /// The boxes of shaded pictures of the part.
    pub shaded: Vec<[usize; 4]>,
    /// The boxes of what is as large as letters, and that nobody read.
    pub unread: Vec<[f64; 4]>,
}

/// The part of a line that lies in a row of letters is a stroke of one: an underline does not go through them.
fn in_word(l: &Drawn, said: &[Said]) -> bool {
    said.iter().any(|w| {
        let [a, b] = w.way.map(|n| n as f64);
        let inside = |p: &Point| {
            let [x, y] = minus(*p, w.at);
            let (u, v) = (a * x + b * y, b * x - a * y);
            u > 0.0 && u < w.long && v > 0.12 * w.cap && v < 0.95 * w.cap
        };
        distance(l.ends[0], l.ends[1]) < w.cap && l.ends.iter().all(inside)
    })
}

impl Trace {
    /// How many points a pixel is.
    fn scale(&self) -> f64 {
        EM * CAPITAL / self.cap
    }

    pub fn page(&self) -> Page {
        let q = self.scale();
        let to = |p: Point| p.map(|v| (v + 0.5) * q);
        let [w, h] = self.size.map(|n| n as f64 * q);
        let mut page = Page::new(w, h, false);
        let pen = |width: f64, dash| Pen {
            width: (width * q * 100.0).round() / 100.0,
            dash,
        };
        let lines = self.lines.iter().filter(|l| !in_word(l, &self.said));
        page.lines = lines
            .map(|l| (l.ends.map(to), Some(pen(l.width, l.dash))))
            .collect();
        page.arcs = self
            .bows
            .iter()
            .map(|b| {
                let Circle { centre, radius } = b.circle;
                let arc = Arc {
                    centre: to(centre),
                    radius: radius * q,
                    from: b.from.rem_euclid(TAU),
                    sweep: b.sweep,
                    off: 0.0,
                };
                (arc, pen(self.pens.width(b.weight), "none"))
            })
            .collect();
        page.fills = self
            .arrows
            .iter()
            .map(|a| a.corners().into_iter().map(to).collect())
            .collect();
        page.fills.extend(self.dots.iter().map(|(centre, radius)| {
            let round = Circle {
                centre: *centre,
                radius: *radius,
            };
            let at = |k: i32| to(round.at(TAU * f64::from(k) / 12.0));
            (0..12).map(at).collect()
        }));
        page.bare = self.bare.iter().map(|ends| ends.map(to)).collect();
        for s in &self.said {
            page.texts.push(Text {
                text: s.text.clone(),
                at: to(s.at),
                along: s.way.map(|n| n as f64),
                width: s.long * q,
                height: s.cap * q / CAPITAL,
                unsure: false,
                parts: Vec::new(),
            });
        }
        let doubtful = self.said.iter().flat_map(|s| &s.unsure);
        page.scanned = Some(
            doubtful
                .map(|d| Doubtful {
                    at: to(d.at),
                    ..d.clone()
                })
                .collect(),
        );
        page.opaque.add(self.shaded.iter().map(|b| {
            let [x0, y0, x1, y1] = b.map(|v| v as f64);
            let (a, b) = (to([x0 - 0.5, y0 - 0.5]), to([x1 + 0.5, y1 + 0.5]));
            [a[0], a[1], b[0], b[1]]
        }));
        page.images = self.shaded.len();
        let boxes = self.unread.iter().map(|[x0, y0, x1, y1]| {
            let (a, b) = (to([x0 - 0.5, y0 - 0.5]), to([x1 - 0.5, y1 - 0.5]));
            [a[0], a[1], b[0], b[1]]
        });
        page.unread = boxes.collect();
        page
    }
}
