//! The parameter that names the unit of the drawing (#201). It is the first one of the list in each design that the importer or the
//! web page writes. When nobody said the unit, or something speaks against it, its note says so.
//! Provenance: original code. The fields `text_params` and `favorites` are those of designs that solidcraft-cli 0.75.0 saves; it lists
//! texts behind the numbers, and those with a star before all others.

use crate::file::{File, Unit, UnitFrom};
use crate::names::free;
use crate::whole_sheet::Topic;
use crate::{CHECK, short};
use serde_json::{Value, json};
use std::collections::HashSet;

pub const NAME: &str = "drawing_unit";

/// Letters of the reason.
const LONG: usize = 300;

/// The unit in a word, and where it is from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Named {
    word: &'static str,
    note: String,
    /// What else was assumed about the whole sheet: the name of its parameter, its text and its note.
    more: Vec<([&'static str; 2], String)>,
}

/// A sheet on which no unit was read, and no size: its lines are as large as on paper.
impl Default for Named {
    fn default() -> Self {
        Named {
            word: "mm",
            note: format!("{CHECK}no unit was read on the drawing."),
            more: Vec::new(),
        }
    }
}

impl Named {
    /// `doubt`: why the unit is not sure, when the reader or the page has said it.
    pub fn new(file: &File, doubt: Option<&str>) -> Self {
        let word = match file.drawing.unit {
            Some(Unit::Inch) => "inches",
            _ => "mm",
        };
        let from = match file
            .drawing
            .unit_from
            .filter(|_| file.drawing.unit.is_some())
        {
            Some(UnitFrom::Drawing) => Ok("The drawing names this unit."),
            Some(UnitFrom::Person) => Ok("A person chose this unit."),
            Some(UnitFrom::LastTime) => {
                Err("nobody has said the unit. It was filled in as last time.")
            }
            Some(UnitFrom::Default) => Err("nobody has said the unit. It was filled in."),
            None => Err("the file does not say who chose the unit."),
        };
        let assumed = &file.drawing.assumed;
        // Who chose the unit has seen it.
        let by_drawing = file.drawing.unit_from == Some(UnitFrom::Drawing);
        let its = assumed.iter().find(|a| a.about == Topic::Unit);
        let doubt = doubt.or(its.filter(|_| by_drawing).map(|a| a.text.as_str()));
        let more = assumed.iter().filter_map(|a| {
            let note = format!("{CHECK}{}", short(&a.text, LONG));
            Some((a.about.named()?, note))
        });
        let more = more.collect();
        let note = match (doubt, from) {
            (Some(why), _) => format!("{CHECK}{}", short(why, LONG)),
            (None, Err(why)) => format!("{CHECK}{why}"),
            (None, Ok(said)) => said.into(),
        };
        Named { word, note, more }
    }

    /// Puts it into a design, before all other parameters.
    pub fn put(&self, design: &mut Value) {
        let all = design["params"].as_array().into_iter().flatten();
        let mut used: HashSet<String> = all
            .filter_map(|p| p["name"].as_str().map(String::from))
            .collect();
        let name = free(NAME.into(), &used);
        let note = format!(
            "{} It only names the unit: another word here changes no size.",
            self.note
        );
        let mut texts = vec![json!({"name": name, "text": self.word, "comment": note})];
        let mut stars = vec![name];
        for ([name, text], note) in &self.more {
            used.extend(stars.iter().cloned());
            let name = free((*name).into(), &used);
            texts.push(json!({"name": name, "text": text, "comment": note}));
            stars.push(name);
        }
        design["text_params"] = json!(texts);
        design["favorites"] = json!(stars);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file(unit: &Value, from: &Value) -> File {
        let text = include_str!("../../format/examples/plate.pdf2sc.json");
        let mut file: Value = serde_json::from_str(text).unwrap();
        file["drawing"]["unit"] = unit.clone();
        let drawing = file["drawing"].as_object_mut().unwrap();
        drawing.remove("unit_from");
        if !from.is_null() {
            drawing.insert("unit_from".into(), from.clone());
        }
        for d in file["dimensions"].as_array_mut().unwrap() {
            if d["unit"] == "mm" {
                d["unit"] = unit.clone();
            }
        }
        crate::file::read(file.to_string().as_bytes()).ok().unwrap()
    }

    fn put(named: &Named, params: &Value) -> Value {
        let mut design = json!({"params": params});
        named.put(&mut design);
        design
    }

    #[test]
    fn a_unit_that_nobody_said_is_to_be_checked() {
        for (unit, from, word, sure) in [
            ("mm", "drawing", "mm", true),
            ("inch", "drawing", "inches", true),
            ("inch", "person", "inches", true),
            ("mm", "default", "mm", false),
            ("inch", "last_time", "inches", false),
        ] {
            let file = file(&json!(unit), &json!(from));
            let one = &put(&Named::new(&file, None), &json!([]))["text_params"][0];
            assert_eq!(one["text"], word, "{one}");
            let note = one["comment"].as_str().unwrap();
            assert_eq!(!note.starts_with(CHECK), sure, "{note}");
            // What speaks against it wins over who said it.
            let one = put(&Named::new(&file, Some("The sheet says cm.")), &json!([]));
            let note = one["text_params"][0]["comment"].as_str().unwrap();
            assert!(
                note.starts_with("?? check this: The sheet says cm. It only"),
                "{note}"
            );
        }
        let old = Named::new(&file(&json!("mm"), &json!(null)), None);
        assert!(old.note.contains("does not say who"), "{old:?}");
    }

    #[test]
    fn it_has_a_star_and_a_name_that_no_size_has() {
        for (params, name) in [
            (json!([{"name": "length_1"}]), "drawing_unit"),
            (json!([{"name": "drawing_unit"}]), "drawing_unit_2"),
        ] {
            let design = put(&Named::default(), &params);
            assert_eq!(design["text_params"][0]["name"], name);
            assert_eq!(design["favorites"], json!([name]));
            assert_eq!(design["params"], params, "the sizes stay");
        }
    }
}
