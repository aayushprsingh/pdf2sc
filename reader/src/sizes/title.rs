//! The title block: name, number, revision and material of the part. Only what stands at a label of its own is taken; what has no
//! label, or two answers, is offered and never chosen.
//! Provenance: port of `web/page/read-title.js`, of this repository; the usual fields: GTRI Machine Services, Drafting Standards
//! (2011), section 2.3, page 2.

use super::areas::{Sheet, Why};
use super::geometry::{Area, box_of};
use super::ground::Ground;
use super::letters::{strange, tidy};
use super::pattern::{Found, Pattern, patterns};
use super::rows::{Changes, DATE};
use super::run::Run;
use super::said::{is_month, scale_of};
use super::speaks::speaks_of_shape;
use super::statement::statement;
use crate::shapes::Point;

const NO: &str = r"(?:(?:NO|NR|NUMBER|NUMMER)\b\.?|#)";
/// Texts of a title block that are looked at, and letters of a value.
const MOST: usize = 600;
const LONG: usize = 200;

patterns! {
    DRAWING = any_case(r"^(?:(?:DRAWING|DWG|DRG)\.?[ -]?{NO}|ZEICHNUNGS?[- ]?{NO})");
    PART = any_case(r"^(?:PART[ -]?{NO}|P/N\b|TEILE?[- ]?{NO}|SACH[- ]?{NO})");
    TITLE = any_case(r"^(?:(?:DRAWING |PART )?TITLE|PART NAME|BENENNUNG|BEZEICHNUNG|TITEL)\b");
    NAME = any_case(r"^(?:NAME|DESCRIPTION)\b");
    REVISION = any_case(r"^(?:REV(?:ISION)?\b\.?(?: ?(?:NO|LEVEL)\b\.?)?|REVISIONSSTAND\b)");
    MATERIAL = any_case(r"^(?:MATERIAL|MAT'?L|WERKSTOFF)(?![A-Z])\.?");
    OTHER = any_case(r"^(?:DWG|DRAWING|SCALE|SHEET|DRAWN|CHECKED|CHK|APPROVED|APPR|APPD|ENG\b|MFG|Q\.?A\b|DATE|FINISH|SIZE|TOL|GENERAL TOL|UNLESS|WEIGHT|PROJECTION|THIRD ANGLE|FIRST ANGLE|DESIGNED|DIM|ALL DIM|QTY|QUANTITY|COMPANY|SCHOOL|CAGE|NEXT ASS|USED ON|APPLICATION|DO NOT SCALE|INTERPRET|HEAT TREAT|TREATMENT|COMMENTS|SIGNATURE|PROPRIETARY|REMOVE|BREAK|DEBUR|MA(?:SS|ß)STAB|BLATT|DATUM|GEZ|GEPR|BEARB|NORM\b|GEWICHT|OBERFL|FORMAT|ALLGEMEINTOL|FREIMA|MA(?:SS|ß)E)");
    /// A second field in the same text.
    MORE = any_case(r"\b(?:REV|SCALE|DWG|DATE|SHEET|FINISH|SIZE|MATERIAL|TITLE)\b");
    A_NAME = any_case(r"[A-ZÄÖÜ]{{2}}");
    A_NUMBER = new(r"\d");
    A_REVISION = any_case(r"^(?:[A-Z]{{1,2}}|\d{{1,3}}|[A-Z]\d{{1,2}}|\d\.\d)$");
    A_MATERIAL = any_case(r"[A-Z\d]{{2}}");
    /// SEE NOTE 1, AS NOTED, TBD: no value, it stands somewhere else or nowhere yet.
    POINTER = any_case(r"^(?:(?:SEE|SIEHE|REFER TO)(?= |$)|(?:AS )?(?:NOTED|SPECIFIED)\b|(?:AS )?PER (?:NOTES?|LIST|BOM|TABLE)\b|NOTES? ?\d*$|TB[ADC]$|TO BE (?:ADVISED|ANNOUNCED|CONFIRMED|DECIDED|DEFINED|DETERMINED)\b)");
    NOTE = any_case(r"(?:NOTES?|HINWEIS|ANMERKUNG)(?: NO\.?)? ?(\d{{1,2}})$");
    A_NOTE = new(r"^(\d{{1,2}})[.)] ?(\S.*)$");
    NOTE_NUMBER = new(r"^\d{{1,2}}[.)] ");
    BETWEEN = new(r"^ ?[:.-]? ?");
    COLON = new(r"^ ?:");
    BEHIND_COLON = new(r"^ ?: ?(.+)$");
    COLON_AT_END = new(r":$");
    A_WORD = any_case(r"[A-ZÄÖÜ]{{3}}");
}

