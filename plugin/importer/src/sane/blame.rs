//! Whom the sanity check blames (#301): the size that is wrong, and no right one beside it. Provenance: original code.

use super::faults::cases;
use super::right::rights;
use super::sheets;
use pdf2sc_plugin::build::sane::{Odd, odd};
use serde_json::Value;

fn blamed(file: &Value) -> Vec<usize> {
    // Some faults make a file that is refused at once.
    let file = pdf2sc_plugin::file::read(file.to_string().as_bytes()).ok();
    let odd = file.map(|f| odd(&f)).unwrap_or_default();
    odd.iter().flat_map(Odd::sizes).collect()
}

#[test]
fn the_wrong_size_is_blamed_and_no_other() {
    let (mut only, mut also, mut none, mut others) = (0, 0, 0, 0);
    for sheet in sheets::all() {
        for case in cases(&sheet) {
            let its = blamed(&case.file);
            let hit = case.wrong.iter().any(|w| its.contains(w));
            if its.is_empty() {
                none += 1;
            } else if hit && its.iter().all(|i| case.wrong.contains(i)) {
                only += 1;
            } else if hit {
                also += 1;
                println!("ALSO {} {} {its:?}", sheet.name, case.what);
            } else {
                others += 1;
                println!("OTHERS {} {} {} {its:?}", sheet.name, case.kind, case.what);
            }
        }
    }
    println!(
        "only the wrong ones {only}, also a right one {also}, nobody {none}, only right ones {others}"
    );
    // Two wrong ones that agree by chance can blame a right one. On the pin only two sizes speak, and both are named.
    assert!(only > 1300 && also <= 15 && others <= 2);
}

#[test]
fn a_right_size_is_not_blamed() {
    for sheet in sheets::all() {
        assert!(blamed(&sheet.file).is_empty(), "{}", sheet.name);
        for case in rights(&sheet) {
            let its = blamed(&case.file);
            let what = (sheet.name, case.kind, case.what);
            assert!(its.is_empty(), "{what:?} {its:?}");
        }
    }
}
