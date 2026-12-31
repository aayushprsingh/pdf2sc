//! What the file of dimensions says about the whole drawing: its lines by their kind, which way its views stand, its general
//! tolerance, its title block and its scale.
//! Provenance: port of `useLines` and `factorScale` in
//! `web/page/filled-in.js`, of this repository.

use crate::choice::Choice;
use pdf2sc_plugin::file::{self, New};
use pdf2sc_plugin::short;
use pdf2sc_plugin::size_lines::SizeLines;
use pdf2sc_reader::sizes::{For, Holes, Question, Rule, Sizes, State, Title};
use pdf2sc_reader::{LineKind, Page};
use serde_json::{Value, json};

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

fn written(all: &[LineKind]) -> Value {
    all.iter()
        .map(|k| json!({"width": k.width, "dash": k.dash, "lines": k.lines, "arcs": k.arcs}))
        .collect()
}

/// The lines by their kind, the widest first; none when a file cannot hold them all: some alone would be another drawing.
pub fn lines(page: &Page, holes: Option<&Holes>) -> Value {
    let all = page.linework(holes);
    all.map_or(Value::Null, |all| written(&all))
}

/// All of them, also when they are more than a file can hold.
pub fn all_lines(page: &Page) -> New<Vec<file::LineKind>> {
    serde_json::from_value(written(&page.line_kinds(None)))
        .map_or_else(|_| New::default(), New::says)
}

/// Those that belong to a size by their form, as the file has its lines.
pub fn size_lines(page: &Page) -> SizeLines {
    let its = page.of_sizes();
    let line = |(i, sure): &(usize, bool)| {
        let [a, b] = page.lines[*i].0;
        ([a[0], a[1], b[0], b[1]], *sure)
    };
    let arc = |(i, sure): &(usize, bool)| {
        let c = &page.arcs[*i].0;
        ([c.centre[0], c.centre[1], c.radius, c.from, c.sweep], *sure)
    };
    SizeLines {
        lines: its.lines.iter().map(line).collect(),
        arcs: its.arcs.iter().map(arc).collect(),
        ends: its
            .ends
            .iter()
            .map(|(_, [a, b])| [a[0], a[1], b[0], b[1]])
            .collect(),
    }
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

/// Why it is not clear, in the words of the drawing: each size says so, because nobody knows which ones it is for.
pub fn general_open(sizes: &Sizes) -> Option<String> {
    let one = |q: &Question| format!("\"{}\": {}", q.text, q.why);
    let all: Vec<String> = sizes.general.questions.iter().map(one).collect();
    (!all.is_empty()).then(|| all.join("; "))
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

/// What is taken for the whole sheet although not all on it agrees or says so in words: the rows of the report, and what stands behind each.
pub fn assumed(page: &Page, sizes: &Sizes, choice: Option<&Choice>) -> Vec<[String; 2]> {
    let mut about = Vec::new();
    let scale = &sizes.scale;
    // When it fits the lines in the other unit, the unit is what is wrong, and that is said.
    let plain = choice.map_or(scale, |c| &c.plain.scale);
    if [scale, plain].iter().all(|s| s.state == State::Differ) {
        let said = scale.said.as_deref().unwrap_or_default();
        about.push([
            format!("The scale {said} does not fit the lines: the sizes were used"),
            "The scale in the title block is another one than that of the lines.".into(),
        ]);
    }
    if let Some(which) = page.projection().filter(|_| page.projection_is_drawn()) {
        about.push([
            format!("Assumed: {which}-angle projection, from the symbol on the sheet"),
            "No word on the sheet names it. If the symbol is wrong, the part is mirrored.".into(),
        ]);
    }
    about
}
