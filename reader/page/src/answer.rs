//! The answer about one page of a PDF, as the page takes it.
//! Provenance: the form is that of `readPage` in `web/page/read.js`, of this repository.

use crate::{assumed, picture, sheet, size};
use pdf2sc_reader::sizes::{Both, By, Sizes};
use pdf2sc_reader::{Drawing, Page, Refusal};
use serde_json::{Value, json};

const READER: &str = "pdf2sc text reader 2";
/// Of the page: with such a picture and no text it is a scan.
const SCAN: f64 = 0.3;

/// No sizes, and why. `state`: one of those that the page has words for (proposals.js).
fn none(state: &str, others: Vec<Value>, tell: Vec<String>) -> Value {
    json!({
        "state": state, "turn": 0, "unit": null, "scale": {"state": "none"}, "sizes": [], "others": others, "tell": tell,
        "lines": null, "projection": null,
    })
}

fn refused(why: Refusal) -> Value {
    match why {
        Refusal::TooMuch | Refusal::Crowded => none("too much", Vec::new(), Vec::new()),
        _ => none(
            "failed",
            Vec::new(),
            vec![format!("This PDF was not read: {why}.")],
        ),
    }
}

fn read(page: &Page, sizes: &Sizes) -> Value {
    let drawn = picture::is_drawn(page, sizes);
    let is_picture = picture::is_picture(page, sizes);
    let lost = sheet::lost(page, sizes, is_picture);
    let mut notes: Vec<_> = sizes.notes.iter().collect();
    notes.sort_by(|a, b| {
        let [x, y] = [0, 1].map(|i| a.at[i].total_cmp(&b.at[i]));
        y.then(x)
    });
    let on = [page.width, page.height];
    let all = sizes.sizes.iter().map(|s| size::size(s, &sizes.frames));
    let off = sizes.holes.iter().flat_map(|h| &h.off).map(size::off);
    let all = all.chain(off);
    let all: Vec<Value> = all.chain(notes.iter().map(|n| size::note(n, on))).collect();
    let by = sizes.by.map(|by| match by {
        By::Words => "words",
        By::Sizes => "sizes",
    });
    let both = |b: &Both| json!({"mm": b.mm, "inch": b.inch, "apart": b.apart});
    let units: Vec<String> = sizes.units.iter().map(ToString::to_string).collect();
    let marks = &sizes.marks;
    json!({
        "state": "read", "reader": READER, "turn": -sizes.way, "unit": sizes.unit.map(|u| u.to_string()), "units": units, "by": by,
        "marks": {"mm": marks.mm, "inch": marks.inch, "none": marks.none}, "both": sizes.both.as_ref().map(both),
        "foreign": sizes.foreign, "scale": sheet::scale(sizes), "general": sheet::general(&sizes.general),
        "covered": page.pictured > sheet::PICTURE, "drawn": drawn, "picture": is_picture || drawn,
        "title": sheet::title(&sizes.title), "sizes": all, "others": sheet::others(page, sizes), "joined": sizes.joined,
        "tell": sheet::tell(page, sizes, &lost), "lost": lost, "plan": sizes.plan.unwrap_or(0),
        "lines": page.linework(sizes.holes.as_ref()).filter(|l| !l.is_empty()).map(|l| sheet::lines(&l)), "projection": page.projection(),
        "assumed": assumed::all(page, sizes),
    })
}

fn look(page: &Page) -> Value {
    if page.texts.is_empty() {
        let is_scan = page.pictured > SCAN || (page.lines.is_empty() && page.arcs.is_empty());
        let state = if is_scan { "scan" } else { "no text" };
        return none(state, sheet::comments(page), Vec::new());
    }
    match page.sizes() {
        Ok(sizes) => read(page, &sizes),
        Err(why) => refused(why),
    }
}

/// `number`: which page, from 0. `width` and `height` are those that the places are for.
pub fn answer(bytes: Vec<u8>, number: usize) -> Value {
    match Drawing::open(bytes).and_then(|d| d.look(number)) {
        Ok(page) => {
            let mut out = look(&page);
            out["width"] = json!(page.width);
            out["height"] = json!(page.height);
            out
        }
        Err(why) => refused(why),
    }
}
