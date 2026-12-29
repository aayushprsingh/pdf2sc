//! Letters that the PDF does not name (#188): the font inside has a table of its own for them, or their shape is a sign of
//! drawings. Each font is made here. Original code.

mod common;

use common::font::{
    Shape, Table, counterbore, countersink, depth, diameter, font, objects, plain, round_of,
};
use common::{Sheet, text, texts};
use pdf2sc_reader::Page;

/// `said` in the font F2, each letter by the place of its shape in `letters`.
fn own(said: &str, letters: &[(char, Shape)], x: f64, y: f64) -> String {
    let shape = |c: char| letters.iter().position(|l| l.0 == c).unwrap() + 1;
    let hex: String = said.chars().map(|c| format!("{:04x}", shape(c))).collect();
    format!("BT /F2 10 Tf 1 0 0 1 {x} {y} Tm <{hex}> Tj ET\n")
}

fn read(content: &str, file: &[u8]) -> Page {
    let mut sheet = Sheet {
        content: format!("10 10 m 200 10 l S\n{content}"),
        fonts: "/F2 7 0 R",
        ..Sheet::default()
    };
    sheet.more.extend(objects(7, file));
    sheet.read().unwrap()
}

fn letters(all: &str) -> Vec<(char, Shape)> {
    all.chars().map(|c| (c, plain())).collect()
}

#[test]
fn the_table_of_the_font_names_its_letters() {
    let all = letters("5R1.°2X");
    let content = own("R12.5", &all, 50.0, 100.0) + &own("5°", &all, 150.0, 100.0);
    let page = read(&content, &font(&all, Table::Unicode));
    assert_eq!(texts(&page), [("R12.5", false), ("5°", false)]);
}

/// The table of a font of signs calls them n, v, w and x, and that is not what they are.
#[test]
fn a_sign_is_known_by_its_shape() {
    let all = [
        ('n', diameter()),
        ('v', counterbore()),
        ('w', countersink()),
        ('x', depth()),
    ];
    let row = |c: &str, y: f64| own(c, &all, 50.0, y) + &text("12", 66.0, y);
    let content = row("n", 200.0) + &row("v", 170.0) + &row("w", 140.0) + &row("x", 110.0);
    for table in [Table::Symbols(0xf000), Table::Unicode, Table::None] {
        let page = read(&content, &font(&all, table));
        let said: String = page.texts.iter().map(|t| t.text.as_str()).collect();
        assert_eq!(said.replace(' ', ""), "Ø12⌴12⌵12↧12");
    }
}

/// The arrow of this font has a head that is too low to be known. The table calls it x, and `Ø6 x 12` is another drawing.
#[test]
fn a_font_that_calls_one_sign_a_letter_names_nothing() {
    let low = |y: i16| if y < 620 { y / 2 } else { y };
    let arrow = depth().concat();
    let missed = arrow.into_iter().map(|(x, y)| (x, low(y))).collect();
    let all = [('n', diameter()), ('x', vec![missed]), ('6', plain())];
    // Also when the sign that is known comes later, or not at all on this page.
    for (said, reads) in [
        ("n6x", "Ø\u{fffd}\u{fffd}"),
        ("x6n", "\u{fffd}\u{fffd}Ø"),
        ("x", "\u{fffd}"),
    ] {
        let page = read(&own(said, &all, 50.0, 100.0), &font(&all, Table::Unicode));
        assert_eq!(texts(&page), [(reads, false)]);
    }
}

/// A font of letters has an Ø too, and calls it so.
#[test]
fn a_sign_by_its_own_name_says_nothing_against_the_table() {
    let all = [('Ø', diameter()), ('6', plain())];
    let page = read(&own("Ø6", &all, 50.0, 100.0), &font(&all, Table::Unicode));
    assert_eq!(texts(&page), [("Ø6", false)]);
}

/// Another font is painted then, and its Ø has a number that means something else in the font of the drawing.
#[test]
fn a_font_that_is_not_in_the_file_shows_no_sign() {
    for name in ["Made", "ArialMT", "TimesNewRomanPSMT", "Courier", "Symbol"] {
        let mut sheet = Sheet {
            content: "10 10 m 200 10 l S\n".into(),
            fonts: "/F2 7 0 R",
            ..Sheet::default()
        };
        for n in 1..400 {
            let (x, y) = (20 + n % 20 * 28, 30 + n / 20 * 17);
            sheet.content += &format!("BT /F2 10 Tf 1 0 0 1 {x} {y} Tm <{n:04x}> Tj ET\n");
        }
        for object in objects(7, &[]) {
            let without = object.replace("/FontFile2 10 0 R", "");
            sheet
                .more
                .push(without.replace("/Made", &format!("/{name}")));
        }
        let page = sheet.read().unwrap();
        let said: String = page.texts.iter().map(|t| t.text.as_str()).collect();
        assert!(!said.is_empty());
        assert!(!said.contains(['Ø', '⌴', '⌵', '↧']), "{name}: {said}");
    }
}

/// Each shape is an Ø of nearly 200 pieces. A hostile file can have thousands of them. The table of a font that nobody could look at to
/// the end is not taken either.
#[test]
fn after_some_work_no_shape_is_looked_at_any_more() {
    let codes = (0..40).filter_map(|n| char::from_u32(0x100 + n));
    let all: Vec<(char, Shape)> = codes.map(|c| (c, round_of(93))).collect();
    let said: String = all.iter().map(|l| l.0).collect();
    let content = own(&said, &all, 20.0, 100.0).replace("10 Tf", "1 Tf");
    for table in [Table::Symbols(0xf000), Table::Unicode] {
        let page = read(&content, &font(&all, table));
        let said: String = page.texts.iter().map(|t| t.text.as_str()).collect();
        let rest = said.trim_start_matches('Ø');
        assert!(said.starts_with('Ø') && !rest.is_empty(), "{said}");
        assert!(rest.chars().all(|c| c == '\u{fffd}'), "{said}");
    }
}

/// A font of symbols says nothing about a shape that is no known sign, and one without a table nothing at all.
#[test]
fn what_nobody_says_stays_unknown() {
    let all = letters("n8");
    for table in [Table::Symbols(0xf000), Table::Symbols(0), Table::None] {
        let page = read(&own("n8", &all, 50.0, 100.0), &font(&all, table));
        assert_eq!(texts(&page), [("\u{fffd}\u{fffd}", false)]);
    }
    // Codes of Unicode that each font uses as it likes.
    let all = letters("\u{e001}\u{f038}");
    let page = read(
        &own("\u{e001}\u{f038}", &all, 50.0, 100.0),
        &font(&all, Table::Unicode),
    );
    assert_eq!(texts(&page), [("\u{fffd}\u{fffd}", false)]);
}

#[test]
fn a_font_that_is_cut_off_in_its_table_gives_no_letters() {
    let all = letters("12");
    let whole = font(&all, Table::Unicode);
    for long in [0, 11, 40, 130, 150] {
        let page = read(&own("12", &all, 50.0, 100.0), &whole[..long]);
        assert!(page.texts.iter().all(|t| !t.text.contains('1')), "{long}");
    }
}
