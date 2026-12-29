//! Sizes that contradict each other, and the drawing itself says which one is off (#301, slice 9): its lines are not as long as its
//! number says, in the scale that the other sizes of its view prove. For "Build it" that one size can be left out, as one for
//! reference, and the part built from the others. The report then has a row about it, the name of the design begins with `CHECK: `,
//! and each size that it contradicted says "check this". When the lines do not single out one size, nothing changes: no part, and
//! the reason. **Proposed, and off** (`LEAVE_OUT`): today a sheet with a wrong number never gives a part, and
//! `ci/test_import.py` holds that. Only the owner can change it. Decision: docs/decisions/301-outline.md (proposed). Provenance: original code; which size does not fit its lines, only
//! `plugin/src/body.rs` says.

use crate::answers::long;
use crate::ask::Question;
use crate::sizes::Read;
use pdf2sc_plugin::body::misfits;
use pdf2sc_plugin::build::num::sizes_in;
use pdf2sc_plugin::build::plan::plan;
use pdf2sc_plugin::general::Role;

/// **The one place** that says whether "Build it" leaves such a size out by itself. Off until the owner says yes.
pub const LEAVE_OUT: bool = false;
/// The reason of the builder that this answers (reasons.txt).
const NOT_ADDING_UP: &str = "sizes that do not add up";
/// The row of the report, before the size.
pub const LEFT_OUT: &str = "One size contradicts the others and was left out";

/// The sizes without the one that contradicts the others and does not fit its own lines. None when the sizes add up, when the
/// lines speak against none of those that contradict each other, or against more than one.
pub fn without_odd(read: &Read) -> Option<Read> {
    let stop = plan(&read.file).err()?;
    if stop.rule != NOT_ADDING_UP {
        return None;
    }
    let named: Vec<usize> = sizes_in(&stop.about).collect();
    let misfits = misfits(&read.file).ok()?;
    let mut odd = misfits.iter().filter(|m| named.contains(&m.size));
    let (Some(odd), None) = (odd.next(), odd.next()) else {
        return None;
    };
    let mut read = read.clone();
    let (says, lines) = (long(odd.says, &read.file), long(odd.lines, &read.file));
    let size = read.file.dimensions.get_mut(odd.size)?;
    size.role = Some(Role::Reference);
    let row = format!("{LEFT_OUT}: {says}");
    let more = format!(
        "With {says} the sizes do not add up, and its own lines measure {lines}. So the part is built from the other sizes. If {says} is right, one of the sizes that say \"check this\" is wrong."
    );
    for other in named.into_iter().filter(|i| *i != odd.size) {
        let ask = Question::new(format!("does it hold beside {says}?"), more.clone());
        read.doubts.entry(other).or_default().push(ask);
    }
    read.about.push([row, more]);
    read.guesses.of_the_sheet = true;
    read.guesses.steps += 1;
    Some(read)
}
