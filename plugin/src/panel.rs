//! The panel beside the design: five buttons, a line that says what happened, and the table. The same
//! constants make plugin.json's `runtime.ui` and the component's `describe`, so the two cannot drift.
//! Provenance: original code; the declarations are SolidCraft's (docs/plugins.md, Docked panels, v0.68.0).

use crate::kept::Kept;
use crate::part::{self, Part, sizes};
use crate::table::{Call, Row};
use serde_json::{Value, json};

pub const PANEL: &str = "pdf2sc";
pub const TITLE: &str = "Sizes from a drawing";
/// Its opening height, in points.
pub const HEIGHT: f64 = 420.0;
/// (entry, label)
pub const BUTTONS: [(&str, &str); 5] = [
    ("open", "Open a file"),
    ("tick", "Tick or untick"),
    ("rename", "Rename"),
    ("make", "Make parameters"),
    ("build", "Build the part"),
];
pub const STATUS: &str = "/status";
/// (key, label)
pub const STATUS_COLUMN: (&str, &str) = ("text", "What happened");
pub const SIZES: &str = "/sizes";
pub const COLUMNS: [(&str, &str); 5] = [
    ("take", "Take it?"),
    ("name", "Name"),
    ("size", "On the drawing"),
    ("design", "In the design"),
    ("remark", "Look at this"),
];
/// The entry that a double-click on a row runs. One click only picks the row for the buttons.
pub const ON_EDIT: &str = "tick";

pub fn declarations() -> Value {
    let column = |(key, label): &(&str, &str)| json!({"key": key, "label": label, "unit": null});
    let buttons =
        BUTTONS.map(|(entry, label)| json!({"label": label, "icon": null, "entry": entry}));
    json!({"ui_version": 1, "workspaces": [], "panels": [{
        "id": PANEL,
        "title": TITLE,
        "zones": ["right", "bottom"],
        "default_height": HEIGHT,
        "initially_visible": false,
        "layout": {"root": 0, "nodes": [
            {"widget": {"group": [1, 2, 3]}},
            {"widget": {"toolbar": buttons}},
            {"widget": {"table": {"bind": STATUS, "row_id": "id", "columns": [column(&STATUS_COLUMN)],
                "select": "none", "on_select": null, "on_edit": null}}},
            {"widget": {"table": {"bind": SIZES, "row_id": "id",
                "columns": COLUMNS.iter().map(column).collect::<Vec<_>>(),
                "select": "single", "on_select": null, "on_edit": ON_EDIT}}},
        ]}
    }]})
}

fn take(row: &Row) -> &'static str {
    match (&row.call, row.ticked) {
        (None, _) => "-",
        (Some(_), true) => "YES",
        (Some(_), false) => "no",
    }
}

/// (path, text) of the status line.
pub fn status_cells(status: &str) -> Vec<(String, String)> {
    vec![
        (format!("{STATUS}/0/id"), "status".into()),
        (format!("{STATUS}/0/{}", STATUS_COLUMN.0), status.into()),
    ]
}

/// (path, text) of every cell. Under the status stands what is to know about the parts that the design has already
/// (`older`, may be empty), about the new part and the whole drawing.
pub fn cells(rows: &[Row], status: &str, kept: &Kept, older: &str) -> Vec<(String, String)> {
    let mut out = status_cells(status);
    let mut more: Vec<(String, String)> = Vec::new();
    if !older.is_empty() {
        more.push(("older".into(), older.into()));
    }
    let part = part::lines(kept, rows).into_iter().enumerate();
    more.extend(part.map(|(i, t)| (format!("part {i}"), t)));
    if !kept.about.is_empty() {
        more.push(("about".into(), kept.about.clone()));
    }
    for (i, (id, text)) in more.into_iter().enumerate() {
        out.push((format!("{STATUS}/{}/id", i + 1), id));
        out.push((format!("{STATUS}/{}/{}", i + 1, STATUS_COLUMN.0), text));
    }
    for (i, r) in rows.iter().enumerate() {
        let row = [
            ("id", r.id.as_str()),
            ("take", take(r)),
            ("name", &r.name),
            ("size", &r.size),
            ("design", &r.design),
            ("remark", &r.remark),
        ];
        out.extend(row.map(|(key, text)| (format!("{SIZES}/{i}/{key}"), text.to_string())));
    }
    out
}

