//! What is true about a made-up sheet, put in the place of what a step of the importer found: the letters of its sizes, the lines of
//! its views, and what each size measures. The labels are those of tests/sheets/make.py, in points of the page, y down.
//! Provenance: original code.

use pdf2sc_plugin::file::Projection;
use pdf2sc_reader::sizes::{About, Doubt, Kind, Note, Size, Sizes};
use pdf2sc_reader::{Page, Text};
use serde_json::Value;
use std::f64::consts::TAU;

type P = [f64; 2];
type Area = [f64; 4];

/// Points: how far the middle lines of a view go beyond it.
const BEYOND: f64 = 16.0;
/// How far the letters of a made-up sheet reach below their line, and how high their box is, in sizes (`put` in paper.py).
const BELOW: f64 = 0.13;
const HIGH: f64 = 0.93;

struct Truly {
    text: String,
    /// None: a letter stands there, or it is a depth.
    kind: Option<Kind>,
    value: Option<f64>,
    count: u32,
    area: Area,
    upright: bool,
    /// The ends of its dimension line, or the round.
    line: Option<[P; 2]>,
    round: Option<[f64; 3]>,
    broken: bool,
}

pub struct Truth {
    sizes: Vec<Truly>,
    views: Vec<Area>,
    /// Other texts, when the file has none that can be read: a line of words, and its box.
    others: Vec<(String, Area)>,
    /// How wide and how high the paper is.
    page: P,
    pub projection: Projection,
}

fn numbers<const N: usize>(v: &Value) -> Option<[f64; N]> {
    let all: Option<Vec<f64>> = v.as_array()?.iter().map(Value::as_f64).collect();
    all?.try_into().ok()
}

fn list<'a>(labels: &'a Value, name: &str) -> impl Iterator<Item = &'a Value> {
    labels[name].as_array().into_iter().flatten()
}

fn holds(a: &Area, p: P, by: f64) -> bool {
    (0..2).all(|k| a[k] - by <= p[k] && p[k] <= a[k + 2] + by)
}

fn middle(a: &Area) -> P {
    [(a[0] + a[2]) / 2.0, (a[1] + a[3]) / 2.0]
}

fn corners(a: &Area) -> [P; 4] {
    [[a[0], a[1]], [a[2], a[1]], [a[2], a[3]], [a[0], a[3]]]
}

/// The box around a text of the page.
fn around(t: &Text) -> Area {
    let ([x, y], [u, v], w, h) = (t.at, t.along, t.width, t.height);
    let ends = [
        [x, y],
        [x + u * w, y + v * w],
        [x + v * h, y - u * h],
        [x + u * w + v * h, y + v * w - u * h],
    ];
    let of = |k: usize| ends.iter().map(move |p| p[k]);
    let low = |k| of(k).fold(f64::INFINITY, f64::min);
    let high = |k| of(k).fold(f64::NEG_INFINITY, f64::max);
    [low(0), low(1), high(0), high(1)]
}

/// Do two boxes share more than a third of the smaller one?
fn meet(a: &Area, b: &Area) -> bool {
    let long = |k: usize| (a[k + 2].min(b[k + 2]) - a[k].max(b[k])).max(0.0);
    let size = |a: &Area| (a[2] - a[0]) * (a[3] - a[1]);
    3.0 * long(0) * long(1) > size(a).min(size(b))
}

/// The rows of words of a thing on the sheet: one text, a list of them, or a list of rows.
fn rows(v: &Value) -> Vec<String> {
    match v {
        Value::String(one) => vec![one.clone()],
        Value::Array(all) => {
            let row = |v: &Value| match v {
                Value::Array(cells) => {
                    let cells: Vec<&str> = cells.iter().filter_map(Value::as_str).collect();
                    cells.join(" ")
                }
                _ => v.as_str().unwrap_or_default().to_string(),
            };
            all.iter().map(row).collect()
        }
        _ => Vec::new(),
    }
}

/// A text of the page in this box.
fn text(words: &str, a: &Area, upright: bool) -> Text {
    let wide = [a[2] - a[0], a[3] - a[1]][usize::from(upright)];
    let height = [a[3] - a[1], a[2] - a[0]][usize::from(upright)] / HIGH;
    let (at, along) = if upright {
        ([a[2] - BELOW * height, a[3]], [0.0, -1.0])
    } else {
        ([a[0], a[3] - BELOW * height], [1.0, 0.0])
    };
    Text {
        text: words.into(),
        at,
        along,
        width: wide,
        height,
        unsure: false,
        parts: Vec::new(),
    }
}

