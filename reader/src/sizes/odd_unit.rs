//! A size with a unit at its number on a sheet that names none, beside sizes without one (#301): 40 and 1.375 IN. Nobody can say then
//! which unit the others have, and the two numbers do not stand in one unit. So a size that names its unit asks.
//! Provenance: original code; the cases are `std-odd-unit-inch` and `std-odd-unit-mm` of `tests/charts/cases`.

use super::doubt::Doubt;
use super::join::Item;
use super::unit::Marks;

/// `marks`: how many sizes say which unit. For a sheet that names no unit, in its words or by most of its sizes.
pub fn doubt_odd_units(items: &mut [Item], marks: Marks) {
    if marks.none == 0 {
        return;
    }
    for read in items
        .iter_mut()
        .flat_map(|i| [&mut i.main].into_iter().chain(&mut i.more))
    {
        // Where the same size stands in the other unit beside it, the two numbers say it.
        if let Some(own) = read
            .unit
            .filter(|_| read.told.is_empty() && read.value.is_some())
        {
            read.doubt(Doubt::OwnUnit(own));
        }
    }
}
