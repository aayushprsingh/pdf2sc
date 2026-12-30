//! The glue to SolidCraft: the five entries, and the panel that the manifest declares. Only the
//! WebAssembly build has it; what it calls is tested natively in the other modules.
//! Provenance: original code against SolidCraft's interface (wit/plugin.wit).

wit_bindgen::generate!({ path: "wit", world: "pdf2sc" });

use crate::build::views;
use crate::design::{self, Parameter};
use crate::file::{self, Refused};
use crate::kept::{self, Kept};
use crate::manifest::FOLDER;
use crate::panel::{self, PANEL};
use crate::{older, table, tolerated, with_picture};
use craft::plugin::types::{Datum, FieldFailure, PluginError, Value as Cell};
use craft::plugin::ui::{
    self, ButtonSpec, Column, Declarations, DockZone, Layout, Node, PanelSpec, SelectionMode,
    TableSpec, UiEvent, Widget,
};
use craft::plugin::{commands, design_state, folders, forms, user_storage};
use serde_json::{Value, json};

struct Plugin;

/// SolidCraft reads a folder in parts of at most 1 MiB.
const PART: u32 = 1 << 20;

fn invalid(field: &str, reason: impl Into<String>) -> PluginError {
    PluginError::InvalidInput(FieldFailure {
        field: field.into(),
        reason: reason.into(),
    })
}

pub fn run(command: &str, args: &Value) -> Result<Value, PluginError> {
    let reply = commands::run(command, &args.to_string())?;
    serde_json::from_str(&reply).map_err(|e| invalid(command, e.to_string()))
}

pub fn read_design() -> Result<Vec<Parameter>, PluginError> {
    let replies = design::SOURCES
        .iter()
        .map(|s| run("parameters.list", &json!({"filter": s})))
        .collect::<Result<Vec<_>, _>>()?;
    Ok(design::parameters(&replies))
}

/// Which design is open.
fn open_design() -> Result<Option<String>, PluginError> {
    let token: Value = serde_json::from_str(&design_state::get_token()?).unwrap_or(Value::Null);
    let id = token.get("document_id").and_then(Value::as_str);
    Ok(id.map(String::from))
}

fn write(cells: Vec<(String, String)>) -> Result<(), PluginError> {
    let cells: Vec<Datum> = cells
        .into_iter()
        .map(|(path, text)| Datum {
            path,
            value: Cell::Text(text),
        })
        .collect();
    ui::set_data(PANEL, &cells)
}

/// The names of all bodies of the design.
pub fn bodies() -> Result<Vec<String>, PluginError> {
    let reply = run("inspect.measure", &json!({"names_only": true}))?;
    let all = reply.get("bodies").and_then(Value::as_array);
    let name = |b: &Value| b.get("name").and_then(Value::as_str).map(String::from);
    Ok(all.into_iter().flatten().filter_map(name).collect())
}

/// Keeps the table and shows it.
pub fn show(
    kept: &Kept,
    rows: &[table::Row],
    design: &[Parameter],
    status: &str,
) -> Result<Value, PluginError> {
    let record = kept.save().map_err(PluginError::Unsupported)?;
    user_storage::set(kept::KEY, &record)?;
    ui::clear_data(PANEL)?;
    let older = older::before(kept, rows, design, &bodies()?);
    write(panel::cells(rows, status, kept, &older))?;
    ui::show_panel(PANEL, true)?;
    Ok(panel::reply(rows, status, kept, &older))
}

/// Says why nothing was done. The table stays as it is.
pub fn say(status: &str) -> Result<Value, PluginError> {
    write(panel::status_cells(status))?;
    ui::show_panel(PANEL, true)?;
    Ok(json!({"done": false, "status": status}))
}

/// The name and the bytes of the file that the person named, from the folder that they chose for this run.
fn from_folder(name: &str) -> Result<(String, Vec<u8>), PluginError> {
    if name.is_empty() {
        return Err(invalid(
            "file",
            "Type the name of the file. It ends in .pdf2sc.json.",
        ));
    }
    if name.contains(['/', '\\']) {
        return Err(invalid(
            "file",
            "Type only the name of the file, and choose its folder above.",
        ));
    }
    let whole = format!("{name}.pdf2sc.json");
    for name in [name, &whole] {
        let Some(size) = folders::size(FOLDER, name)? else {
            continue;
        };
        if size > file::MAX_BYTES as u64 {
            let start = folders::read(FOLDER, name, 0, PART)?;
            return Err(invalid("file", with_picture::too_large(&start)));
        }
        let mut bytes = Vec::new();
        while (bytes.len() as u64) < size {
            let part = folders::read(FOLDER, name, bytes.len() as u64, PART)?;
            if part.is_empty() {
                break;
            }
            bytes.extend(part);
        }
        return Ok((name.into(), bytes));
    }
    let name = crate::short(name, 80);
    Err(invalid(
        "file",
        format!(
            "There is no file \"{name}\" in this folder. Look at its name: it ends in .pdf2sc.json."
        ),
    ))
}

