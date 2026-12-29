//! The true answers of the slices before, read from the JSON that sheets/key.py writes, as the seam types of `sheet`; and what
//! the slice found, as JSON for sheets/judge.py. For the examples and the tests only: the crate itself reads no file.
//! Provenance: original code. serde_json (MIT or Apache-2.0) reads and writes.

use pdf2sc_features::{Arc, Dash, Doubt, Drawn, Feature, Features, Left, Line, Role, Shape, Sheet};
use pdf2sc_sheet::{
    Area, Body, Claim, Form, Holds, Projection, Raised, Reading, Settled, Shows, Slice, Sort, Span,
    Tied, Unit, View, Views,
};
use serde_json::{Value, json};

/// The doubts of a test: what a slice before raised, as its words, and what this slice and the next raise.
#[derive(Clone, Debug, PartialEq)]
pub enum Any {
    Before(String),
    Features(Doubt),
    /// Made by the example of slice 10b only, which uses this file too.
    #[allow(dead_code)]
    Depth(String),
}

impl From<Doubt> for Any {
    fn from(doubt: Doubt) -> Self {
        Self::Features(doubt)
    }
}

pub struct Owned {
    pub drawn: Drawn,
    pub views: Views<Any>,
    pub readings: Vec<Claim<Reading, Any>>,
    pub spans: Vec<Claim<Span, Any>>,
    pub ties: Vec<Claim<Tied, Any>>,
    pub settled: Settled<Any>,
    pub body: Body<Any>,
}

impl Owned {
    pub fn sheet(&self) -> Sheet<'_, Any> {
        Sheet {
            drawn: &self.drawn,
            views: &self.views,
            readings: &self.readings,
            spans: &self.spans,
            ties: &self.ties,
            settled: &self.settled,
            body: &self.body,
        }
    }
}

type Res<T> = Result<T, String>;

fn number(v: &Value, what: &str) -> Res<f64> {
    v.as_f64().ok_or(format!("{what}: no number"))
}

fn numbers<const N: usize>(v: &Value, what: &str) -> Res<[f64; N]> {
    let all: Option<Vec<f64>> = v
        .as_array()
        .and_then(|a| a.iter().map(Value::as_f64).collect());
    all.and_then(|a| a.try_into().ok())
        .ok_or(format!("{what}: not {N} numbers"))
}

fn list<'a>(v: &'a Value, name: &str) -> impl Iterator<Item = &'a Value> {
    v[name].as_array().into_iter().flatten()
}

fn slice(name: &str) -> Slice {
    Slice::ALL
        .into_iter()
        .find(|s| s.name() == name)
        .unwrap_or(Slice::Page)
}

/// A claim with the doubts that the key gives it: `[{"by": "ties", "what": "..."}]`.
fn claim<T>(value: T, doubts: &Value) -> Claim<T, Any> {
    let mut out = Claim::only(value);
    for d in doubts.as_array().into_iter().flatten() {
        out.doubt(
            slice(d["by"].as_str().unwrap_or("")),
            Any::Before(d["what"].as_str().unwrap_or("").into()),
        );
    }
    out
}

fn dash(v: &Value) -> Dash {
    match v.as_str() {
        Some("dash") => Dash::Dash,
        Some("chain") => Dash::Chain,
        _ => Dash::None,
    }
}

fn unit(v: &Value) -> Option<Unit> {
    match v.as_str() {
        Some("mm") => Some(Unit::Mm),
        Some("inch") => Some(Unit::Inch),
        _ => None,
    }
}

fn sort(v: &Value) -> Sort {
    match v.as_str().unwrap_or("") {
        "length" => Sort::Length,
        "diameter" => Sort::Diameter,
        "radius" => Sort::Radius,
        "angle" => Sort::Angle,
        "thread" => Sort::Thread,
        "depth" => Sort::Depth,
        "chamfer" => Sort::Chamfer,
        "general" => Sort::General,
        "nothing" => Sort::Nothing,
        _ => Sort::Other,
    }
}