/// One field of the title block.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Field {
    /// The one value that stands at its label.
    pub text: Option<String>,
    /// What it can be, for a person to choose.
    pub others: Vec<String>,
    /// It only points to another place: SEE NOTE 1.
    pub says: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Title {
    pub part_name: Field,
    pub drawing_number: Field,
    pub revision: Field,
    pub material: Field,
    /// The texts of the block that the values were taken from, by their number on the page.
    pub(super) from: Vec<usize>,
}

const NAMES: usize = 0;
const NUMBERS: usize = 1;
const REVISIONS: usize = 2;
const MATERIALS: usize = 3;

struct Label {
    field: usize,
    /// NAME alone is also the head of a list of people, and the number of a part need not be that of the drawing.
    is_sure: bool,
    m: Found,
}

fn label_of(text: &str) -> Option<Label> {
    let all: [(&Pattern, usize, bool); 6] = [
        (&DRAWING, NUMBERS, true),
        (&PART, NUMBERS, false),
        (&TITLE, NAMES, true),
        (&NAME, NAMES, false),
        (&REVISION, REVISIONS, true),
        (&MATERIAL, MATERIALS, true),
    ];
    all.into_iter().find_map(|(p, field, is_sure)| {
        let m = p.find(text)?;
        Some(Label { field, is_sure, m })
    })
}

/// Can a value speak about the shape too? One of one or two words does so only with certain words, and 6061-T6 ALUMINUM has none.
fn says_more(text: &str) -> bool {
    let digit = text.contains(|c: char| c.is_ascii_digit());
    text.contains(['°', 'Ø']) || (digit && text.split(' ').count() > 2) || speaks_of_shape(text)
}

fn is_label(text: &str) -> bool {
    label_of(text).is_some() || OTHER.is(text)
}

fn fits(field: usize, t: &str) -> bool {
    let own = match field {
        NAMES => A_NAME.is(t),
        NUMBERS => A_NUMBER.is(t) && t.chars().count() <= 40 && scale_of(t).is_none(),
        REVISIONS => A_REVISION.is(t),
        _ => A_MATERIAL.is(t),
    };
    own && t.chars().count() <= LONG
        && !t.contains('±')
        && !DATE.is(t)
        && !is_month(t)
        && !strange(t)
}

struct Text<'a> {
    r: &'a Run,
    id: usize,
    text: String,
    at: Point,
}

impl Text<'_> {
    fn is_level(&self, o: &Self) -> bool {
        (self.r.y - o.r.y).abs() < 0.3 * o.r.size
    }
}

/// The long lines of the sheet, as boxes.
struct Grid {
    level: Vec<Area>,
    upright: Vec<Area>,
}

impl Grid {
    /// The lines around a place, as a box; nothing when one side is open.
    fn cell_at(&self, [x, y]: Point) -> Option<Area> {
        let mut cell = [
            f64::NEG_INFINITY,
            f64::NEG_INFINITY,
            f64::INFINITY,
            f64::INFINITY,
        ];
        for b in self.level.iter().filter(|b| b[0] <= x && b[2] >= x) {
            if b[1] < y {
                cell[1] = cell[1].max(b[1]);
            } else {
                cell[3] = cell[3].min(b[1]);
            }
        }
        for b in self.upright.iter().filter(|b| b[1] <= y && b[3] >= y) {
            if b[0] < x {
                cell[0] = cell[0].max(b[0]);
            } else {
                cell[2] = cell[2].min(b[0]);
            }
        }
        cell.iter().all(|v| v.is_finite()).then_some(cell)
    }
}

fn is_inside([x, y]: Point, c: Area) -> bool {
    x > c[0] && x < c[2] && y > c[1] && y < c[3]
}