fn open(params: &Value) -> Result<Value, PluginError> {
    if panel::is_click(params) {
        forms::open("open", "{}")?;
        return Ok(json!({"opened": "open"}));
    }
    let text = |key: &str| params.get(key).and_then(Value::as_str).unwrap_or("").trim();
    let (name, bytes) = match (text(FOLDER), text("text")) {
        ("", "") => {
            return Err(invalid(
                FOLDER,
                "Press Browse and choose the folder of the file, or paste the text of the file.",
            ));
        }
        ("", pasted) => (None, pasted.as_bytes().to_vec()),
        (_, "") => {
            let (name, bytes) = from_folder(text("file"))?;
            (Some(name), bytes)
        }
        _ => {
            return Err(invalid(
                "text",
                "Choose a folder or paste the text, not both.",
            ));
        }
    };
    let picked = views::typed(text("views")).map_err(|why| invalid("views", why))?;
    let mut file = file::read(&bytes).map_err(|e| match e {
        Refused::Broken(why) => invalid("file", why),
        Refused::NotForUs(why) => PluginError::Unsupported(why),
    })?;
    file.picked = picked;
    let id = open_design()?;
    if file.dimensions.is_empty() {
        return Err(invalid(
            "file",
            "The file has no dimensions yet. Mark them on the web page and save it again.",
        ));
    }
    let design = read_design()?;
    let kept = table::opened(file, id, &design);
    let rows = table::rows(&kept, &design);
    let status = panel::opened(&rows, &kept, name.as_deref());
    show(&kept, &rows, &design, &status)
}

/// The table that was opened for this design; else what to do.
pub fn opened() -> Result<Result<(Kept, Vec<Parameter>), &'static str>, PluginError> {
    let Some(kept) = user_storage::get(kept::KEY)?.and_then(|t| Kept::load(&t)) else {
        return Ok(Err("Open a file first."));
    };
    if kept.design != open_design()? {
        return Ok(Err(
            "This table is for another design. Open the file again for this one.",
        ));
    }
    Ok(Ok((kept, read_design()?)))
}

fn tick(params: &Value) -> Result<Value, PluginError> {
    let (mut kept, design) = match opened()? {
        Ok(both) => both,
        Err(why) => return say(why),
    };
    match panel::picked(params).and_then(|row| table::tick(&mut kept, &design, row)) {
        Ok(status) => show(&kept, &table::rows(&kept, &design), &design, &status),
        Err(why) => say(&why),
    }
}

/// A click opens the form with the row's name; the form comes back with the row and the new name.
fn rename(params: &Value) -> Result<Value, PluginError> {
    let (mut kept, design) = match opened()? {
        Ok(both) => both,
        Err(why) => return say(why),
    };
    let row = match panel::picked(params) {
        Ok(row) => row,
        Err(why) => return say(&why),
    };
    if panel::is_click(params) {
        return match table::name_of(&kept, &design, row) {
            Ok(name) => {
                forms::open("rename", &json!({"row": row, "name": name}).to_string())?;
                Ok(json!({"opened": "rename"}))
            }
            Err(why) => say(&why),
        };
    }
    let name = params
        .get("name")
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim();
    let status =
        table::rename(&mut kept, &design, row, name).map_err(|why| invalid("name", why))?;
    show(&kept, &table::rows(&kept, &design), &design, &status)
}

/// Makes and changes the ticked sizes. When SolidCraft refuses one, or gives back another value than the
/// drawing's, the run fails and SolidCraft takes all of it back.
fn make() -> Result<Value, PluginError> {
    let (mut kept, design) = match opened()? {
        Ok(both) => both,
        Err(why) => return say(why),
    };
    let calls = match table::calls(&mut kept, &design) {
        Ok(calls) => calls,
        Err(why) => {
            show(&kept, &table::rows(&kept, &design), &design, &why)?;
            return Ok(json!({"done": false, "status": why}));
        }
    };
    let others = bodies()?;
    let was = measures(&calls, &others)?;
    let failed = apply(&calls)?;
    let old_parts = older::after(&calls, &design, &others, &was, &measures(&calls, &others)?)
        + tolerated::old_parts(&calls, &design);
    let design = read_design()?;
    table::finish(&mut kept, &design);
    let rows = table::rows(&kept, &design);
    let status = panel::made(&calls, &rows, &failed) + &old_parts;
    show(&kept, &rows, &design, &status)
}

