//! The importer of pdf2sc (#166, #168): a PDF drawing that is opened in SolidCraft, or dropped on its window, becomes a new
//! design with the part that its sizes make, and the sheet as a hidden picture; or without a part, the sheet with its lines.
//! Provenance: original code; the interface is SolidCraft's (wit/plugin.wit).

mod answers;
#[cfg(test)]
mod answers_tests;
#[cfg(test)]
mod arcs_tests;
mod ask;
#[cfg(test)]
mod bite_tests;
#[cfg(test)]
mod boss_tests;
#[cfg(test)]
mod both_tests;
#[cfg(test)]
mod by_shape_tests;
#[cfg(test)]
mod choice_tests;
#[cfg(test)]
mod color_tests;
pub mod compare;
#[cfg(target_arch = "wasm32")]
mod component;
mod cutters;
mod design;
mod doubts;
#[cfg(test)]
mod drawn_tests;
mod edges;
mod features;
#[cfg(test)]
mod form_tests;
mod formula;
#[cfg(test)]
mod guessed_unit_tests;
mod guesses;
mod holes;
#[cfg(test)]
mod holes_tests;
#[cfg(test)]
mod in_line_tests;
pub mod join;
mod kept;
#[cfg(test)]
mod let_pass_tests;
mod mark;
mod measured;
#[cfg(test)]
mod measured_tests;
mod meet;
mod model;
#[cfg(test)]
mod mouth_tests;
#[cfg(test)]
mod named_tests;
mod nothing;
mod odd_size;
#[cfg(test)]
mod odd_size_tests;
#[cfg(test)]
mod odd_tests;
mod one_plate;
#[cfg(test)]
mod one_plate_tests;
mod part;
mod path;
mod points;
mod report;
mod rows;
#[cfg(test)]
mod said_tests;
pub mod saved;
#[cfg(test)]
mod saved_tests;
mod sha256;
mod sheet;
mod shot;
#[cfg(test)]
mod side_holes_tests;
mod sizes;
mod solid;
mod surfaces;
#[cfg(test)]
mod tests;
mod texts;
mod thick;
mod thoughts;
mod tried;
#[cfg(test)]
mod tried_tests;
mod unit;
#[cfg(test)]
mod unit_tests;
mod without;
mod words;

use compare::{Host, compare};
use design::{FIRST, More, design};
use features::written;
use part::Why;
use pdf2sc_reader::sizes::{Aside, Unit};
use pdf2sc_reader::{Drawing, Page, Refusal};
use report::Report;
use serde_json::Value;
use sizes::{Source, read};
use tried::{Answers, Tried, tried};
use unit::Choice;
use without::Without;

/// What the person wants from a drawing: the fields of the form that SolidCraft shows before it opens one.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Want {
    pub then: Then,
    /// None: from the drawing.
    pub unit: Option<Unit>,
    pub answers: Answers,
    /// Which way the drawing goes (join/). The form of plugin.json has no field for it: a person gets the old way.
    pub way: join::Way,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Then {
    #[default]
    Model,
    /// The sizes first, and no part.
    Review,
}

/// The words of plugin.json for them.
const REVIEW: &str = "Review first";
const INCHES: &str = "Inches";
const MILLIMETERS: &str = "Millimeters";

impl Want {
    /// `options`: what SolidCraft hands over, by the schema in plugin.json.
    pub fn new(options: &str) -> Self {
        let options: Value = serde_json::from_str(options).unwrap_or_default();
        let word = |name: &str| options.get(name).and_then(Value::as_str);
        Self {
            then: match word("then") {
                Some(REVIEW) => Then::Review,
                _ => Then::Model,
            },
            unit: match word("unit") {
                Some(INCHES) => Some(Unit::Inch),
                Some(MILLIMETERS) => Some(Unit::Mm),
                _ => None,
            },
            answers: Answers::new(&options),
            way: join::Way::new(word("way")),
        }
    }
}

/// The new design, as SolidCraft's own file, and the report that SolidCraft shows after it is open.
pub struct Opened {
    pub design: String,
    pub report: Value,
}

/// The design of this part, once SolidCraft has built it as its sizes say. `whole`: the design with it, for that look. `name`: that
/// of the drawing.
fn built(
    tried: &Tried,
    name: Option<&str>,
    whole: &dyn Fn(&More) -> String,
    host: &mut dyn Host,
) -> Result<More, Why> {
    let built = &tried.built;
    let made = written(&built.features, &built.params.names, &built.body, FIRST);
    let params = [built.params.all.as_slice(), &made.params].concat();
    let more = More {
        params,
        unit: tried.unit.clone(),
        features: made.features,
        body: Some(built.body.clone()),
        from: Some(built.solid.ends[0][0]),
        title: tried.guesses.title(built, name),
        ..More::default()
    };
    compare(host, &whole(&more), &built.body, &built.solid).map_err(|why| Why {
        more: format!("What it made was not kept: {why}."),
        ..Why::new("SolidCraft makes something else from its sizes")
    })?;
    Ok(more)
}

