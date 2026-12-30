//! All the wrong sizes once more, on sheets whose marks are a little off (#301): what lets a right sheet through may not let a wrong
//! size through. Provenance: original code.

use super::faults::{Chance, SEED};
use super::right::marks_off;
use super::sheets::Sheet;
use super::{End, MISSING, on_all, rows};
use std::collections::BTreeMap;

#[test]
fn a_wrong_size_is_found_when_the_marks_are_off_too() {
    let off = |sheet: &Sheet| {
        let mut file = sheet.file.clone();
        marks_off(&mut file, &mut Chance(SEED));
        rows(&Sheet {
            file,
            name: sheet.name,
            thick: sheet.thick,
            small: sheet.small,
        })
    };
    let mut count: BTreeMap<End, usize> = BTreeMap::new();
    for (end, _, kind, what) in on_all(off) {
        if end == End::Unmarked {
            println!("off {end:?}\t{kind}\t{what}");
        }
        if kind != MISSING {
            *count.entry(end).or_default() += 1;
        }
    }
    println!("off {count:?}");
    let of = |end| count.get(&end).copied().unwrap_or_default();
    // The same one as with exact marks.
    assert!(of(End::Unmarked) <= 1);
    assert!(of(End::Named) > 100 * of(End::Found));
}
