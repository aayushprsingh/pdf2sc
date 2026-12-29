//! A pen for the tests: it draws small made-up views with their sizes as a drawing program would, and writes down the
//! numbers as the slices before this one would hand them on. All parts and numbers are made up.
//! Provenance: original code.
#![allow(dead_code)]

use pdf2sc_sheet::{Area, Claim, Holds, Point, Reading, Sort, View, Views};
use pdf2sc_ties::{Doubt, Drawn, Line, Number, Pen, Round, Shape, Sheet};

/// How wide one letter is, and how high, in points.
const WIDE: f64 = 5.0;
const HIGH: f64 = 8.0;
const ARROW: f64 = 8.0;

pub struct Pad {
    pub sheet: Sheet<Doubt>,
}

impl Pad {
    pub fn new() -> Self {
        Self {
            sheet: Sheet {
                drawn: Drawn::default(),
                numbers: Vec::new(),
                views: Views {
                    views: Vec::new(),
                    fit: Vec::new(),
                },
                said: Vec::new(),
            },
        }
    }

    /// A view as a box of thick lines: left, top, right, bottom. `in_line`: the views that it stands in line with.
    pub fn view(&mut self, sides: [f64; 4], in_line: &[usize]) -> usize {
        let [l, t, r, b] = sides;
        for (a, c) in [
            ([l, t], [r, t]),
            ([r, t], [r, b]),
            ([r, b], [l, b]),
            ([l, b], [l, t]),
        ] {
            self.line(a, c, Pen::Thick);
        }
        self.sheet.views.views.push(Claim::only(View {
            area: Area::of(sides),
            part: 0,
            in_line: in_line.to_vec(),
        }));
        self.sheet.views.views.len() - 1
    }

    pub fn line(&mut self, from: Point, to: Point, pen: Pen) {
        self.sheet.drawn.lines.push(Line { from, to, pen });
    }

    pub fn ring(&mut self, middle: Point, radius: f64, pen: Pen) {
        self.sheet.drawn.rounds.push(Round {
            middle,
            radius,
            pen,
            whole: true,
        });
    }

    /// A filled arrow whose tip is at `at` and points along `way`, which is one long.
    pub fn arrow(&mut self, at: Point, way: Point) {
        let back = [at[0] - ARROW * way[0], at[1] - ARROW * way[1]];
        let side = [-way[1] * 1.4, way[0] * 1.4];
        self.sheet.drawn.shapes.push(Shape {
            points: vec![
                at,
                [back[0] + side[0], back[1] + side[1]],
                [back[0] - side[0], back[1] - side[1]],
            ],
            closed: true,
            filled: true,
        });
    }

    /// Words with their middle at `at`. Gives the number of the number.
    pub fn number(
        &mut self,
        at: Point,
        turn: f64,
        sort: Sort,
        value: Option<f64>,
        words: &str,
    ) -> usize {
        let long = WIDE * words.chars().count() as f64;
        let (w, h) = if turn == 0.0 {
            (long, HIGH)
        } else {
            (HIGH, long)
        };
        let reading = Reading {
            run: self.sheet.numbers.len(),
            sort,
            text: words.to_string(),
            value,
            limits: None,
            count: 1,
            counted: false,
            reference: false,
            unit: None,
            holds: Holds::Here,
        };
        self.sheet.numbers.push(Claim::only(Number {
            reading,
            area: Area::of([
                at[0] - w / 2.0,
                at[1] - h / 2.0,
                at[0] + w / 2.0,
                at[1] + h / 2.0,
            ]),
            turn,
        }));
        self.sheet.numbers.len() - 1
    }

    /// A size between two points that lie on one level line: its extension lines from the edge at `edge` to the dimension
    /// line at `y`, arrows inside, and the words in the gap of the line. `along`: 0 for a level size between two x, 1 for
    /// an upright one between two y; then `edge` and `y` are x.
    pub fn size(
        &mut self,
        along: usize,
        [from, to]: [f64; 2],
        edge: f64,
        y: f64,
        words: &str,
        value: f64,
    ) -> usize {
        let at = |u: f64, v: f64| if along == 0 { [u, v] } else { [v, u] };
        let away = if y > edge { 1.0 } else { -1.0 };
        for u in [from, to] {
            self.line(at(u, edge + 2.0 * away), at(u, y + 4.0 * away), Pen::Thin);
        }
        let (middle, gap) = (
            (from + to) / 2.0,
            WIDE * words.chars().count() as f64 / 2.0 + 3.0,
        );
        let gap = if along == 0 { gap } else { HIGH / 2.0 + 3.0 };
        self.line(at(from, y), at(middle - gap, y), Pen::Thin);
        self.line(at(middle + gap, y), at(to, y), Pen::Thin);
        let way = at(1.0, 0.0);
        self.arrow(at(from, y), [-way[0], -way[1]]);
        self.arrow(at(to, y), way);
        self.just_number(at(middle, y), words, value)
    }

    /// A level number that says a length.
    pub fn just_number(&mut self, at: Point, words: &str, value: f64) -> usize {
        let sort = match words.chars().next() {
            Some('Ø') => Sort::Diameter,
            Some('R') => Sort::Radius,
            _ => Sort::Length,
        };
        self.number(at, 0.0, sort, Some(value), words)
    }

    /// A leader: an arrow at `tip` that comes from `bend`, a level shoulder to the right, and the rows of words beside its
    /// end. Gives the numbers of the numbers, row by row.
    pub fn leader(
        &mut self,
        tip: Point,
        bend: Point,
        rows: &[&[(&str, Sort, Option<f64>)]],
    ) -> Vec<usize> {
        let far = ((tip[0] - bend[0]).powi(2) + (tip[1] - bend[1]).powi(2)).sqrt();
        self.arrow(tip, [(tip[0] - bend[0]) / far, (tip[1] - bend[1]) / far]);
        self.line(tip, bend, Pen::Thin);
        let end = [bend[0] + 10.0, bend[1]];
        self.line(bend, end, Pen::Thin);
        let mut out = Vec::new();
        for (i, row) in rows.iter().enumerate() {
            let mut x = end[0] + 3.0;
            for (words, sort, value) in row.iter() {
                let long = WIDE * words.chars().count() as f64;
                out.push(self.number(
                    [x + long / 2.0, end[1] + 12.0 * i as f64],
                    0.0,
                    *sort,
                    *value,
                    words,
                ));
                x += long + 4.0;
            }
        }
        out
    }
}

/// The names of the doubts of a claim.
pub fn doubts<T>(claim: &Claim<T, Doubt>) -> Vec<&'static str> {
    claim
        .doubts()
        .iter()
        .filter_map(|d| match &d.what {
            pdf2sc_sheet::What::Doubt(d) => Some(d.name()),
            // A narrow margin is told by `margin()`.
            pdf2sc_sheet::What::Narrow => None,
        })
        .collect()
}
