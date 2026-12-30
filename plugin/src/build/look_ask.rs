//! What SolidCraft is asked, so that the finished part can be looked at in each view of the sheet.
//! Provenance: original code against SolidCraft's commands; moved out of look.rs.

use super::sheet::Sheet;
use super::sides::{runs, toward, upward};
use serde_json::{Value, json};

/// Where in the design the part is built: in the active component.
#[derive(Default)]
pub struct Place {
    /// The placements from the top of the design to the active component.
    pub path: Vec<u64>,
    /// The bodies that are in it already.
    pub bodies: Vec<String>,
    /// The placements of other components in it.
    pub children: Vec<u64>,
}

/// How SolidCraft is asked for each view: only the part itself is to be seen, nothing else of the design.
pub fn questions(sheet: &Sheet, place: &Place) -> Vec<Value> {
    let body = |b: &String| json!({"path": place.path, "body": b});
    let bodies: Vec<Value> = place.bodies.iter().map(body).collect();
    let under = |id: &u64| [place.path.as_slice(), &[*id]].concat();
    let children: Vec<Vec<u64>> = place.children.iter().map(under).collect();
    let unit = |axis: usize, sign: f64| {
        let mut out = [0.0; 3];
        out[axis] = sign;
        out
    };
    sheet
        .views
        .iter()
        .map(|v| {
            let role = v.view().role;
            let (axis, sign) = toward(role);
            json!({
                "view": {"direction": unit(axis, -sign), "up": unit(runs(role)[1].0, upward(role, 1))},
                "scale": "1:1", "visual_style": "visible_hidden", "tangent_edges": "show",
                "source": {"occurrences": [place.path]}, "hide_bodies": bodies, "hide": children,
            })
        })
        .collect()
}