/// The rows as an entry replies them, for scripts and tests.
pub fn reply(rows: &[Row], status: &str, kept: &Kept, older: &str) -> Value {
    let part = json!({"can_be_built": matches!(kept.part, Part::Can(_)), "text": part::lines(kept, rows).join(" ")});
    let rows: Vec<Value> = rows
        .iter()
        .map(|r| json!({"id": r.id, "take": take(r), "name": r.name, "size": r.size, "design": r.design, "remark": r.remark}))
        .collect();
    json!({"done": true, "status": status, "older": older, "about": kept.about, "part": part, "rows": rows})
}

/// Every size of the file that is not ticked and that the design does not have as the file says it.
/// `made`: what was made or changed just now is not left out.
fn left(rows: &[Row], made: &[Call]) -> String {
    let now = |r: &Row| {
        made.iter()
            .any(|c| c.args["name"].as_str() == r.leads.as_deref())
    };
    let (unsure, rows): (Vec<&Row>, Vec<&Row>) = rows.iter().partition(|r| r.unsure);
    let unsure = unsure.iter().filter(|r| !now(r)).count();
    let open = |r: &&Row| !r.ticked && !r.settled && !r.gone && !r.name.is_empty();
    let (differ, not): (Vec<&Row>, Vec<&Row>) = rows
        .into_iter()
        .filter(open)
        .partition(|r| r.call.is_some() && !r.is_new());
    let mut text = String::new();
    if !differ.is_empty() {
        text += &format!(
            " {} not as in the design: read the last column, and tick what should change.",
            sizes(differ.len())
        );
    }
    if !not.is_empty() {
        text += &format!(" {} not taken: read the last column.", sizes(not.len()));
    }
    if unsure > 0 {
        text += &format!(
            " {} may be in the design already: read the last column.",
            sizes(unsure)
        );
    }
    text
}

/// `file`: the name of the file that was opened; none for a pasted text.
pub fn opened(rows: &[Row], kept: &Kept, file: Option<&str>) -> String {
    let file = file.map_or("the pasted text".into(), |f| crate::short(f, 80));
    let from = if kept.drawing.is_empty() {
        String::new()
    } else {
        format!(", sizes from {}", kept.drawing)
    };
    let count = |f: fn(&Row) -> bool| rows.iter().filter(|r| f(r)).count();
    let ticked = count(|r| r.ticked);
    let mut text = format!("Opened {file}{from}. {} ticked.", sizes(ticked));
    text += &left(rows, &[]);
    match count(|r| r.renamed) {
        0 => {}
        n => text += &format!(" {} with another name than in the file.", sizes(n)),
    }
    match count(|r| r.gone) {
        0 => {}
        n => text += &format!(" {} in the design, but not in this file.", sizes(n)),
    }
    if ticked > 0 {
        text += match kept.part {
            Part::Can(_) => " Then press Make parameters, or Build the part, which makes them too.",
            Part::Cannot(_) => " Then press Make parameters.",
        };
    }
    text
}

/// `failed`: the features that SolidCraft could not build again with the new sizes.
pub fn made(calls: &[Call], rows: &[Row], failed: &[String]) -> String {
    let added = calls
        .iter()
        .filter(|c| c.command == "parameters.add")
        .count();
    let mut text = format!("{} made", sizes(added));
    if calls.len() > added {
        text += &format!(", {} changed", sizes(calls.len() - added));
    }
    text += ". One Undo takes it back.";
    text + &broken(failed) + &left(rows, calls)
}

/// The features that SolidCraft could not build again with the new sizes.
pub fn broken(failed: &[String]) -> String {
    if failed.is_empty() {
        return String::new();
    }
    let all = crate::short(&failed.join(", "), 200);
    format!(" SolidCraft could not build these again: {all}.")
}

/// Whether `params` are a click in the panel.
pub fn is_click(params: &Value) -> bool {
    params.get("panel").and_then(Value::as_str) == Some(PANEL)
}

/// The row that a click or a caller names.
pub fn picked(params: &Value) -> Result<&str, String> {
    let row = params.get("row").and_then(Value::as_str).unwrap_or("");
    if row.is_empty() {
        Err("Click a row of the table first.".into())
    } else {
        Ok(row)
    }
}
