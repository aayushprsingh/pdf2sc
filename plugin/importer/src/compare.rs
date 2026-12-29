//! SolidCraft builds the new design once before it is handed over, and says what came out: one body, with the box and the edges
//! that the drawing's sizes make. Else there is no part, and only the sheet is shown.
//! Provenance: original code against SolidCraft's interface for importers (wit/plugin.wit) and the replies of its commands
//! `inspect.measure` and `model.edges` (v0.75.0).

use crate::edges::{Piece, Skin, Spot};
use crate::solid::{P3, Solid};
use crate::stands::lying;
use serde_json::{Value, json};

/// SolidCraft, as an importer may use it.
pub trait Host {
    /// Builds a design aside, instead of the one from before.
    fn stage(&mut self, design: &str) -> Result<(), String>;
    /// Asks something about it.
    fn run(&mut self, command: &str, args: &Value) -> Result<Value, String>;
}

/// mm: SolidCraft gives places as numbers with rounding of its own.
const PLACE: f64 = 1e-3;
/// A share of the length of all edges, and of the volume, which is only counted roughly here.
const LENGTH: f64 = 1e-4;
const VOLUME: f64 = 0.01;

/// mm: the same place, when it was measured once and given another time.
const NEAR: f64 = 0.1;

/// Whether two ways through one drawing make the same part.
pub fn are_alike(a: &Solid, b: &Solid) -> bool {
    let all = |s: &Solid| {
        let skin = Skin::new(s);
        let (edges, low) = (skin.edges()?, skin.ends()?[0]);
        let one = |p: &Piece| {
            let at = p.path.at((p.from + p.to) / 2.0);
            [at[0] - low[0], at[1] - low[1], at[2] - low[2], p.long()]
        };
        Some(edges.iter().map(one).collect::<Vec<[f64; 4]>>())
    };
    let (Some(a), Some(b)) = (all(a), all(b)) else {
        return false;
    };
    let is = |p: &[f64; 4], q: &[f64; 4]| (0..4).all(|k| (p[k] - q[k]).abs() < NEAR);
    a.len() == b.len() && a.iter().all(|p| b.iter().any(|q| is(p, q)))
}

fn place(v: &Value) -> Option<P3> {
    let n = |k: usize| v.get(k)?.as_f64();
    Some([n(0)?, n(1)?, n(2)?])
}

/// What SolidCraft makes of it is the part, or what is wrong with it. `solid`: the part as it lies. `stood`: the design has it standing.
pub fn compare(
    host: &mut dyn Host,
    design: &str,
    body: &str,
    (solid, stood): (&Solid, bool),
) -> Result<(), String> {
    let back = |p: P3| if stood { lying(p) } else { p };
    host.stage(design)?;
    let reply = host.run("inspect.measure", &json!({}))?;
    let bodies = reply.get("bodies").and_then(Value::as_array);
    let [one] = bodies.map(Vec::as_slice).unwrap_or_default() else {
        return Err("it is not one body".into());
    };
    let volume = one.get("volume_mm3").and_then(Value::as_f64);
    let mine = solid.volume();
    if !volume.is_some_and(|v| (v - mine).abs() < VOLUME * mine) {
        return Err("its volume is another one".into());
    }
    let skin = Skin::new(solid);
    let ends = skin.ends().ok_or("its box is not known")?;
    let corner = |name: &str| one.get("bbox").and_then(|b| place(b.get(name)?)).map(back);
    let is = |(p, q): (P3, P3)| {
        let same = |i: usize| {
            let (low, high) = (p[i].min(q[i]), p[i].max(q[i]));
            (low - ends[0][i]).abs() < PLACE && (high - ends[1][i]).abs() < PLACE
        };
        (0..3).all(same)
    };
    if !corner("min").zip(corner("max")).is_some_and(is) {
        return Err("its box is another one".into());
    }
    let reply = host.run("model.edges", &json!({"body": body}))?;
    let edges = reply.get("edges").and_then(Value::as_array);
    let mut long = 0.0;
    for edge in edges.ok_or("its edges are not known")? {
        let middle = edge.get("mid").and_then(place).map(back);
        let length = edge.get("length").and_then(Value::as_f64);
        let (Some(middle), Some(length)) = (middle, length) else {
            return Err("its edges are not known".into());
        };
        match skin.spot(middle) {
            Spot::Edge => long += length,
            // Where a round begins or closes. That is no corner of the part.
            Spot::Smooth => {}
            Spot::Off => return Err("it has an edge at another place".into()),
        }
    }
    let mine = skin.edges().ok_or("its edges are not known")?;
    let mine: f64 = mine.iter().filter(|p| !p.smooth).map(|p| p.long()).sum();
    if (long - mine).abs() > LENGTH * mine {
        return Err("its edges are longer or shorter".into());
    }
    Ok(())
}
