//! What the report says once about a sheet that mixes inch and mm: which sizes were taken in the other unit.
//! Provenance: original code; the rules are in docs/decisions/301-unit-kinds.md (#301).

use pdf2sc_reader::sizes::{Kinds, Other, Proof, SheetKind, Unit};

/// So many sizes are named.
const NAMED: usize = 12;

fn named(all: &[&Other]) -> String {
    let texts: Vec<&str> = all.iter().take(NAMED).map(|o| o.text.as_str()).collect();
    let more = match all.len().saturating_sub(NAMED) {
        0 => String::new(),
        n => format!(" and {n} more"),
    };
    format!("{}{more}", texts.join(", "))
}

/// The row of the report, and what stands behind it. None: the sheet mixes nothing. `unit`: that of the sheet.
pub fn row(kinds: &Kinds, unit: Unit) -> Option<[String; 2]> {
    if kinds.is_open {
        let row = "Check the unit: some numbers fit their lines in mm, others in inches";
        let more = format!(
            "{row}. All of them were taken in {unit}, and each one asks. Look which of them are in the other unit."
        );
        return Some([row.into(), more]);
    }
    let first = kinds.others.first()?;
    let n = kinds.others.len();
    let were = if n == 1 { "size was" } else { "sizes were" };
    // Each size in both units, and a few in one of them only: that is no mixed sheet.
    let begin = match kinds.kind {
        Some(SheetKind::Both) => "Not all sizes are in both units",
        _ => "This drawing mixes inch and mm",
    };
    let row = format!("{begin}: {n} {were} taken in {}", first.unit);
    let by = |by: Proof| -> Vec<&Other> { kinds.others.iter().filter(|o| o.by == by).collect() };
    let (own, line) = (by(Proof::OwnSign), by(Proof::Line));
    let mut more = format!("{row}, and all others in {unit}.");
    if !own.is_empty() {
        more += &format!(" By the unit at the number: {}.", named(&own));
    }
    if !line.is_empty() {
        more += &format!(
            " By the length of the line only, so look at each: {}.",
            named(&line)
        );
    }
    let written = by(Proof::Written);
    if !written.is_empty() {
        more += &format!(
            " Because they are fractions, so look at each: {}.",
            named(&written)
        );
    }
    Some([row, more])
}

/// The row for the unit, with what `row` says behind it, or that one alone.
pub fn with(told: Option<[String; 2]>, kinds: &Kinds, unit: Unit) -> Option<[String; 2]> {
    let mixed = row(kinds, unit);
    match (told, mixed) {
        (Some([first, whole]), Some([_, more])) => Some([first, format!("{whole} {more}")]),
        (told, mixed) => told.or(mixed),
    }
}