/// Is there no part for the same reason when nobody chooses a unit? Then the choice is not why.
fn in_each_unit(
    why: &Why,
    choice: &Choice,
    page: &Page,
    source: &Source,
    want: Want,
    asides: &[Aside],
) -> bool {
    let plain = read(page, &choice.plain, source, None, want.answers.doubt);
    let made = match want.then {
        Then::Review => plain.and_then(part::review).map(drop),
        Then::Model => plain
            .and_then(|read| tried(read, want.answers, asides).1)
            .map(drop),
    };
    made.is_err_and(|its| its.rule == why.rule)
}

/// `name`: that of the file.
pub fn open(
    bytes: Vec<u8>,
    name: &str,
    want: Want,
    host: &mut dyn Host,
) -> Result<Opened, Refusal> {
    let sha256 = sha256::sha256(&bytes);
    let drawing = Drawing::open(bytes)?;
    let (mut page, turn) = drawing.read_upright(0)?;
    let picture = drawing.paint_turned(0, turn)?;
    let source = Source {
        name,
        sha256: &sha256,
        pages: drawing.pages(),
    };
    let sizes = page
        .sizes_in(want.unit)
        .map_err(|why| Why::new(why.to_string()));
    if let Ok(sizes) = &sizes {
        page.thin_by_color(sizes);
    }
    let mut report = Report::new(&page, drawing.pages(), picture.is_some());
    if let Ok(sizes) = &sizes {
        report.asides = page.asides(sizes);
    }
    let choice = want.unit.map(|unit| Choice::new(&page, unit)).transpose();
    let choice = choice.map_err(|why| Why::new(why.to_string()));
    if let Ok(Some(choice)) = &choice {
        report.against.clone_from(&choice.against);
        report.chose = choice.line();
    }
    let read = match (&sizes, &choice) {
        (Ok(sizes), Ok(choice)) => read(&page, sizes, &source, choice.as_ref(), want.answers.doubt),
        (Err(why), _) | (_, Err(why)) => Err(why.clone()),
    };
    let without = || match (&sizes, &choice) {
        (Ok(sizes), Ok(choice)) => {
            without::without(&page, sizes, &source, choice.as_ref(), want.answers.doubt)
        }
        _ => Without::default(),
    };
    let look_at_unit = |report: &mut Report, why: &Why| {
        if let (Some(against), Ok(Some(choice))) = (&mut report.against, &choice) {
            let same = in_each_unit(why, choice, &page, &source, want, &report.asides);
            against.can_be_why = !same;
        }
    };
    let mut more = More::default();
    let whole = |more: &More, picture| design(Some(&page), picture, more).to_string();
    match (read, want.then) {
        (Err(why), _) => {
            look_at_unit(&mut report, &why);
            report.no_part(&why, None, more.without(without(), Some(name)));
        }
        (Ok(read), Then::Review) => {
            let said = report::Said::new(&read);
            more.unit = read.unit_named();
            match part::review(read) {
                Ok((params, not)) => {
                    report.review(&said, &params, &not);
                    more.params = params.all;
                }
                Err(why) => {
                    look_at_unit(&mut report, &why);
                    report.no_part(&why, Some(&said), more.without(without(), Some(name)));
                }
            }
        }
        (Ok(read), Then::Model) => {
            let before = report::Said::new(&read);
            let (typed, made) = tried(read, want.answers, &report.asides);
            let made = match (want.way, &sizes) {
                (join::Way::Old, _) | (_, Err(_)) => made,
                (way, Ok(sizes)) => {
                    let on_doubt = want.answers.doubt;
                    let choice = choice.as_ref().ok().and_then(Option::as_ref);
                    let new =
                        join::new_way(&page, sizes, &source, choice, on_doubt, &report.asides);
                    if way == join::Way::New {
                        new.part.map_err(|stop| Why {
                            about: format!("It stops at slice {}: {}.", stop.slice, stop.why),
                            ..Why::new("the new way of reading gives no part")
                        })
                    } else {
                        join::both::both(made, new).0
                    }
                }
            };
            report.typed = typed;
            let made = made.and_then(|tried| {
                let with = built(&tried, Some(name), &|more| whole(more, None), host)?;
                Ok((tried, with))
            });
            match made {
                Ok((tried, with)) => {
                    report.part(&tried);
                    more = with;
                }
                Err(why) => {
                    look_at_unit(&mut report, &why);
                    let why = match &sizes {
                        Ok(sizes) => nothing::in_pictures(why, &page, sizes),
                        Err(_) => why,
                    };
                    report.no_part(&why, Some(&before), more.without(without(), Some(name)));
                }
            }
        }
    }
    let marked = picture
        .as_ref()
        .and_then(|p| mark::marked(p, more.body.is_some()));
    Ok(Opened {
        design: whole(&more, marked.as_ref().or(picture.as_ref())),
        report: report.json(),
    })
}
