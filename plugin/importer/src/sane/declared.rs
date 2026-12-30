//! One size that the sheet calls not to scale (#301): there is a part with a mark at it, and another size that is wrong is found all
//! the same. Provenance: original code.

use super::faults::{cases, set, value};
use super::sheets::Sheet;
use super::{End, asked, built, end, on_all, right};
use pdf2sc_plugin::build::not_to_scale::ALONE;
use serde_json::{Value, json};
use std::collections::BTreeMap;

/// The sheet with one hole that is another size than its line says, and calls it so.
fn declared(sheet: &Sheet) -> Vec<(usize, Value)> {
    let all = sheet.file["dimensions"].as_array().into_iter().flatten();
    let round = all.enumerate().filter(|(_, d)| d["kind"] == "diameter");
    let one = |(i, d): (usize, &Value)| {
        let mut file = sheet.file.clone();
        set(&mut file, i, value(&sheet.file, i) * 0.9);
        let words = d["words"].as_str().map(|w| format!("{w}, NTS"));
        file["dimensions"][i]["words"] = json!(words.unwrap_or("NTS".into()));
        (i, file)
    };
    round.map(one).collect()
}

#[test]
fn a_size_not_to_scale_gives_a_part_with_a_mark_at_it() {
    let rows = |sheet: &Sheet| {
        let Some(good) = right(sheet) else {
            return Vec::new();
        };
        let one = |(i, file): (usize, Value)| match built(&file, sheet.thick) {
            Err(why) => (
                false,
                format!("{} {i}: {}: {}", sheet.name, why.rule, why.about),
            ),
            Ok(made) => {
                let only = (0..200).all(|k| (asked(&made, k) > asked(&good, k)) == (k == i));
                (only, format!("{} {i}: {:?}", sheet.name, made.params.asked))
            }
        };
        declared(sheet).into_iter().map(one).collect()
    };
    let all = on_all(rows);
    let not: Vec<&String> = all.iter().filter(|r| !r.0).map(|r| &r.1).collect();
    println!("{} of {} without: {not:#?}", not.len(), all.len());
    assert!(all.len() > 40 && not.is_empty(), "{not:#?}");
}

#[test]
fn another_wrong_size_beside_it_is_found() {
    let rows = |sheet: &Sheet| {
        let mut out = Vec::new();
        for (i, file) in declared(sheet).into_iter().take(1) {
            let Ok(good) = built(&file, sheet.thick) else {
                continue;
            };
            let with = Sheet {
                file,
                name: sheet.name,
                thick: sheet.thick,
                small: sheet.small,
            };
            let others = cases(&with).into_iter().filter(|c| !c.wrong.contains(&i));
            for case in others.filter(|c| c.kind != super::MISSING) {
                let (end, said) = end(&good, &case, sheet.thick);
                out.push((end, format!("{}\t{}\t{said}", sheet.name, case.what)));
            }
        }
        out
    };
    let mut count: BTreeMap<End, usize> = BTreeMap::new();
    for (end, what) in on_all(rows) {
        *count.entry(end).or_default() += 1;
        // A pin with three sizes: nothing is left that could contradict it, and the report says so.
        assert!(end != End::Unmarked || what.contains(ALONE), "{what}");
        if [End::Unmarked, End::Found].contains(&end) {
            println!("beside {end:?}\t{what}");
        }
    }
    println!("beside {count:?}");
    let of = |end| count.get(&end).copied().unwrap_or_default();
    assert!(of(End::Named) > 500);
    assert!(of(End::Unmarked) <= 1);
}