pub fn read(v: &Value) -> Res<Owned> {
    let mut drawn = Drawn::default();
    for l in list(&v["drawn"], "lines") {
        let (a, b) = (numbers(&l["a"], "a line")?, numbers(&l["b"], "a line")?);
        drawn.lines.push(Line {
            a,
            b,
            width: number(&l["width"], "a width")?,
            dash: dash(&l["dash"]),
        });
    }
    for a in list(&v["drawn"], "arcs") {
        drawn.arcs.push(Arc {
            centre: numbers(&a["centre"], "an arc")?,
            radius: number(&a["radius"], "a radius")?,
            from: number(&a["from"], "an arc")?,
            sweep: number(&a["sweep"], "an arc")?,
            width: number(&a["width"], "a width")?,
            dash: dash(&a["dash"]),
        });
    }
    let index = |v: &Value| v.as_u64().map(|n| n as usize);
    let mut views = Vec::new();
    for one in list(v, "views") {
        let view = View {
            area: Area::of(numbers(&one["area"], "a view")?),
            part: index(&one["part"]).unwrap_or(0),
            in_line: list(one, "in_line").filter_map(index).collect(),
        };
        views.push(claim(view, &one["doubts"]));
    }
    let projection = |v: &Value| {
        if v.as_str() == Some("first") {
            Projection::First
        } else {
            Projection::Third
        }
    };
    let mut readings = Vec::new();
    for (n, r) in list(v, "readings").enumerate() {
        let holds = match (&r["holds"]["named"], &r["holds"]["each"]) {
            (Value::String(name), _) => Holds::Named(name.clone()),
            (_, each @ Value::String(_)) => Holds::Each {
                sort: sort(each),
                marked: None,
            },
            _ => Holds::Here,
        };
        let reading = Reading {
            run: index(&r["run"]).unwrap_or(n),
            sort: sort(&r["sort"]),
            text: r["text"].as_str().unwrap_or("").into(),
            value: r["value"].as_f64(),
            limits: None,
            count: r["count"].as_u64().unwrap_or(1) as u32,
            counted: r["counted"].as_bool().unwrap_or(false),
            reference: r["reference"].as_bool().unwrap_or(false),
            unit: unit(&r["unit"]),
            holds,
        };
        readings.push(claim(reading, &r["doubts"]));
    }
    let mut spans = Vec::new();
    for s in list(v, "spans") {
        let shows = match (&s["shows"]["round"], &s["shows"]["angle"]) {
            (round @ Value::Array(_), _) => {
                let [x, y, radius] = numbers(round, "a round")?;
                Shows::Round {
                    middle: [x, y],
                    radius,
                }
            }
            (_, corner @ Value::Array(_)) => Shows::Angle {
                corner: numbers(corner, "an angle")?,
            },
            _ => Shows::Length,
        };
        let span = Span {
            view: index(&s["view"]),
            from: numbers(&s["from"], "a span")?,
            to: numbers(&s["to"], "a span")?,
            shows,
        };
        spans.push(claim(span, &s["doubts"]));
    }
    let mut ties = Vec::new();
    for t in list(v, "ties") {
        let tied = Tied {
            reading: index(&t["reading"]).ok_or("a tie without its reading")?,
            span: index(&t["span"]),
            stands: t["stands"].as_bool().unwrap_or(true),
            fits: t["fits"].as_bool(),
        };
        ties.push(claim(tied, &t["doubts"]));
    }
    let (s, b) = (&v["settled"], &v["body"]);
    let scales = list(s, "scales")
        .enumerate()
        .map(|(i, k)| claim(k.as_f64(), &s["doubts"]["scales"][i]));
    let settled = Settled {
        unit: claim(unit(&s["unit"]).ok_or("no unit")?, &s["doubts"]["unit"]),
        projection: claim(projection(&s["projection"]), &s["doubts"]["projection"]),
        scales: scales.collect(),
    };
    let form = match b["form"].as_str() {
        Some("turned") => Form::Turned,
        Some("flat") => Form::Flat,
        _ => Form::Prismatic,
    };
    let long = |i: usize| claim(b["long"][i].as_f64(), &b["doubts"]["long"][i]);
    let body = Body {
        form: claim(form, &b["doubts"]["form"]),
        long: [long(0), long(1), long(2)],
    };
    let fit = list(v, "fit").map(projection).collect();
    Ok(Owned {
        drawn,
        views: Views { views, fit },
        readings,
        spans,
        ties,
        settled,
        body,
    })
}

pub fn doubts(all: &[Raised<Any>]) -> Vec<Value> {
    all.iter()
        .map(|d| json!({"by": d.by.name(), "what": format!("{:?}", d.what)}))
        .collect()
}

pub fn feature(claim: &Claim<Feature, Any>) -> Value {
    let f = claim.value();
    let shape = match &f.shape {
        Shape::Round { diameter } => json!({"is": "round", "diameter": diameter}),
        Shape::Slot { long, wide, along } => {
            json!({"is": "slot", "long": long, "wide": wide, "along": along})
        }
        Shape::Step { low, high } => json!({"is": "step", "low": low, "high": high}),
        Shape::Ring { diameter, from, to } => {
            json!({"is": "ring", "diameter": diameter, "from": from, "to": to})
        }
    };
    let role = match &f.role {
        Role::Hole => json!({"is": "hole"}),
        Role::Mouth { kind, of, angle } => {
            json!({"is": format!("{kind:?}").to_lowercase(), "of": of, "angle": angle})
        }
        Role::Tapped(t) => {
            json!({"is": "tapped", "name": t.name, "nominal": t.nominal, "pitch": t.pitch, "deep": t.deep, "left_hand": t.left_hand})
        }
        Role::Slot => json!({"is": "slot"}),
        Role::Step => json!({"is": "step"}),
        Role::Groove => json!({"is": "groove"}),
        Role::Ring => json!({"is": "ring"}),
    };
    let seen = f.seen.iter().map(|s| json!({"view": s.view, "from": s.from, "to": s.to, "numbered": s.numbered, "closed": s.closed}));
    json!({
        "shape": shape, "role": role, "axis": f.axis, "at": f.at, "view": f.view, "said": f.said, "pattern": f.pattern,
        "far_side": f.far_side, "hidden": f.hidden, "seen": seen.collect::<Vec<_>>(), "doubts": doubts(claim.doubts()),
    })
}

pub fn told(found: &Features<Any>) -> Value {
    let left = |l: &Left| match l {
        Left::Line { view, line } => json!({"view": view, "line": line}),
        Left::Round { view, arc } => json!({"view": view, "arc": arc}),
    };
    let rest = found.rest.value();
    let patterns = found
        .patterns
        .iter()
        .map(|p| json!({"members": p.members, "circle": p.circle, "reading": p.reading}));
    json!({
        "body": found.frame.as_ref().map(|f| json!({"long": f.long, "turned": f.turned})),
        "features": found.features.iter().map(feature).collect::<Vec<_>>(),
        "patterns": patterns.collect::<Vec<_>>(),
        "rest": {"lines": rest.lines.iter().map(left).collect::<Vec<_>>(), "readings": rest.readings, "unread": rest.unread, "doubts": doubts(found.rest.doubts())},
    })
}