/// What a doubt is about: which line a size stands at, or something else.
fn is_about_its_line(d: &Doubt) -> bool {
    matches!(
        d,
        Doubt::NotJoined
            | Doubt::DoesNotFit
            | Doubt::AsNear
            | Doubt::OnlyFits
            | Doubt::Pushed
            | Doubt::OtherCircle
            | Doubt::Circles { .. }
    )
}

impl Truth {
    pub fn new(labels: &Value) -> Self {
        let size = |s: &Value| {
            let kind = match s["kind"].as_str()? {
                "length" => Some(Kind::Length),
                "diameter" => Some(Kind::Diameter),
                "radius" => Some(Kind::Radius),
                _ => None,
            };
            Some(Truly {
                text: s["text"].as_str()?.into(),
                kind,
                value: s["value"].as_f64(),
                count: s["count"].as_u64().map_or(1, |n| n as u32),
                area: numbers(&s["box"])?,
                upright: s["turn"] == 90,
                line: numbers(&s["line"][0])
                    .zip(numbers(&s["line"][1]))
                    .map(|(a, b)| [a, b]),
                round: numbers(&s["measures"]["circle"]),
                broken: s["broken"] == true,
            })
        };
        // A detail shows a place of another view again: it is no view of its own.
        let whole = list(labels, "views").filter(|v| v["of"].is_null());
        let unreadable = labels["unreadable"] == true;
        let others = list(labels, "others").filter(|_| unreadable);
        let others = others.filter_map(|o| Some((rows(&o["text"]), numbers(&o["box"])?)));
        let split = |(rows, a): (Vec<String>, Area)| {
            let high = (a[3] - a[1]) / rows.len().max(1) as f64;
            let row = move |(i, words): (usize, String)| {
                let top = a[1] + i as f64 * high;
                // As wide as such letters are: a wide box does not make them wide.
                let size = high.min(11.0);
                let wide = (0.6 * size * words.chars().count() as f64).min(a[2] - a[0]);
                (words, [a[0], top, a[0] + wide, top + size])
            };
            rows.into_iter().enumerate().map(row).collect::<Vec<_>>()
        };
        Truth {
            sizes: list(labels, "sizes").filter_map(size).collect(),
            views: whole.filter_map(|v| numbers(&v["box"])).collect(),
            others: others.flat_map(split).collect(),
            page: ["width", "height"].map(|k| labels["page"][k].as_f64().unwrap_or(0.0)),
            projection: match labels["projection"].as_str() {
                Some("first") => Projection::First,
                _ => Projection::Third,
            },
        }
    }

    /// The texts of the sheet as they are, in the place of what the file has there: also where it has only strokes.
    pub fn write(&self, page: &mut Page) {
        let areas: Vec<Area> = self.sizes.iter().map(|s| s.area).collect();
        let others: Vec<Area> = self.others.iter().map(|o| o.1).collect();
        let areas = [areas, others].concat();
        page.texts.retain(|t| {
            let its = around(t);
            !areas.iter().any(|a| meet(a, &its))
        });
        let inside = |all: &[P]| areas.iter().any(|a| all.iter().all(|p| holds(a, *p, 0.3)));
        page.lines.retain(|(ends, _)| !inside(ends));
        page.arcs.retain(|(c, _)| {
            let [x, y] = c.centre;
            !inside(&[[x - c.radius, y - c.radius], [x + c.radius, y + c.radius]])
        });
        page.fills.retain(|f| !inside(f));
        page.blots
            .retain(|b| !inside(&[[b[0], b[1]], [b[2], b[3]]]));
        let sizes = self.sizes.iter().map(|s| text(&s.text, &s.area, s.upright));
        let others = self.others.iter().filter(|o| !o.0.is_empty());
        page.texts
            .extend(sizes.chain(others.map(|(words, a)| text(words, a, false))));
    }

