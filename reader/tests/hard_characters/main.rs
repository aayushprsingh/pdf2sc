//! Hard characters (#309): one made-up character with one fault that real scans have, one test each. The name says both:
//! `joined::d8` is an 8 that touches the digit beside it. A case that fails today stands in known.json; when a repair makes it right, its
//! test is red until its row is taken out. README.md says how the faults were found and how near the made-up ones are to the real ones.
//!
//!     cargo test -p pdf2sc-reader --test hard_characters                       each case against the list
//!     cargo test -p pdf2sc-reader --test hard_characters -- --ignored --nocapture rates       each fault with many seeds
//!     cargo test -p pdf2sc-reader --test hard_characters -- --ignored pictures                paints them into target/
//!
//! Provenance: original code. The fonts are those of tests/charts/fonts (SIL Open Font License 1.1).

mod draw;
mod faults;
mod judge;

use draw::Picture;
use faults::{ALL, Fault, drawn};
use judge::{ANSWERS, answer, name};
use std::collections::BTreeMap;

/// One module for each fault, one test for each character, and the list of all.
macro_rules! cases {
    ($($module:ident $fault:ident: $($test:ident $c:literal)*;)*) => {
        const CASES: &[(Fault, char)] = &[$($((Fault::$fault, $c),)*)*];
        $(mod $module {
            $(#[test]
            fn $test() -> Result<(), String> {
                crate::judge::against(crate::faults::Fault::$fault, $c)
            })*
        })*
    };
}

cases! {
    joined Joined: d0 '0' d1 '1' d2 '2' d3 '3' d4 '4' d5 '5' d6 '6' d7 '7' d8 '8' d9 '9' r 'R' a 'A';
    crossed Crossed: d0 '0' d1 '1' d2 '2' d3 '3' d4 '4' d5 '5' d6 '6' d7 '7' d8 '8' d9 '9' r 'R';
    line Line: d0 '0' d1 '1' d2 '2' d3 '3' d4 '4' d5 '5' d6 '6' d7 '7' d8 '8' d9 '9' r 'R';
    fraction Fraction: bar '/' d1 '1' d2 '2' d3 '3' d4 '4' d5 '5' d6 '6' d8 '8';
    hand Hand: d0 '0' d1 '1' d2 '2' d3 '3' d4 '4' d5 '5' d6 '6' d7 '7' d8 '8' d9 '9' r 'R' b 'B' s 'S' c 'C';
    filled Filled: d0 '0' d6 '6' d8 '8' d9 '9' r 'R';
    broken Broken: d0 '0' d1 '1' d2 '2' d3 '3' d4 '4' d5 '5' d6 '6' d7 '7' d8 '8' d9 '9';
    small Small: d0 '0' d1 '1' d2 '2' d3 '3' d4 '4' d5 '5' d6 '6' d7 '7' d8 '8' d9 '9' r 'R' diameter 'Ø';
    blurred Blurred: d0 '0' d1 '1' d2 '2' d3 '3' d4 '4' d5 '5' d6 '6' d7 '7' d8 '8' d9 '9' r 'R' diameter 'Ø';
    point Point: point '.';
    old_type OldType: d0 '0' d1 '1' d2 '2' d3 '3' d4 '4' d5 '5' d6 '6' d7 '7' d8 '8' d9 '9';
}

#[test]
fn each_row_of_the_list_has_its_test() {
    let names: Vec<String> = CASES.iter().map(|(f, c)| name(*f, *c)).collect();
    let lost: Vec<String> = judge::listed().filter(|n| !names.contains(n)).collect();
    assert!(lost.is_empty(), "in known.json, and no test: {lost:?}");
}

