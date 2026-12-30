//! The limits and the rules between the fields of a file of dimensions, as format/check.js holds them.
//! Provenance: original code after docs/format.md and the schemas in format/ of this repository.

use crate::file::{About, Dimension, Drawing, File, Kind, LineKind, Unit, Who};
use crate::whole_sheet::{LONG, MOST};
use std::collections::HashSet;

type Checked = Result<(), String>;

fn ensure(right: bool, at: &str, wrong: &str) -> Checked {
    if right {
        Ok(())
    } else {
        Err(format!("{at}: {wrong}"))
    }
}

fn within(n: f64, low: f64, high: f64, at: &str) -> Checked {
    ensure((low..=high).contains(&n), at, "the number is out of range")
}

fn positive(n: f64, high: f64, at: &str) -> Checked {
    ensure(n > 0.0 && n <= high, at, "the number is out of range")
}

fn whole(n: f64, at: &str) -> Checked {
    within(n, 1.0, 10_000.0, at)?;
    ensure(n.fract() == 0.0, at, "must be a whole number")
}

fn length(text: Option<&String>, max: usize, at: &str) -> Checked {
    let n = text.map_or(0, |t| t.chars().count());
    ensure(n <= max, at, "the text is too long")
}

/// `^[a-z][a-z0-9_-]{0,31}$`
fn id(text: &str, at: &str) -> Checked {
    let right = text.len() <= 32
        && text.starts_with(|c: char| c.is_ascii_lowercase())
        && text
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_' || c == '-');
    ensure(right, at, "the id has a form that is not allowed")
}

fn on_page(points: &[[f64; 2]], drawing: &Drawing, at: &str) -> Checked {
    let page = &drawing.page;
    let on =
        |p: &[f64; 2]| (0.0..=page.width).contains(&p[0]) && (0.0..=page.height).contains(&p[1]);
    ensure(points.iter().all(on), at, "a mark is not on the page")
}

/// Lines and arcs in all kinds together, as format/check.js.
const MOST_LINES: usize = 8000;

fn lines(all: &[LineKind]) -> Checked {
    let at = "drawing.lines";
    ensure(all.len() <= 20, at, "there are too many kinds")?;
    let n: usize = all.iter().map(|k| k.lines.len() + k.arcs.len()).sum();
    ensure(n <= MOST_LINES, at, "there are more than 8000")?;
    for kind in all {
        within(kind.width, 0.0, 100_000.0, at)?;
        let numbers = kind
            .lines
            .iter()
            .flatten()
            .chain(kind.arcs.iter().flatten());
        ensure(
            numbers.into_iter().all(|n| n.abs() <= 1e6),
            at,
            "a number is out of range",
        )?;
    }
    Ok(())
}

/// What came with version 2 is there in version 2, and only there.
fn since_two(file: &File) -> Checked {
    let two = file.version == 2.0;
    let wrong = if two {
        "is missing"
    } else {
        "is not part of version 1"
    };
    let d = &file.drawing;
    ensure(d.projection.is_there == two, "drawing.projection", wrong)?;
    ensure(d.lines.is_there == two, "drawing.lines", wrong)?;
    for (i, d) in file.dimensions.iter().enumerate() {
        let at = format!("dimension {}", i + 1);
        ensure(d.words.is_there == two, &format!("{at}, words"), wrong)?;
        ensure(
            d.belongs_to.is_there == two,
            &format!("{at}, belongs_to"),
            wrong,
        )?;
    }
    lines(d.lines.as_deref().unwrap_or_default())
}

/// The words beside a number, and whose depth a note says.
fn beside(d: &Dimension, file: &File, at: &str) -> Checked {
    length(d.words.as_ref(), 200, at)?;
    ensure(
        d.kind != Kind::Note || d.words.is_none(),
        at,
        "a note has no words beside it",
    )?;
    let Some(whose) = d.belongs_to.as_deref() else {
        return Ok(());
    };
    ensure(
        d.about == Some(About::Depth),
        at,
        "only a note about a depth belongs to a hole",
    )?;
    let round = |h: &Dimension| matches!(h.kind, Kind::Diameter | Kind::Radius);
    ensure(
        file.dimensions.iter().any(|h| h.id == whose && round(h)),
        at,
        "there is no such hole that is so deep",
    )
}

