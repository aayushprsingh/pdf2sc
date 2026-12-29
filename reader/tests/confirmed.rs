//! A sign that only its shape in the font tells (#188): the size or the note asks, unless the sheet confirms it. The fonts and the
//! sheets are made here. Original code.

mod common;

use common::drawn::{arm, length, sizes_of, two};
use common::font::{Shape, Table, counterbore, depth, diameter, font, objects, plain};
use common::{Sheet, text};
use pdf2sc_reader::sizes::{Doubt, Size, Sizes};

/// The signs by the letters that stand for them in `signs`.
fn all_signs() -> [(char, Shape); 3] {
    [('n', diameter()), ('v', counterbore()), ('x', depth())]
}

fn sign(code: usize, x: f64, y: f64) -> String {
    format!("BT /F2 10 Tf 1 0 0 1 {x} {y} Tm <{code:04x}> Tj ET\n")
}

/// Each piece behind the other: a sign by its number in the font, or a text.
fn callout(pieces: &[(usize, &str)], mut x: f64, y: f64) -> String {
    let mut out = String::new();
    for (code, said) in pieces {
        if *code > 0 {
            out += &sign(*code, x, y);
            x += 7.0;
        }
        out += &text(said, x, y);
        x += 5.6 * said.len() as f64 + 3.0;
    }
    out
}

fn read(content: &str, signs: &[(char, Shape)], table: Table) -> Sizes {
    let mut sheet = Sheet {
        content: content.into(),
        fonts: "/F2 7 0 R",
        ..Sheet::default()
    };
    sheet.more.extend(objects(7, &font(signs, table)));
    sizes_of(&sheet)
}

fn by_symbols(content: &str) -> Sizes {
    read(content, &all_signs(), Table::Symbols(0xf000))
}

fn size<'a>(all: &'a Sizes, text: &str) -> &'a Size {
    let found = all.sizes.iter().find(|s| s.text == text);
    found.unwrap_or_else(|| panic!("no {text}: {all:#?}"))
}

/// A diameter over the dimension line of a shaft, which is no circle. 40 mm are 80 points.
fn at_line() -> String {
    length("", 300.0, 200.0, 80.0) + &callout(&[(1, "40")], 330.0, 203.0)
}

#[test]
fn a_diameter_that_fits_the_scale_has_no_mark() {
    let all = by_symbols(&(two() + &at_line()));
    let shaft = size(&all, "Ø40");
    assert_eq!(shaft.fits, Some(true));
    assert!(shaft.sure(), "{:?}", shaft.doubts);
}

#[test]
fn a_diameter_that_nothing_confirms_asks() {
    let all = by_symbols(&at_line());
    let shaft = size(&all, "Ø40");
    assert_eq!((shaft.fits, shaft.points.len()), (None, 3));
    assert_eq!(shaft.doubts, [Doubt::ByShape('Ø')]);
    // The same when the font itself calls it so: then it is no sign by its shape alone.
    for name in ['Ø', 'ø', '\u{2300}'] {
        let all = read(&at_line(), &[(name, diameter())], Table::Unicode);
        let shaft = size(&all, "Ø40");
        assert_eq!((shaft.fits, &shaft.doubts[..]), (None, &[][..]), "{name}");
    }
    // The codes of a font of symbols say nothing.
    let all = read(&at_line(), &[('Ø', diameter())], Table::Symbols(0));
    assert_eq!(size(&all, "Ø40").doubts, [Doubt::ByShape('Ø')]);
}

/// The scale is not known. A whole round shows that a Ø is meant; a part of one can be a corner.
#[test]
fn a_round_confirms_a_diameter() {
    let said = callout(&[(1, "12")], 155.0, 196.5);
    let whole = arm(100.0, 200.0, 12.0);
    let all = by_symbols(&(whole.clone() + &said));
    let hole = size(&all, "Ø12");
    assert_eq!((hole.fits, &hole.doubts[..]), (None, &[][..]));
    // Only its right half.
    let from = whole.find('\n').unwrap();
    let half = "100 188 m 106.63 188 112 193.37 112 200 c 112 206.63 106.63 212 100 212 c S";
    let all = by_symbols(&(half.to_string() + &whole[from..] + &said));
    let corner = size(&all, "Ø12");
    assert_eq!(corner.points.len(), 3);
    assert!(corner.doubts.contains(&Doubt::ByShape('Ø')), "{corner:?}");
}

/// Nothing in the drawing is compared with the depth of a callout, also when its hole is sure.
#[test]
fn a_depth_that_nothing_confirms_asks() {
    let said = callout(&[(1, "12"), (3, "5")], 161.0, 196.5);
    let all = by_symbols(&(two() + &arm(100.0, 200.0, 12.0) + &said));
    let hole = size(&all, "Ø12");
    assert!(hole.sure(), "{:?}", hole.doubts);
    let [note] = &all.notes[..] else {
        panic!("{:#?}", all.notes)
    };
    assert!(note.text.starts_with('↧'), "{note:?}");
    assert_eq!(note.doubts, [Doubt::ByShape('↧')]);
    let told = note.doubts[0].to_string();
    assert!(told.contains("sign ↧") && told.contains("shape"), "{told}");
}

/// All of the callout is one text in one font, which names its digits and not its signs. The round confirms the Ø, and the depth asks.
#[test]
fn each_sign_of_one_text_is_asked_for_itself() {
    let digits = [('1', plain()), ('2', plain()), ('5', plain())];
    let signs = [('\u{e001}', diameter()), ('\u{e002}', depth())];
    let all: Vec<(char, Shape)> = signs.into_iter().chain(digits).collect();
    let said = "BT /F2 10 Tf 1 0 0 1 155 196.5 Tm <00010003000400020005> Tj ET\n";
    let all = read(&(arm(100.0, 200.0, 12.0) + said), &all, Table::Unicode);
    assert!(size(&all, "Ø12").doubts.is_empty(), "{:#?}", all.sizes);
    let notes: Vec<_> = all
        .notes
        .iter()
        .map(|n| (&n.text[..], &n.doubts[..]))
        .collect();
    assert_eq!(notes, [("↧5", &[Doubt::ByShape('↧')][..])]);
}

/// A depth at a dimension line of its own is a length, and that line can confirm it.
#[test]
fn a_depth_at_its_own_line_is_confirmed_by_its_length() {
    let deep = length("", 300.0, 200.0, 80.0) + &callout(&[(3, "40")], 330.0, 203.0);
    let known = by_symbols(&(two() + &deep));
    assert!(size(&known, "40").sure(), "{:#?}", known.sizes);
    let all = by_symbols(&deep);
    assert_eq!(size(&all, "40").doubts, [Doubt::ByShape('↧')]);
}

/// A round says that the size is a diameter, and not that it is the one of a counterbore.
#[test]
fn a_round_alone_does_not_confirm_a_counterbore() {
    let said = sign(2, 155.0, 196.5) + &callout(&[(1, "12")], 162.0, 196.5);
    let hole = arm(100.0, 200.0, 12.0) + &said;
    let all = by_symbols(&hole);
    assert_eq!(size(&all, "Ø12").doubts, [Doubt::ByShape('⌴')]);
}
