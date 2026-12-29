//! What the importer has after each of its steps, for tests/sheets/steps.py (#266): the sizes that it read, the views that it found
//! and their lines, and the part. The steps after one can be given the true answer of it (steps/truth.rs). It is not in the plugin
//! that a person gets, and changes nothing there.
//! Provenance: original code; the steps are those of `open` in lib.rs.

mod truth;

use crate::design::{FIRST, More, design};
use crate::edges::Skin;
use crate::features::written;
use crate::part::Why;
use crate::sha256::sha256;
use crate::sizes::{Source, read};
use crate::tried::{Answers, Tried, tried};
use pdf2sc_plugin::build::given::{Turn, sizes_of};
use pdf2sc_plugin::build::page::{Arc, Line, Role, View, bounds, views_of};
use pdf2sc_plugin::build::sides::roles;
use pdf2sc_plugin::build::turned::without_marks;
use pdf2sc_plugin::build::views::{Chosen, marks};
use pdf2sc_plugin::file::{File, New, Projection};
use pdf2sc_reader::sizes::{About, Doubt, Kind, Note, Size, Sizes};
use pdf2sc_reader::{Drawing, Refusal};
use serde_json::{Value, json};
use truth::Truth;

/// Which true answers the importer gets. Each one has those before it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum Given {
    #[default]
    Nothing,
    Texts,
    Views,
    Ties,
}

impl Given {
    pub fn new(level: u64) -> Self {
        match level {
            0 => Given::Nothing,
            1 => Given::Texts,
            2 => Given::Views,
            _ => Given::Ties,
        }
    }
}

fn name(kind: Kind) -> &'static str {
    match kind {
        Kind::Length => "length",
        Kind::Diameter => "diameter",
        Kind::Radius => "radius",
        Kind::Angle => "angle",
    }
}

fn said(doubts: &[Doubt]) -> Vec<String> {
    doubts.iter().map(ToString::to_string).collect()
}

fn size(s: &Size, per_point: Option<f64>) -> Value {
    let value = s.likelier(per_point).map(|(_, value)| value);
    json!({
        "kind": name(s.kind), "text": s.text, "value": value, "sure": s.sure(), "count": s.count, "at": s.at, "corners": s.corners,
        "points": s.points, "fits": s.fits, "doubts": said(&s.doubts), "others": s.others,
    })
}

fn note(n: &Note) -> Value {
    let about = match n.about {
        About::Thread => "thread",
        About::Depth => "depth",
        About::Other => "other",
    };
    json!({"about": about, "text": n.text, "at": n.at, "corners": n.corners, "doubts": said(&n.doubts)})
}

fn all_sizes(sizes: &Sizes) -> Value {
    let per_point = sizes.scale.per_point.or(sizes.scale.per_words);
    json!({
        "unit": sizes.unit.map(|u| u.to_string()), "per_point": per_point,
        "sizes": sizes.sizes.iter().map(|s| size(s, per_point)).collect::<Vec<_>>(),
        "notes": sizes.notes.iter().map(note).collect::<Vec<_>>(),
    })
}

fn view(v: &View, has_role: bool) -> Value {
    let role = match v.role {
        Role::Front => "front",
        Role::Above => "above",
        Role::Right => "right",
        Role::Left => "left",
        Role::Below => "below",
    };
    let line = |(a, b): &Line| [a[0], a[1], b[0], b[1]];
    let arc = |c: &Arc| [c.centre[0], c.centre[1], c.radius, c.from, c.sweep];
    json!({
        "role": has_role.then_some(role), "box": [v.x0, v.y0, v.x1, v.y1],
        "lines": v.lines.iter().map(line).collect::<Vec<_>>(), "arcs": v.arcs.iter().map(arc).collect::<Vec<_>>(),
        "dashed": v.dashed.iter().map(line).collect::<Vec<_>>(),
    })
}

/// The views as the builder finds them when all of the sheet counts, also when no part comes of them; or why it finds none.
fn views(file: &File) -> Result<Vec<Value>, String> {
    let why = |stop: pdf2sc_plugin::build::Stop| stop.rule;
    let turn = Turn::new(file.drawing.turn).map_err(why)?;
    let chosen = Chosen::new(file, &turn).map_err(why)?;
    let used = sizes_of(file, &turn, &chosen.skip, false).map(|all| all.used);
    let sizes = used.unwrap_or_else(|_| marks(file, &turn));
    let paper = turn.at([file.drawing.page.width, file.drawing.page.height]);
    let (found, _) = views_of(&chosen.groups, &sizes, bounds(&[[0.0, 0.0], paper])).map_err(why)?;
    let mut found: Vec<View> = found.into_iter().map(|v| without_marks(v).0).collect();
    let first = *file.drawing.projection == Some(Projection::First);
    let has_roles = roles(&mut found, first).is_ok();
    Ok(found.iter().map(|v| view(v, has_roles)).collect())
}

/// The design with this part alone, as lib.rs writes it before SolidCraft builds it, and what the importer expects of it.
fn part(tried: &Tried, page: &pdf2sc_reader::Page) -> (Value, Value) {
    let built = &tried.built;
    let made = written(&built.features, &built.params.names, &built.body, FIRST);
    let more = More {
        params: [built.params.all.as_slice(), &made.params].concat(),
        unit: tried.unit.clone(),
        features: made.features,
        body: Some(built.body.clone()),
        from: Some(built.solid.ends[0][0]),
        title: "steps".into(),
        ..More::default()
    };
    // The box that compare.rs asks SolidCraft for: that of the solid itself can be a little larger where a side is an arc.
    let ends = Skin::new(&built.solid).ends();
    let expects = json!({"box": ends,"volume": built.solid.volume(), "assumed": built.assumed, "odd": built.odd});
    (design(Some(page), None, &more), expects)
}

fn reason(why: &Why) -> Value {
    json!({"rule": why.rule, "about": why.about, "more": why.more})
}

/// What the importer has after each step, and the design when there is a part. `labels`: what is true about the sheet, as
/// tests/sheets/make.py writes it.
pub fn steps(
    bytes: Vec<u8>,
    labels: &Value,
    given: Given,
) -> Result<(Value, Option<Value>), Refusal> {
    let truth = Truth::new(labels);
    let sha256 = sha256(&bytes);
    let drawing = Drawing::open(bytes)?;
    let (mut page, _) = drawing.read_upright(0)?;
    if given >= Given::Texts {
        truth.write(&mut page);
    }
    let mut sizes = page.sizes_in(None)?;
    if given >= Given::Texts {
        truth.name(&mut sizes);
    }
    let asides = page.asides(&sizes);
    if given >= Given::Ties {
        truth.tie(&mut sizes);
    }
    if given >= Given::Views {
        truth.keep_views(&mut page);
    }
    let source = Source {
        name: "sheet.pdf",
        sha256: &sha256,
        pages: 1,
    };
    let mut out = json!({"read": all_sizes(&sizes)});
    let mut read = match read(&page, &sizes, &source, None) {
        Ok(read) => read,
        Err(why) => {
            out["no_part"] = reason(&why);
            return Ok((out, None));
        }
    };
    if given >= Given::Views {
        read.file.drawing.projection = New::says(truth.projection);
    }
    match views(&read.file) {
        Ok(views) => out["views"] = json!(views),
        Err(why) => out["no_views"] = json!(why),
    }
    let made = match tried(read, Answers::default(), &asides).1 {
        Ok(tried) => {
            let (design, expects) = part(&tried, &page);
            out["part"] = expects;
            Some(design)
        }
        Err(why) => {
            out["no_part"] = reason(&why);
            None
        }
    };
    Ok((out, made))
}