/// What SolidCraft measures of all bodies, for older.rs. Null when these calls change none of them, or there are too many.
pub fn measures(calls: &[table::Call], bodies: &[String]) -> Result<Value, PluginError> {
    if !older::changes(calls) || bodies.is_empty() || bodies.len() > older::MOST {
        return Ok(Value::Null);
    }
    run("inspect.measure", &json!({}))
}

/// Makes and changes parameters. Gives the features that SolidCraft could not build again with them.
pub fn apply(calls: &[table::Call]) -> Result<Vec<String>, PluginError> {
    let mut failed: Vec<String> = Vec::new();
    for call in calls {
        let reply = run(call.command, &call.args)?;
        let got = reply.get("value").and_then(Value::as_f64);
        if let Some(want) = call.value
            && !got.is_some_and(|v| (v - want).abs() <= 1e-6 * want)
        {
            let name = call.args.get("name").and_then(Value::as_str).unwrap_or("");
            return Err(invalid(
                name,
                "SolidCraft read the size as another value. Nothing was changed.",
            ));
        }
        let errors = reply.get("errors").and_then(Value::as_array);
        for e in errors.into_iter().flatten() {
            let feature = e.get("feature").and_then(Value::as_str).unwrap_or("?");
            if !failed.iter().any(|f| f == feature) {
                failed.push(feature.into());
            }
        }
    }
    Ok(failed)
}

impl exports::craft::plugin::entry::Guest for Plugin {
    fn execute(entry: String, params: String) -> Result<String, PluginError> {
        let params: Value =
            serde_json::from_str(&params).map_err(|e| invalid("params", e.to_string()))?;
        let reply = match entry.as_str() {
            "open" => open(&params),
            "tick" => tick(&params),
            "rename" => rename(&params),
            "make" => make(),
            "build" => crate::assemble::build(),
            _ => Err(invalid("entry", "There is no such entry.")),
        }?;
        Ok(reply.to_string())
    }
}

fn columns(list: &[(&str, &str)]) -> Vec<Column> {
    list.iter()
        .map(|(key, label)| Column {
            key: (*key).into(),
            label: (*label).into(),
            unit: None,
        })
        .collect()
}

impl exports::craft::plugin::ui_provider::Guest for Plugin {
    /// The same panel as `runtime.ui` in plugin.json: SolidCraft compares the two.
    fn describe() -> Declarations {
        let button = |(entry, label): (&str, &str)| ButtonSpec {
            label: label.into(),
            icon: None,
            entry: entry.into(),
        };
        let nodes = vec![
            Widget::Group(vec![1, 2, 3]),
            Widget::Toolbar(panel::BUTTONS.map(button).into()),
            Widget::Table(TableSpec {
                bind: panel::STATUS.into(),
                row_id: "id".into(),
                columns: columns(&[panel::STATUS_COLUMN]),
                select: SelectionMode::None,
                on_select: None,
                on_edit: None,
            }),
            Widget::Table(TableSpec {
                bind: panel::SIZES.into(),
                row_id: "id".into(),
                columns: columns(&panel::COLUMNS),
                select: SelectionMode::Single,
                on_select: None,
                on_edit: Some(panel::ON_EDIT.into()),
            }),
        ];
        Declarations {
            ui_version: 1,
            panels: vec![PanelSpec {
                id: PANEL.into(),
                title: panel::TITLE.into(),
                zones: vec![DockZone::Right, DockZone::Bottom],
                layout: Layout {
                    root: 0,
                    nodes: nodes.into_iter().map(|widget| Node { widget }).collect(),
                },
            }],
            workspaces: Vec::new(),
        }
    }

    fn on_event(_event: UiEvent) -> Result<(), PluginError> {
        Ok(())
    }

    fn on_enter(_workspace: String) -> Result<(), PluginError> {
        Ok(())
    }

    fn on_exit(_workspace: String) -> Result<(), PluginError> {
        Ok(())
    }
}

export!(Plugin);