/// A value in the text of its label: MATERIAL: STEEL and REV 3 are clear, MATERIAL HANDLING CART and TITLE: LEVER SCALE: 1:1 are
/// not.
fn behind(label: &Label) -> Option<(String, bool)> {
    let rest = label.m.after();
    let value = BETWEEN.without(&rest);
    let plain = matches!(label.field, REVISIONS | NUMBERS);
    let is_sure = (COLON.is(&rest) || plain) && !MORE.is(&value);
    (!value.is_empty()).then_some((value, is_sure))
}

/// The values that a label without one can have, from its own cell, the cell on its right, or its row; each with whether it is sure.
fn around(one: usize, block: &[Text], grid: &Grid) -> Vec<(usize, bool)> {
    let label = &block[one];
    let rest = |i: &usize| *i != one;
    let all = || (0..block.len()).filter(rest);
    let Some(cell) = grid.cell_at(label.at) else {
        let row = all().filter(|i| {
            let v = &block[*i];
            v.is_level(label)
                && v.r.x0 > label.r.x1 - 1.0
                && v.r.x0 - label.r.x1 < 10.0 * label.r.size
        });
        let next = row.min_by(|a, b| block[*a].r.x0.total_cmp(&block[*b].r.x0));
        let next = next.filter(|i| !is_label(&block[*i].text));
        return next
            .map(|i| (i, COLON_AT_END.is(&label.text)))
            .into_iter()
            .collect();
    };
    let own: Vec<usize> = all().filter(|i| is_inside(block[*i].at, cell)).collect();
    if !own.is_empty() {
        let is_one = own.len() == 1;
        let values = own.into_iter().filter(|i| !is_label(&block[*i].text));
        return values.map(|i| (i, is_one)).collect();
    }
    let next = grid.cell_at([cell[2] + 1.0, label.at[1]]);
    let inside = |i: &usize| next.is_some_and(|c| is_inside(block[*i].at, c));
    let right: Vec<usize> = (0..block.len()).filter(inside).collect();
    let [o] = right[..] else { return Vec::new() };
    let value = &block[o];
    if is_label(&value.text) || !value.is_level(label) {
        return Vec::new();
    }
    // Labels in one column and values in the next: only when another row says so too. An empty cell beside another text is no pair.
    let same = |a: &Text, b: &Text| (a.r.x0 - b.r.x0).abs() < 1.0;
    let rows = all().map(|i| &block[i]).any(|l| {
        same(l, label)
            && is_label(&l.text)
            && block
                .iter()
                .any(|v| same(v, value) && v.is_level(l) && !is_label(&v.text))
    });
    vec![(o, rows)]
}

/// Of each field what was found, and whether it is sure.
#[derive(Default)]
struct Values {
    found: [Vec<(String, bool)>; 4],
    says: [Option<String>; 4],
    /// Each text of the block that gave a value, with its field.
    of: Vec<(usize, usize, String)>,
}

impl Values {
    fn add(&mut self, field: usize, text: &str, is_sure: bool) {
        if POINTER.is(text) {
            let short = || text.chars().take(60).collect();
            self.says[field].get_or_insert_with(short);
        } else if fits(field, text) {
            self.found[field].push((text.into(), is_sure));
        }
    }

    fn field(&mut self, field: usize, more: Vec<String>) -> Field {
        let found = std::mem::take(&mut self.found[field]);
        let mut sure: Vec<&String> = Vec::new();
        for (text, _) in found.iter().filter(|f| f.1) {
            if !sure.contains(&text) {
                sure.push(text);
            }
        }
        if let [one] = sure[..] {
            return Field {
                text: Some(one.clone()),
                ..Field::default()
            };
        }
        let mut others: Vec<String> = Vec::new();
        for text in found.into_iter().map(|f| f.0).chain(more) {
            if others.len() < 5 && !others.contains(&text) {
                others.push(text);
            }
        }
        Field {
            text: None,
            others,
            says: self.says[field].take(),
        }
    }
}