fn drawing(d: &Drawing) -> Result<HashSet<&str>, String> {
    let at = "drawing";
    let hex = |c: char| c.is_ascii_digit() || ('a'..='f').contains(&c);
    ensure(
        d.sha256.len() == 64 && d.sha256.chars().all(hex),
        at,
        "sha256 has a form that is not allowed",
    )?;
    length(d.file_name.as_ref(), 255, "drawing.file_name")?;
    whole(d.page.number, "drawing.page.number")?;
    whole(d.page.of, "drawing.page.of")?;
    ensure(d.page.number <= d.page.of, at, "there is no such page")?;
    positive(d.page.width, 100_000.0, "drawing.page.width")?;
    positive(d.page.height, 100_000.0, "drawing.page.height")?;
    ensure(
        d.turn > -180.0 && d.turn <= 180.0,
        "drawing.turn",
        "the number is out of range",
    )?;
    ensure(
        d.unit != Some(Unit::Degree),
        "drawing.unit",
        "must be mm or inch",
    )?;
    if let Some(s) = &d.scale {
        let at = "drawing.scale";
        positive(s.distance, 1e6, at)?;
        ensure(!s.text.is_empty(), at, "the text is empty")?;
        length(Some(&s.text), 80, at)?;
        ensure(d.unit.is_some(), at, "a scale needs a unit")?;
        ensure(s.from != s.to, at, "its two points are the same")?;
        on_page(&[s.from, s.to], d, at)?;
    }
    ensure(
        d.unit.is_some() || d.unit_from.is_none(),
        "drawing.unit_from",
        "needs a unit",
    )?;
    if let Some(why) = d
        .general_tolerance
        .as_ref()
        .and_then(|g| g.problem(d.unit.is_some()))
    {
        return Err(format!("drawing.general_tolerance: {why}"));
    }
    let at = "drawing.assumed";
    ensure(d.assumed.len() <= MOST, at, "there are too many")?;
    for a in &d.assumed {
        ensure(!a.text.is_empty(), at, "the text is empty")?;
        length(Some(&a.text), LONG, at)?;
    }
    let t = &d.title_block;
    for text in [
        &t.part_name,
        &t.drawing_number,
        &t.revision,
        &t.material,
        &t.scale,
    ] {
        length(text.as_ref(), 200, "drawing.title_block")?;
    }
    ensure(d.views.len() <= 50, "drawing.views", "there are too many")?;
    let mut views = HashSet::new();
    for v in &d.views {
        id(&v.id, "drawing.views")?;
        length(v.name.as_ref(), 80, "drawing.views")?;
        ensure(
            v.lines_up_with.len() <= 50,
            "drawing.views",
            "there are too many",
        )?;
        ensure(
            views.insert(v.id.as_str()),
            "drawing.views",
            "an id is used twice",
        )?;
    }
    for v in &d.views {
        let right = |l: &str| l != v.id && views.contains(l);
        ensure(
            v.lines_up_with.iter().all(|l| right(&l.view)),
            "drawing.views",
            "one lines up with a view that does not exist",
        )?;
    }
    Ok(views)
}

