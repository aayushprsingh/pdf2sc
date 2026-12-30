//! Reads the sizes of a page, and where no word says the unit, the whole page once in mm and once in inches. When some sizes name
//! a unit, their lines say the scale, and the others have to fit it. When none does, the scale that the sheet states and the lines
//! can agree in one unit only: then a size whose own line fits only in the other unit is taken in that one, with a mark.
//! Provenance: original code; the rules are in docs/decisions/301-unit-kinds.md and 301-plain-parts.md (#301).

use super::read::read_as;
use super::{Proof, Sizes, State, Unit};
use crate::{Page, Refusal};
use std::collections::HashSet;

/// So many sizes have to fit their lines at the scale that the sheet states, before a size is taken in the other unit.
const LINES: usize = 2;

fn misfits(all: &Sizes) -> usize {
    let is = |fits: Option<bool>| fits == Some(false);
    all.sizes.iter().filter(|s| is(s.fits)).count()
}

/// The unit in which the stated scale is that of the lines, when a size does not fit its line there.
fn by_scale(first: &Sizes) -> Option<Unit> {
    let scale = &first.scale;
    let agrees = scale.state == State::Unit && scale.fit >= LINES;
    scale.unit.filter(|_| agrees && misfits(first) > 0)
}

/// The same page with the sizes that fit their own line only in the other unit, when all lines fit then. The sheet still names no
/// unit: who takes the one of its scale says so at each number, as before.
fn with_own_units(first: &Sizes, own: Sizes) -> Option<Sizes> {
    let by_line = own.kinds.others.iter().any(|o| o.by == Proof::Line);
    let is_better = by_line && !own.kinds.is_open && misfits(&own) == 0;
    is_better.then(|| Sizes {
        unit: first.unit,
        by: first.by,
        units: first.units.clone(),
        scale: first.scale.clone(),
        ..own
    })
}

/// `chosen`: the unit that a person chose. `known`: the texts of the page that something else has read.
pub fn read_page(
    page: &Page,
    chosen: Option<Unit>,
    known: &HashSet<usize>,
) -> Result<Sizes, Refusal> {
    let first = read_as(page, chosen, None, known)?;
    let is_open = chosen.is_none() && first.unit.is_none() && first.foreign.is_none();
    if !is_open {
        return Ok(first);
    }
    if !first.kinds.can_say() {
        let Some(unit) = by_scale(&first) else {
            return Ok(first);
        };
        let own = read_as(page, None, Some(unit), known)?;
        return Ok(with_own_units(&first, own).unwrap_or(first));
    }
    let [mm, inch] = [Unit::Mm, Unit::Inch].map(|unit| read_as(page, None, Some(unit), known));
    let (mm, inch) = (mm?, inch?);
    // Both or neither: the person has to say it.
    Ok(match (mm.kinds.fits(), inch.kinds.fits()) {
        (true, false) => mm,
        (false, true) => inch,
        _ => first,
    })
}
