//! The last step of the new way before the check (#301): the body of slice 9 and the features and depths of slices 10 and 10b
//! as the steps that the plugin's builder writes today (`build::steps`), so that the design, the solid and the check of `main`
//! take them as they take their own. Each length is a plain number of mm: the new way has no parameters yet.
//! The frame of slice 10 is that of the design: x to the right of the front view, y away, z up.
//! Provenance: original code; the commands and their fields are those of `plugin/src/build/steps.rs`.

use super::{Stop, stop};
use pdf2sc_depth::Reach;
use pdf2sc_features::{Feature, Frame, Mouth, Role, Shape};
use pdf2sc_plugin::build::steps::{BODY, SKETCH, Step};
use pdf2sc_plugin::measure::tidy;
use pdf2sc_sheet::{Deep, Slice};
use serde_json::{Value, json};

const PLANES: [&str; 3] = ["YZ", "XZ", "XY"];

pub struct Script {
    pub steps: Vec<Step>,
    /// What the features have and the part has not, each as a sentence without its full stop.
    pub not: Vec<String>,
}

fn mm(n: f64) -> String {
    let text = tidy(n, 6);
    let text = if text == "-0" { "0".into() } else { text };
    format!("{text} mm")
}

/// The two other edges of the body, the lower one first.
fn others(axis: usize) -> [usize; 2] {
    match axis {
        0 => [1, 2],
        1 => [0, 2],
        _ => [0, 1],
    }
}

struct Writer {
    steps: Vec<Step>,
    /// What is taken off each place of the frame: the axis of a turned part is the axis X of the design.
    shift: [f64; 3],
    count: usize,
}

impl Writer {
    fn add(&mut self, command: &str, args: Value) {
        self.steps.push((command.into(), args));
    }

    /// A place of a sketch across `axis`, from two lengths along the two other edges. On the plane XZ the second direction of
    /// a sketch is that of -z.
    fn spot(&self, axis: usize, at: [f64; 2]) -> Value {
        let [u, v] = others(axis);
        let (a, b) = (at[0] - self.shift[u], at[1] - self.shift[v]);
        json!([mm(a), mm(if axis == 1 { -b } else { b })])
    }

    fn sketch(&mut self, axis: usize, offset: f64, name: &str) {
        let mut args = json!({"plane": PLANES[axis], "name": format!("{BODY}, {name}")});
        let offset = offset - self.shift[axis];
        if offset.abs() > 1e-9 {
            args["offset"] = json!(mm(offset));
        }
        self.add("sketch.create", args);
    }

    fn feature(&mut self, command: &str, mut args: Value, name: &str) {
        let is_first = self.count == 0;
        args["sketch"] = json!(SKETCH);
        args["name"] = json!(format!("{BODY}, {name}"));
        args["operation"] = json!(if is_first { "new" } else { "cut" });
        if is_first {
            args["body_name"] = json!(BODY);
        } else {
            args["targets"] = json!([BODY]);
        }
        self.add("sketch.finish", json!({}));
        self.add(command, args);
        self.count += 1;
    }

    fn box_(&mut self, axis: usize, low: [f64; 2], high: [f64; 2]) {
        let corners = [low, [high[0], low[1]], high, [low[0], high[1]], low];
        let points: Vec<Value> = corners.iter().map(|c| self.spot(axis, *c)).collect();
        self.add("sketch.line", json!({"points": points, "infer": false}));
    }

    fn round(&mut self, axis: usize, at: [f64; 2], diameter: f64) {
        let centre = self.spot(axis, at);
        self.add(
            "sketch.circle.center",
            json!({"center": centre, "diameter": mm(diameter)}),
        );
    }

    fn pushed(&mut self, span: [f64; 2], name: &str) {
        self.feature(
            "solid.extrude",
            json!({"distance": mm(span[1] - span[0])}),
            name,
        );
    }

    /// The side of a turned part from `from` to `to` along its axis and from `low` to `high` away from it, turned once around.
    fn turned(&mut self, [from, to]: [f64; 2], [low, high]: [f64; 2], name: &str) {
        self.sketch(1, self.shift[1], name);
        let corners = [
            [from, low],
            [to, low],
            [to, high],
            [from, high],
            [from, low],
        ];
        // As `Script::revolve` of the builder draws it: in the plane of the front view, above the axis.
        let points: Vec<Value> = corners
            .iter()
            .map(|c| json!([mm(c[0] - self.shift[0]), mm(-c[1])]))
            .collect();
        self.add("sketch.line", json!({"points": points, "infer": false}));
        self.feature("solid.revolve", json!({"axis": "X"}), name);
    }
}

