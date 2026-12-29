//! Prints for the first page of each PDF which number belongs to which place: by the reader, by the witness alone (#301), and by both
//! together, as JSON, one line for a file. For tests/ties/score.py.
//! Usage: cargo run --example ties -- <file.pdf>... Provenance: original code.

use pdf2sc_reader::Drawing;
use pdf2sc_reader::sizes::witness::{Joint, Sort, Witness, both, witness};
use pdf2sc_reader::sizes::{Kind, Size, Sizes};
use serde_json::{Value, json};

fn kind(sort: Sort) -> String {
    format!("{sort:?}").to_lowercase()
}

fn by_reader(s: &Size) -> Value {
    let kind = match s.kind {
        Kind::Length => "length",
        Kind::Diameter => "diameter",
        Kind::Radius => "radius",
        Kind::Angle => "angle",
    };
    let marked = !s.others.is_empty() || !s.doubts.is_empty() || s.fits == Some(false);
    json!({"kind": kind, "text": s.text, "values": s.value, "others": s.others, "at": s.at, "points": s.points, "marked": marked})
}

fn alone(w: &Witness, n: usize) -> Value {
    let c = &w.claims[n];
    let mut out =
        json!({"kind": kind(c.sort), "text": c.text, "values": c.values, "box": c.corners});
    let Some(t) = w.ties.iter().find(|t| t.claim == n) else {
        return out;
    };
    let s = &w.spans[t.span];
    let scale = w.scale.map(|s| s.0);
    out["points"] = json!(s.points(c.sort, t.value.or(c.values.first().copied()), scale));
    out["feet"] = json!(s.feet);
    out["way"] = json!(format!("{:?}", s.way));
    out["view"] = json!(s.view.map(|v| w.views[v]));
    out["stands"] = json!(t.evidence.stands);
    out["length"] = json!(format!("{:?}", t.evidence.length));
    out["turned_well"] = json!(t.evidence.turned_well);
    out["rival"] = json!(t.evidence.rival);
    out["margin"] = json!(t.next.map(|n| n.1));
    out["unsure"] = json!(
        t.unsure
            .iter()
            .map(|u| format!("{u:?}"))
            .collect::<Vec<_>>()
    );
    out["marked"] = json!(!t.unsure.is_empty());
    out
}

fn joint(w: &Witness, j: &Joint) -> Value {
    let c = &w.claims[j.claim];
    json!({
        "kind": kind(c.sort), "text": c.text, "values": c.values, "source": format!("{:?}", j.source), "points": j.points,
        "second": j.second, "marked": j.marked,
    })
}

fn as_json(sizes: &Sizes, w: &Witness) -> Value {
    let spans = w.spans.iter().map(|s| {
        json!({"way": format!("{:?}", s.way), "from": s.from, "to": s.to, "feet": s.feet, "view": s.view, "round": s.round, "angle": s.angle, "arms": s.arms})
    });
    json!({
        "reader": sizes.sizes.iter().map(by_reader).collect::<Vec<_>>(),
        "witness": (0..w.claims.len()).map(|n| alone(w, n)).collect::<Vec<_>>(),
        "both": both(sizes, w).iter().map(|j| joint(w, j)).collect::<Vec<_>>(),
        "spans": spans.collect::<Vec<_>>(), "views": w.views,
        "scale": w.scale.map(|s| s.0), "details": w.details, "not_to_scale": w.not_to_scale,
    })
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    for path in std::env::args().skip(1) {
        let page = Drawing::open(std::fs::read(path)?)?.read(0);
        let line = page.and_then(|page| {
            let sizes = page.sizes()?;
            Ok(as_json(&sizes, &witness(&page, &sizes)?))
        });
        println!(
            "{}",
            line.unwrap_or_else(|why| json!({"refused": why.to_string()}))
        );
    }
    Ok(())
}