pub fn title_of(runs: &[Run], sheet: &Sheet, ground: &Ground) -> Title {
    let is = |i: &usize, why| sheet.others[*i] == Some(why);
    let ids = (0..runs.len()).filter(|i| is(i, Why::Title)).take(MOST);
    let block: Vec<Text> = ids
        .map(|id| Text {
            r: &runs[id],
            id,
            text: tidy(&runs[id].text),
            at: sheet.up(runs[id].middle()),
        })
        .collect();
    let lines = ground.lines.iter().filter(|_| !block.is_empty());
    let boxes: Vec<Area> = lines
        .map(|l| box_of(&l.ends.map(|p| sheet.up(p))))
        .collect();
    // i: along which axis it is long.
    let long = |i: usize| {
        let all = boxes.iter().copied();
        all.filter(|b| b[3 - i] - b[1 - i] < 0.5 && b[2 + i] - b[i] > 6.0)
            .collect()
    };
    let grid = Grid {
        level: long(0),
        upright: long(1),
    };
    let changes = Changes::of(runs);
    let (mut values, mut taken) = (Values::default(), Vec::new());
    for (i, one) in block.iter().enumerate() {
        let Some(label) = label_of(&one.text).filter(|_| !changes.has(runs, one.id)) else {
            continue;
        };
        if let Some((text, is_sure)) = behind(&label) {
            values.add(label.field, &text, is_sure && label.is_sure);
            values.of.push((one.id, label.field, text));
            continue;
        }
        for (o, is_sure) in around(i, &block, &grid) {
            if !changes.has(runs, block[o].id) {
                values.add(label.field, &block[o].text, is_sure && label.is_sure);
                let text = block[o].text.clone();
                values.of.push((block[o].id, label.field, text));
                taken.push(o);
            }
        }
    }
    let short = |i: &usize| runs[*i].text.chars().count() <= LONG;
    // In a note only with a colon: MATERIAL: S235.
    for i in (0..runs.len()).filter(|i| is(i, Why::Note) && short(i)) {
        let text = NOTE_NUMBER.without(&tidy(&runs[i].text));
        let label = label_of(&text).filter(|l| l.is_sure);
        let value = label.and_then(|l| {
            let value = BEHIND_COLON.find(&l.m.after())?.group(1)?;
            Some((l.field, value))
        });
        if let Some((field, value)) = value.filter(|_| !changes.has(runs, i)) {
            values.add(field, &value, !MORE.is(&value));
        }
    }
    // The note that SEE NOTE 1 names is offered: it can say more than this one thing.
    for field in [NAMES, NUMBERS, REVISIONS, MATERIALS] {
        let number = |m: Option<Found>| m?.group(1)?.parse::<u32>().ok();
        let Some(n) = values.says[field]
            .as_ref()
            .and_then(|t| number(NOTE.find(t)))
        else {
            continue;
        };
        for i in (0..runs.len()).filter(|i| sheet.others[*i].is_some() && short(i)) {
            let note = A_NOTE.find(&tidy(&runs[i].text));
            let text = note.as_ref().and_then(|m| m.group(2)).unwrap_or_default();
            if number(note) == Some(n) && label_of(&text).is_none() {
                values.add(field, &text, false);
            }
        }
    }
    let mut bare: Vec<&Text> = block
        .iter()
        .enumerate()
        .filter(|(i, o)| {
            !taken.contains(i)
                && !is_label(&o.text)
                && A_WORD.is(&o.text)
                && o.text.chars().count() <= 60
                && fits(NAMES, &o.text)
                && statement(&o.text).standard.is_none()
        })
        .map(|(_, o)| o)
        .collect();
    bare.sort_by(|a, b| {
        let larger = b.r.size.total_cmp(&a.r.size);
        larger.then(a.at[1].total_cmp(&b.at[1]))
    });
    let bare = bare.into_iter().map(|o| o.text.clone()).collect();
    let mut out = Title {
        part_name: values.field(NAMES, bare),
        drawing_number: values.field(NUMBERS, Vec::new()),
        revision: values.field(REVISIONS, Vec::new()),
        material: values.field(MATERIALS, Vec::new()),
        from: Vec::new(),
    };
    let fields = [
        &out.part_name,
        &out.drawing_number,
        &out.revision,
        &out.material,
    ];
    let is_taken = |(_, field, text): &&(usize, usize, String)| {
        // A value can also be a whole sentence: STEEL, 12 THICK. That one is still told.
        fields[*field].text.as_ref() == Some(text) && !says_more(text)
    };
    out.from = values.of.iter().filter(is_taken).map(|o| o.0).collect();
    out
}