/// The mouth of a hole: wider than the hole, and not as deep.
pub fn is_mouth(feature: &Feature) -> bool {
    matches!(feature.role, Role::Mouth { .. })
}

/// From where to where a feature goes along its axis. None: its depth is open.
fn span(reach: &Reach, long: f64) -> Option<[f64; 2]> {
    let ends = match (reach.depth.deep?, reach.from, reach.to) {
        (_, Some(from), Some(to)) => [from.min(to), from.max(to)],
        (Deep::Through, ..) => [0.0, long],
        _ => return None,
    };
    (ends[1] - ends[0] > 1e-6 && ends.iter().all(|e| e.is_finite())).then_some(ends)
}

/// The steps of the part. `features` and `reaches` are those of slices 10 and 10b, one reach for each feature.
pub fn script(frame: &Frame, features: &[&Feature], reaches: &[&Reach]) -> Result<Script, Stop> {
    let no = |why: &str| Err(stop(Slice::Report, why));
    let long = frame.long;
    if long.iter().any(|l| !l.is_finite() || *l <= 0.0) {
        return no("a body without three lengths");
    }
    if features.len() != reaches.len() {
        return Err(stop(Slice::Depth, "a feature without a depth"));
    }
    let mut w = Writer {
        steps: Vec::new(),
        shift: [0.0; 3],
        count: 0,
    };
    let mut not = Vec::new();
    match frame.turned {
        None => {
            w.sketch(2, 0.0, "body");
            w.box_(2, [0.0, 0.0], [long[0], long[1]]);
            w.pushed([0.0, long[2]], "body");
        }
        Some(0) => {
            if (long[1] - long[2]).abs() > 1e-6 {
                return no("a turned part that is not round");
            }
            w.shift = [0.0, long[1] / 2.0, long[2] / 2.0];
            w.turned([0.0, long[0]], [0.0, long[1] / 2.0], "body");
        }
        Some(_) => return no("a turned part whose axis does not lie level in its front view"),
    }
    let mut number = 0;
    for (feature, reach) in features.iter().zip(reaches) {
        number += 1;
        let axis = feature.axis.min(2);
        if let Shape::Ring { diameter, from, to } = feature.shape {
            if frame.turned != Some(0) || axis != 0 {
                return no("a ring on a part that is not turned");
            }
            let name = format!("ring {number}");
            w.turned([from, to], [diameter / 2.0, long[1] / 2.0 + 1.0], &name);
            continue;
        }
        let Some(ends) = span(reach, long[axis]) else {
            if is_mouth(feature) {
                // The hole is built without it, and the part says so: its doubt stands in the report as well.
                not.push(format!("the mouth {number} of a hole, which has no depth"));
                continue;
            }
            return Err(stop(Slice::Depth, "a depth that is open"));
        };
        let what = match &feature.role {
            Role::Mouth {
                kind: Mouth::Countersink,
                ..
            } => {
                not.push(format!("the countersink of hole {number}"));
                continue;
            }
            Role::Mouth { .. } => "counterbore",
            Role::Tapped(_) => "thread hole",
            Role::Slot => "slot",
            Role::Step => "step",
            Role::Groove => "groove",
            Role::Ring => "ring",
            Role::Hole => "hole",
        };
        let name = format!("{what} {number}");
        match feature.shape {
            Shape::Round { diameter } => {
                w.sketch(axis, ends[0], &name);
                w.round(axis, feature.at, diameter);
                w.pushed(ends, &name);
            }
            Shape::Step { low, high } => {
                w.sketch(axis, ends[0], &name);
                w.box_(axis, low, high);
                w.pushed(ends, &name);
            }
            Shape::Slot {
                long: its,
                wide,
                along,
            } => {
                // Two rounds and the box between them: the same room as two half rounds and two lines.
                let k = usize::from(others(axis)[1] == along);
                let half = ((its - wide) / 2.0).max(0.0);
                let end = |sign: f64| {
                    let mut at = feature.at;
                    at[k] += sign * half;
                    at
                };
                let (mut low, mut high) = (end(-1.0), end(1.0));
                low[1 - k] -= wide / 2.0;
                high[1 - k] += wide / 2.0;
                for (i, sign) in [-1.0, 1.0].iter().enumerate() {
                    let name = format!("{name}, end {}", i + 1);
                    w.sketch(axis, ends[0], &name);
                    w.round(axis, end(*sign), wide);
                    w.pushed(ends, &name);
                }
                if half > 1e-6 {
                    w.sketch(axis, ends[0], &name);
                    w.box_(axis, low, high);
                    w.pushed(ends, &name);
                }
            }
            Shape::Ring { .. } => {}
        }
    }
    Ok(Script {
        steps: w.steps,
        not,
    })
}
