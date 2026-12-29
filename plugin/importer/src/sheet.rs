//! What the file of dimensions says about the whole drawing: its lines by their kind, which way its views stand, its general
//! tolerance, its title block and its scale.
//! Provenance: port of `linework` in `web/page/linework.js`, and of `useLines` and `factorScale` in
//! `web/page/filled-in.js`, of this repository.

use pdf2sc_plugin::file::{LineKind, New};
use pdf2sc_plugin::short;
use pdf2sc_reader::Page;
use pdf2sc_reader::shapes::Arc;
use pdf2sc_reader::sizes::{ByNote, For, Holes, Rule, Sizes, Title};
use serde_json::{Value, json};

/// As many as docs/format.md allows.
const MOST_KINDS: usize = 20;
const MOST_LINES: usize = 8000;

pub fn round(n: f64, digits: i32) -> f64 {
    let by = 10_f64.powi(digits);
    // + 0.0: no minus before a zero.
    (n * by).round() / by + 0.0
}

fn place(n: f64) -> f64 {
    round(n, 3)
}

pub fn far([a, b]: [[f64; 2]; 2]) -> f64 {
    (b[0] - a[0]).hypot(b[1] - a[1])
}

struct Kind {
    width: f64,
    dash: &'static str,
    lines: Vec<Value>,
    arcs: Vec<Value>,
}

fn kind<'a>(all: &'a mut Vec<Kind>, width: f64, dash: &'static str) -> &'a mut Kind {
    let is = |k: &Kind| k.width == width && k.dash == dash;
    let i = all.iter().position(is).unwrap_or_else(|| {
        all.push(Kind {
            width,
            dash,
            lines: Vec::new(),
            arcs: Vec::new(),
        });
        all.len() - 1
    });
    &mut all[i]
}

/// `holes`: the mark at the origin of a table of holes is no hole.
fn kinds(page: &Page, holes: Option<&Holes>) -> Vec<Kind> {
    let mut all = Vec::new();
    for ([a, b], pen) in &page.lines {
        // A line without a pen was drawn as a thin filled box.
        let (width, dash) = pen.as_ref().map_or((0.0, "none"), |p| (p.width, p.dash));
        let line = json!([a[0], a[1], b[0], b[1]].map(place));
        kind(&mut all, width, dash).lines.push(line);
    }
    let is_mark = |a: &Arc| {
        holes.is_some_and(|h| far([a.centre, h.origin]) < 0.1 && (a.radius - h.radius).abs() < 0.1)
    };
    for (arc, pen) in page.arcs.iter().filter(|a| !is_mark(&a.0)) {
        let [x, y, r] = [arc.centre[0], arc.centre[1], arc.radius].map(place);
        let [from, sweep] = [arc.from, arc.sweep].map(|n| round(n, 5));
        let arc = json!([x, y, r, from, sweep]);
        kind(&mut all, pen.width, pen.dash).arcs.push(arc);
    }
    all.sort_by(|a, b| b.width.total_cmp(&a.width));
    all
}

fn written(all: &[Kind]) -> Value {
    all.iter()
        .map(|k| json!({"width": k.width, "dash": k.dash, "lines": k.lines, "arcs": k.arcs}))
        .collect()
}

/// The lines by their kind, the widest first; none when a file cannot hold them all: some alone would be another drawing.
pub fn lines(page: &Page, holes: Option<&Holes>) -> Value {
    let all = kinds(page, holes);
    if all.len() > MOST_KINDS || page.lines.len() + page.arcs.len() > MOST_LINES {
        return Value::Null;
    }
    written(&all)
}

/// All of them, also when they are more than a file can hold.
pub fn all_lines(page: &Page) -> New<Vec<LineKind>> {
    serde_json::from_value(written(&kinds(page, None))).map_or_else(|_| New::default(), New::says)
}

/// Only when it holds without a question.
pub fn general(sizes: &Sizes) -> Option<Value> {
    let g = Some(&sizes.general).filter(|g| g.sure())?;
    let rule = |r: &Rule| {
        let (of, places) = match r.of {
            For::All => ("all", None),
            For::Decimals(places) => ("decimals", places),
            For::Fractions => ("fraction", None),
            For::Angles => ("angle", None),
        };
        json!({"for": of, "places": places, "upper": r.tolerance.upper, "lower": r.tolerance.lower})
    };
    let rules: Vec<Value> = match g.standard {
        Some(_) => Vec::new(),
        None => g.rules.iter().map(rule).collect(),
    };
    let text = short(&g.text, 500);
    Some(json!({"from": "drawing", "text": text, "standard": g.standard, "rules": rules}))
}

/// The row about a note that makes the sizes without a tolerance exact.
pub fn by_note(said: &ByNote) -> Option<[String; 2]> {
    let exact = said.exact.as_ref()?;
    let text = short(&exact.text, 200);
    let (row, more) = if exact.all {
        (
            "Sizes without a tolerance are exact, by a note on the sheet",
            "They are basic: the general tolerance is not written at them. How exact they have to be stands in the tolerance frames.",
        )
    } else {
        (
            "No general tolerance is used: a note calls some sizes basic",
            "Its words can limit it to some sizes, and it is not sure to which. Look which sizes the general tolerance is for.",
        )
    };
    Some([row.into(), format!("The note says \"{text}\". {more}")])
}

pub fn title(t: &Title, scale: Option<&String>) -> Value {
    let cut = |text: Option<&String>| text.map(|t| short(t, 200)).filter(|t| !t.is_empty());
    json!({
        "part_name": cut(t.part_name.text.as_ref()),
        "drawing_number": cut(t.drawing_number.text.as_ref()),
        "revision": cut(t.revision.text.as_ref()),
        "material": cut(t.material.text.as_ref()),
        "scale": cut(scale),
    })
}

/// The known length of the file: the longest one that fits the scale, or a level line of the page as long as the scale says.
/// `per_point`: how long a point of the page is on the part.
pub fn known(list: &[Value], per_point: f64, page: &Page) -> Value {
    let long = |d: &Value| -> Option<(f64, Value)> {
        let [a, b]: [[f64; 2]; 2] = serde_json::from_value(d.get("points")?.clone()).ok()?;
        let (value, long) = (d.get("value")?.as_f64()?, far([a, b]));
        let fits = d["kind"] == "length" && (long * per_point / value - 1.0).abs() < 0.01;
        let text = short(d["text"].as_str()?, 80);
        fits.then(|| {
            let known = json!({"from": a, "to": b, "distance": value, "text": text});
            (long, known)
        })
    };
    let longest = list.iter().filter_map(long);
    let longest = longest.max_by(|a, b| a.0.total_cmp(&b.0));
    longest.map_or_else(
        || {
            let at = |part: f64| [place(page.width * part), place(page.height / 2.0)];
            let (from, to) = (at(0.1), at(0.9));
            let distance = round(far([from, to]) * per_point, 5);
            json!({"from": from, "to": to, "distance": distance, "text": distance.to_string()})
        },
        |l| l.1,
    )
}