    /// Each size with its true number and kind. What is none goes away, and what was not found is there without a line.
    pub fn name(&self, sizes: &mut Sizes) {
        let mut old = std::mem::take(&mut sizes.sizes);
        let mut notes = std::mem::take(&mut sizes.notes);
        let mut holes: Vec<([f64; 3], P)> = Vec::new();
        for t in &self.sizes {
            let Some(kind) = t.kind else {
                // The depth of a hole is a note at the place of its diameter.
                let its = notes
                    .iter()
                    .position(|n| n.about == About::Depth && holds(&t.area, n.at, 3.0));
                let doubts = its.map_or(Vec::new(), |i| notes.remove(i).doubts);
                let hole = holes.iter().rev().find(|h| Some(h.0) == t.round);
                sizes.notes.push(Note {
                    about: About::Depth,
                    text: t.text.clone(),
                    count: 1,
                    doubts: doubts.into_iter().filter(is_about_its_line).collect(),
                    corners: corners(&t.area),
                    at: hole.map_or(middle(&t.area), |h| h.1),
                });
                continue;
            };
            let its = old.iter().position(|s| holds(&t.area, s.at, 3.0));
            let mut one = its.map_or_else(|| t.unread(kind), |i| old.remove(i));
            // A line that it got as a size of another kind is no line for this one.
            if (one.kind == Kind::Length) != (kind == Kind::Length) {
                one.points.clear();
            }
            (one.kind, one.value, one.count) = (kind, t.value, t.count);
            one.counted = t.count > 1;
            one.text.clone_from(&t.text);
            one.others.clear();
            one.reference = false;
            one.doubts.retain(is_about_its_line);
            if let Some(round) = t.round {
                holes.push((round, one.at));
            }
            sizes.sizes.push(one);
        }
        notes.retain(|n| n.about != About::Depth);
        sizes.notes.extend(notes);
    }

    /// Each size at what it measures.
    pub fn tie(&self, sizes: &mut Sizes) {
        for t in &self.sizes {
            let its = sizes.sizes.iter_mut();
            let its = its.filter(|s| Some(s.kind) == t.kind && s.text == t.text);
            let Some(one) = its.min_by(|a, b| t.far(a.at).total_cmp(&t.far(b.at))) else {
                continue;
            };
            one.points = match (t.line, t.round) {
                (Some([a, b]), _) if t.kind == Some(Kind::Length) => vec![a, b],
                // A diameter that is seen from the side: the round that is as wide.
                (Some([a, b]), _) => {
                    let [x, y] = [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0];
                    let half = [(b[0] - a[0]) / 2.0, (b[1] - a[1]) / 2.0];
                    // The third place on the side where there is more paper: one beside the page is no place.
                    let side = [[x - half[1], y + half[0]], [x + half[1], y - half[0]]];
                    let room = |p: &P| {
                        (0..2)
                            .map(|k| p[k].min(self.page[k] - p[k]))
                            .fold(f64::INFINITY, f64::min)
                    };
                    let [one, other] = side;
                    vec![
                        a,
                        b,
                        if room(&one) > room(&other) {
                            one
                        } else {
                            other
                        },
                    ]
                }
                (None, Some([x, y, r])) => on_circle([x, y], r),
                (None, None) => Vec::new(),
            };
            one.fits = Some(!t.broken);
            one.doubts.clear();
        }
    }

    /// Of the lines only those of the views. What stands outside of them is no view.
    pub fn keep_views(&self, page: &mut Page) {
        let in_view = |all: &[P], by: f64| {
            let mut views = self.views.iter();
            views.any(|v| all.iter().all(|p| holds(v, *p, by)))
        };
        let by = |dash: &str| if dash == "none" { 1.0 } else { BEYOND };
        page.lines
            .retain(|(ends, pen)| in_view(ends, by(pen.as_ref().map_or("none", |p| p.dash))));
        page.arcs.retain(|(c, pen)| {
            let ends = [c.from, c.from + c.sweep / 2.0, c.from + c.sweep];
            let on = |a: f64| {
                [
                    c.centre[0] + c.radius * a.cos(),
                    c.centre[1] + c.radius * a.sin(),
                ]
            };
            in_view(&ends.map(on), by(pen.dash))
        });
    }
}

fn on_circle([x, y]: P, r: f64) -> Vec<P> {
    let at = |n: f64| [x + r * (n * TAU / 3.0).cos(), y + r * (n * TAU / 3.0).sin()];
    [0.0, 1.0, 2.0].map(at).to_vec()
}

impl Truly {
    fn far(&self, p: P) -> f64 {
        let c = middle(&self.area);
        (p[0] - c[0]).hypot(p[1] - c[1])
    }

    /// One that the reader did not find.
    fn unread(&self, kind: Kind) -> Size {
        let is_there = |word: &str| self.text.split(' ').any(|w| w == word);
        let words = is_there("THRU").then(|| "THRU".to_string());
        Size {
            kind,
            text: self.text.clone(),
            value: self.value,
            tolerance: None,
            count: self.count,
            counted: self.count > 1,
            others: Vec::new(),
            words: words.into_iter().collect(),
            points: Vec::new(),
            fits: None,
            reference: false,
            basic: false,
            doubts: vec![Doubt::NotJoined],
            told: Vec::new(),
            alike: Vec::new(),
            corners: corners(&self.area),
            at: middle(&self.area),
        }
    }
}