fn value(d: &Dimension, unit: Option<Unit>, at: &str) -> Checked {
    if d.kind == Kind::Note {
        ensure(d.about.is_some(), at, "a note must say what it is about")?;
        ensure(d.role.is_none(), at, "a note has no role")?;
        let empty = d.value.is_none() && d.unit.is_none() && d.tolerance.is_none();
        return ensure(empty, at, "a note has no value, unit or tolerance");
    }
    ensure(d.about.is_none(), at, "only a note has \"about\"")?;
    match d.value {
        None => ensure(d.tolerance.is_none(), at, "a tolerance needs a value")?,
        Some(v) => {
            positive(v, 1e6, at)?;
            ensure(
                d.kind != Kind::Angle || v <= 360.0,
                at,
                "an angle has 360 degrees or less",
            )?;
            ensure(
                d.text.is_some(),
                at,
                "a value without the text that it was read from is a guess",
            )?;
            ensure(d.unit.is_some(), at, "a value without a unit is a guess")?;
        }
    }
    if let Some(u) = d.unit {
        let fits = (d.kind == Kind::Angle) == (u == Unit::Degree);
        ensure(fits, at, "the unit does not fit")?;
        let same = u == Unit::Degree || unit.is_none_or(|whole| whole == u);
        ensure(same, at, "the unit is not the one of the drawing")?;
    }
    if let Some(t) = &d.tolerance {
        within(t.upper, -1e6, 1e6, at)?;
        within(t.lower, -1e6, 1e6, at)?;
        ensure(
            t.lower <= t.upper,
            at,
            "the lower limit is above the upper one",
        )?;
    }
    Ok(())
}

fn dimension(d: &Dimension, file: &File, views: &HashSet<&str>, at: &str) -> Checked {
    length(d.name.as_ref(), 80, at)?;
    length(d.text.as_ref(), 500, at)?;
    whole(d.count, at)?;
    value(d, file.drawing.unit, at)?;
    beside(d, file, at)?;
    let need = match d.kind {
        Kind::Length => 2,
        Kind::Note => 1,
        Kind::Diameter | Kind::Radius | Kind::Angle => 3,
    };
    if d.points.is_empty() && d.kind != Kind::Note {
        let told = d.value.is_some() || d.name.is_some();
        ensure(told, at, "nobody can tell which size is missing")?;
    } else {
        ensure(
            d.points.len() == need,
            at,
            "it has the wrong number of marks",
        )?;
    }
    on_page(&d.points, &file.drawing, at)?;
    let twice = (1..d.points.len()).any(|i| d.points[..i].contains(&d.points[i]));
    ensure(!twice, at, "two marks are the same")?;
    let view = d.view.as_deref().is_none_or(|v| views.contains(v));
    ensure(view, at, "there is no such view")?;
    length(d.read_by.name.as_ref(), 80, at)?;
    if d.read_by.who == Who::Person {
        let nobody = d.read_by.name.is_none() && d.confidence.is_none();
        ensure(nobody, at, "a person has no name and no confidence here")?;
    } else {
        ensure(d.read_by.name.is_some(), at, "a reader needs a name")?;
    }
    if let Some(c) = d.confidence {
        within(c, 0.0, 1.0, at)?;
    }
    ensure(
        d.other_readings.len() <= 5,
        at,
        "it has too many other readings",
    )?;
    for text in &d.other_readings {
        ensure(!text.is_empty(), at, "another reading is empty")?;
        length(Some(text), 80, at)?;
    }
    if let Some(first) = &d.corrected_from {
        length(first.text.as_ref(), 500, at)?;
        first.value.map_or(Ok(()), |v| positive(v, 1e6, at))?;
    }
    Ok(())
}

/// The first thing that is wrong, with its place.
pub fn check(file: &File) -> Checked {
    since_two(file)?;
    let views = drawing(&file.drawing)?;
    ensure(
        file.dimensions.len() <= 2000,
        "dimensions",
        "there are more than 2000",
    )?;
    let mut seen = HashSet::new();
    let mut keys = HashSet::new();
    for (i, d) in file.dimensions.iter().enumerate() {
        let at = format!("dimension {}", i + 1);
        id(&d.id, &at)?;
        ensure(seen.insert(d.id.as_str()), &at, "its id is used twice")?;
        if let Some(key) = &d.key {
            let hex = |c: char| c.is_ascii_digit() || ('a'..='f').contains(&c);
            let right = key.len() == 16 && key.chars().all(hex);
            ensure(right, &at, "its key has a form that is not allowed")?;
            ensure(keys.insert(key.as_str()), &at, "its key is used twice")?;
        }
        dimension(d, file, &views, &at)?;
    }
    Ok(())
}
