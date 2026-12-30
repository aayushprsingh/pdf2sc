//! From the steps of the new way to a part (#301): the features and the solid of the importer, as for a plan of the builder,
//! and the check that `main` has: the part, drawn again in the views of the sheet, is compared with their lines and with the
//! marks of the sizes. What does not look like the drawing is no part. Slice 11 takes this file's place when it is there.
//! Provenance: original code; the calls are those of `part::part`.

use super::script::Script;
use super::seen::Seen;
use super::{Stop, stop};
use crate::edges::Skin;
use crate::guesses::Guesses;
use crate::model::features;
use crate::part::{Built, Params};
use crate::report::Said;
use crate::shot::shots;
use crate::sizes::Read;
use crate::solid::Solid;
use crate::tried::Tried;
use pdf2sc_features::{Frame, Look};
use pdf2sc_plugin::build::Given;
use pdf2sc_plugin::build::flat::{is_flat, thick};
use pdf2sc_plugin::build::given::{Turn, sizes_of};
use pdf2sc_plugin::build::look_hidden::{ASSUMED, bare, left_off};
use pdf2sc_plugin::build::look_odd::agree;
use pdf2sc_plugin::build::page::{Role, View};
use pdf2sc_plugin::build::sheet::Sheet;
use pdf2sc_plugin::build::views::Chosen;
use pdf2sc_plugin::file::Unit;
use pdf2sc_plugin::kept::Kept;
use pdf2sc_plugin::part::body_name;
use pdf2sc_sheet::Slice;
use serde_json::json;

/// Where the builder says that a view stands, for the way in which slice 10 looks at the body from it.
fn role(look: &Look) -> Role {
    match (look.normal, look.across.1, look.up.1) {
        (1, ..) => Role::Front,
        (2, _, true) => Role::Above,
        (2, _, false) => Role::Below,
        (_, true, _) => Role::Right,
        (_, false, _) => Role::Left,
    }
}

/// The sizes of the sheet as the check takes them: with their marks, by the new ties. None are as good as no size.
fn sizes(read: &Read) -> Vec<Given> {
    let file = &read.file;
    let Ok(turn) = Turn::new(file.drawing.turn) else {
        return Vec::new();
    };
    let Ok(chosen) = Chosen::new(file, &turn) else {
        return Vec::new();
    };
    let flat = is_flat(file, &chosen.groups);
    sizes_of(file, &turn, &chosen.skip, flat).map_or(Vec::new(), |all| all.used)
}

/// The sheet that the part is compared with: the views that slice 10 looked at, each where it stands.
fn sheet(read: &Read, seen: &Seen, frame: &Frame) -> Sheet {
    let mut views: Vec<View> = Vec::new();
    let mut side = None;
    for (view, look) in seen.views.iter().zip(&frame.looks) {
        let Some(look) = look else { continue };
        if frame.turned.is_some_and(|axis| axis != look.normal) && side.is_none() {
            side = Some(views.len());
        }
        let mut view = view.clone();
        view.role = role(look);
        views.push(view);
    }
    Sheet::new(&seen.groups, views, &sizes(read), side, None)
}

/// The numbers of sizes in a sentence of the check stand in `{3}`: the new way has no rows for them, so they go.
fn plain(why: &str) -> String {
    let mut out = String::new();
    let mut rest = why;
    while let Some((before, after)) = rest.split_once('{') {
        out.push_str(before.trim_end());
        rest = after.split_once('}').map_or("", |(_, r)| r);
    }
    out.push_str(rest);
    out
}

/// The doubts of a part with what the sheet has and the part has not: that is a mark as well, and nothing is left out in
/// silence.
pub fn with_left(not: &[String], mut doubts: Vec<String>) -> Vec<String> {
    doubts.extend(
        not.iter()
            .map(|n| format!("Not in the part: {n}. Check this.")),
    );
    doubts
}

/// The part of these steps, when it looks like its drawing. `doubts`: each open doubt of the way, as a sentence.
pub fn made(
    read: &Read,
    seen: &Seen,
    frame: &Frame,
    script: Script,
    doubts: Vec<String>,
) -> Result<Tried, Stop> {
    let unknown = || stop(Slice::Report, "steps that the builder does not know");
    let its = read.file.drawing.unit.unwrap_or(Unit::Mm);
    let features = features(&script.steps, &[]).ok_or_else(unknown)?;
    let solid = Solid::new(&features).ok_or_else(unknown)?;
    let ends = Skin::new(&solid).ends().ok_or_else(unknown)?;
    let sheet = sheet(read, seen, frame);
    if sheet.views.is_empty() {
        return Err(stop(
            Slice::Check,
            "no view that the part can be compared with",
        ));
    }
    let shots = shots(&solid, &sheet).ok_or_else(unknown)?;
    let whole = json!({"bbox": {"min": ends[0], "max": ends[1]}});
    thick(&sheet, &whole).map_err(|why| stop(Slice::Check, &plain(&why)))?;
    agree(&sheet, &shots, (its.factor(), its.sign()), None)
        .map_err(|(why, _)| stop(Slice::Check, &plain(&why)))?;
    // What the check of `main` takes for granted is said as the old way says it (docs/decisions/201-assumed.md).
    let mut assumed = left_off(&sheet, &shots);
    if bare(&sheet) {
        assumed.insert(0, ASSUMED.to_string());
    }
    let kept = Kept::new(read.file.clone(), None);
    let mut not = script.not;
    not.extend(seen.left.iter().cloned());
    let doubts = with_left(&not, doubts);
    let built = Built {
        params: Params::none(),
        body: body_name(&kept, &[]),
        assumed,
        not,
        texts: Vec::new(),
        odd: None,
        noted: None,
        features,
        solid,
    };
    let guesses = Guesses {
        join: doubts,
        ..read.guesses.clone()
    };
    Ok(Tried::of(
        Said::new(read),
        read.unit_named(),
        built,
        guesses,
        its,
    ))
}