/// How often each answer comes, for each fault with many seeds: to hold it against the counts of the real ones in README.md.
#[test]
#[ignore = "a count for README.md, no test"]
fn rates() {
    const SEEDS: u64 = 40;
    let mut all: BTreeMap<Fault, [usize; 5]> = BTreeMap::new();
    for (fault, c) in CASES {
        let seeds = if *c == '.' { 10 * SEEDS } else { SEEDS };
        for seed in 0..seeds {
            let now = answer(&drawn(*fault, *c, seed + 100), *c);
            all.entry(*fault).or_default()[ANSWERS.iter().position(|a| *a == now).unwrap()] += 1;
        }
    }
    println!(
        "| fault | drawn | right | right, with a doubt | nothing | wrong, with a doubt | wrong | read |"
    );
    println!("|---|---|---|---|---|---|---|---|");
    for fault in ALL {
        let n = all[&fault];
        let sum: usize = n.iter().sum();
        let each: Vec<String> = n.iter().map(ToString::to_string).collect();
        let read = 100 * (n[0] + n[1]) / sum;
        println!("| {fault:?} | {sum} | {} | {read} % |", each.join(" | "));
    }
}

/// What the list has to say today.
#[test]
#[ignore = "writes nothing, prints known.json"]
fn list() {
    let mut out: BTreeMap<String, BTreeMap<String, String>> = BTreeMap::new();
    for (fault, c) in CASES {
        let now = answer(&drawn(*fault, *c, judge::seed(*fault, *c)), *c);
        if now > judge::Answer::RightDoubt {
            let own = out.entry(format!("{fault:?}")).or_default();
            own.insert(c.to_string(), now.to_string());
        }
    }
    println!("{}", serde_json::to_string_pretty(&out).unwrap());
}

/// The answer may not hang on the last bit of a number, as another processor can round it in another way: each case with every pixel
/// one step lighter or darker, by turns. For a loose one it names the next seed that is steady.
#[test]
#[ignore = "names the cases whose answer hangs on a hair"]
fn steady() {
    let is_steady = |fault: Fault, c: char, seed: u64| {
        let first = answer(&drawn(fault, c, seed), c);
        (0..12_usize).all(|turn| {
            let mut p = drawn(fault, c, seed);
            for (i, v) in p.grey.iter_mut().enumerate() {
                let up = (i * (turn + 3) / 7 + i / p.w + turn).is_multiple_of(2);
                *v = if up {
                    v.saturating_add(1)
                } else {
                    v.saturating_sub(1)
                };
            }
            answer(&p, c) == first
        })
    };
    let loose = CASES
        .iter()
        .filter(|(f, c)| !is_steady(*f, *c, judge::seed(*f, *c)));
    let next = loose.map(|(f, c)| {
        let seed = (2..50).find(|s| is_steady(*f, *c, *s)).unwrap();
        format!("(Fault::{f:?}, {c:?}, {seed}),")
    });
    let next: Vec<String> = next.collect();
    assert!(next.is_empty(), "OTHER_SEED needs\n{}", next.join("\n"));
}

/// Each case with eight seeds as one picture for each fault, in target/hard-characters (PGM, a format of plain grey bytes).
#[test]
#[ignore = "paints pictures to look at"]
fn pictures() {
    const SIDE: usize = 100;
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../target/hard-characters");
    std::fs::create_dir_all(&folder).unwrap();
    for fault in ALL {
        let own: Vec<char> = CASES.iter().filter(|c| c.0 == fault).map(|c| c.1).collect();
        let (w, h) = (SIDE * own.len(), SIDE * 8);
        let mut sheet = vec![255_u8; w * h];
        for (k, c) in own.iter().enumerate() {
            for seed in 0..8 {
                let p: Picture = drawn(fault, *c, seed as u64 + 1);
                for y in 0..p.h.min(SIDE) {
                    let to = (seed * SIDE + y) * w + k * SIDE;
                    let n = p.w.min(SIDE);
                    sheet[to..to + n].copy_from_slice(&p.grey[y * p.w..y * p.w + n]);
                }
            }
        }
        let mut bytes = format!("P5 {w} {h} 255\n").into_bytes();
        bytes.extend(sheet);
        std::fs::write(folder.join(format!("{fault:?}.pgm")), bytes).unwrap();
    }
}
