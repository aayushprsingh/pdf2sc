//! What cannot be read is refused in one sentence, and a broken file never ends the program (#166). Original code.

mod common;

use common::{Sheet, stream, text, with};
use flate2::{Compression, write::DeflateEncoder};
use pdf2sc_reader::{Drawing, MOST_BYTES, Refusal};
use std::io::Write;

fn refused(bytes: Vec<u8>) -> Refusal {
    match Drawing::open(bytes).and_then(|d| d.read(0)) {
        Ok(page) => panic!("read, with {} lines", page.lines.len()),
        Err(why) => why,
    }
}

#[test]
fn no_pdf() {
    assert_eq!(refused(Vec::new()), Refusal::NoPdf);
    assert_eq!(refused(b"60 x 40 x 8\n".to_vec()), Refusal::NoPdf);
    let png = include_bytes!("../../tests/scans/pivot.png").to_vec();
    assert_eq!(refused(png), Refusal::NoPdf);
}

#[test]
fn too_large() {
    let most = usize::try_from(MOST_BYTES).expect("64 MB");
    assert_eq!(refused(vec![b' '; most + 1]), Refusal::TooLarge);
}

#[test]
fn a_password() {
    let sheet = Sheet {
        trailer: "/ID [<00> <00>] /Encrypt << /Filter /Standard /V 1 /R 2 /P -4 \
            /O <0000000000000000000000000000000000000000000000000000000000000000> \
            /U <0000000000000000000000000000000000000000000000000000000000000000> >>",
        ..with("")
    };
    assert_eq!(refused(sheet.bytes()), Refusal::Password);
}

#[test]
fn a_page_without_lines() {
    let words = Sheet {
        content: text("only words", 100.0, 200.0),
        ..Sheet::default()
    };
    assert_eq!(refused(words.bytes()), Refusal::Empty);
    let scan = Sheet {
        content: "q 600 0 0 400 0 0 cm BI /W 1 /H 1 /CS /G /BPC 8 ID a\nEI Q".into(),
        ..Sheet::default()
    };
    assert_eq!(refused(scan.bytes()), Refusal::Picture);
}

#[test]
fn a_page_with_too_much() {
    let lines: String = (0..60_001)
        .map(|i| format!("0 {i} m 9 {i} l S\n"))
        .collect();
    assert_eq!(refused(with(&lines).bytes()), Refusal::TooMuch);
    let way: String = (0..60_001).map(|i| format!("{} {i} l\n", i % 7)).collect();
    assert_eq!(
        refused(with(&format!("0 0 m {way} S")).bytes()),
        Refusal::TooMuch
    );
    let words: String = (0..6001)
        .map(|i| text("a", f64::from(i % 50) * 12.0, f64::from(i / 50) * 3.0))
        .collect();
    assert_eq!(refused(with(&words).bytes()), Refusal::TooMuch);
}

#[test]
fn a_page_of_an_impossible_size() {
    let sheet = Sheet {
        box_: "0 0 900000 400",
        ..with("")
    };
    assert_eq!(refused(sheet.bytes()), Refusal::PageSize);
}

/// The sentence ends one that SolidCraft begins with the name of the file.
#[test]
fn each_refusal_is_a_plain_sentence() {
    for why in [
        Refusal::TooLarge,
        Refusal::NoPdf,
        Refusal::Password,
        Refusal::NoPage,
        Refusal::PageSize,
        Refusal::PictureOnPage,
        Refusal::TooMuch,
        Refusal::CrowdedPicture,
        Refusal::ColoredPicture,
        Refusal::TooLong,
        Refusal::Unclear,
        Refusal::Damaged,
        Refusal::Picture,
        Refusal::Empty,
        Refusal::Crowded,
    ] {
        let text = why.to_string();
        assert!(
            text.len() < 120 && text.starts_with(char::is_lowercase),
            "{text}"
        );
    }
}

/// hayro leaves out all that comes behind a path that it cannot read (#180). A page that only ends in a strange way is whole.
#[test]
fn a_page_that_is_damaged_in_the_middle() {
    let damaged = |content: &str| {
        let page = with(content).read().expect("a drawing");
        (page.damaged, page.texts.len())
    };
    let word = text("R12", 100.0, 200.0);
    for bad in ["5 m 9 9 l S", "1e1 5 m 9 9 l S", "5 m 5 m 5 m", "(9 9 l"] {
        assert_eq!(damaged(&format!("{bad} {word}")), (true, 0), "{bad}");
    }
    for good in ["", "5 5 m 9 9 l S", "5 w 1 J unknown", "% words", "7 8"] {
        assert_eq!(damaged(&format!("{word} {good}")), (false, 1), "{good}");
    }
}

/// hayro gives what it could unpack up to the damage, as if that were all.
#[test]
fn a_page_whose_packed_content_is_damaged() {
    let mut out = DeflateEncoder::new(Vec::new(), Compression::best());
    out.write_all(b"10 10 m 200 10 l S\n").expect("packed");
    out.flush().expect("packed");
    let half = out.get_ref().clone();
    out.write_all(b"10 50 m 200 50 l S\n").expect("packed");
    let all = out.finish().expect("packed");
    // A block of a kind that does not exist.
    let broken = [&half[..], &[0xff]].concat();
    let page = |data: &[u8]| {
        let digits: String = data.iter().map(|b| format!("{b:02x}")).collect();
        let sheet = Sheet {
            content: digits + ">",
            content_entries: "/Filter [/ASCIIHexDecode /FlateDecode]",
            ..Sheet::default()
        };
        let page = sheet.read().expect("a drawing");
        (page.damaged, page.lines.len())
    };
    assert_eq!(page(&all), (false, 2));
    assert_eq!(page(&half), (true, 1), "cut off");
    assert_eq!(page(&broken), (true, 1), "broken");
}

#[test]
fn a_piece_that_cannot_be_unpacked() {
    let damaged = |digits: &str| {
        let mut sheet = with("/Form Do");
        sheet.resources = "/XObject << /Form 7 0 R >>";
        let entries = "/Type /XObject /Subtype /Form /BBox [0 0 600 400] /Filter /ASCIIHexDecode";
        sheet.more.push(stream(entries, digits));
        let form = sheet.read().expect("a drawing").damaged;
        sheet.content = "10 10 m 200 10 l S".into();
        sheet.page = "/Contents [3 0 R 7 0 R]";
        (form, sheet.read().expect("a drawing").damaged)
    };
    assert_eq!(damaged("20>"), (false, false));
    assert_eq!(damaged("no digits>"), (true, true));
}

/// A piece whose object is not in the file, or is no content, is left out without a word (#242).
#[test]
fn a_piece_that_is_missing() {
    let page = |entry: &'static str, content: &str| {
        let mut sheet = with(content);
        sheet.page = entry;
        sheet.resources = "/XObject << /Form 7 0 R /Lost 99 0 R >>";
        let form = "/Type /XObject /Subtype /Form /BBox [0 0 600 400]";
        sheet.more.push(stream(form, "10 50 m 200 50 l S"));
        let page = sheet.read().expect("a drawing");
        (page.damaged, page.lines.len())
    };
    for (entry, damaged) in [
        ("/Contents [3 0 R 7 0 R]", false),
        ("/Contents [3 0 R 99 0 R 7 0 R]", true),
        ("/Contents [3 0 R 7 0 R 4 0 R]", true),
    ] {
        assert_eq!(page(entry, ""), (damaged, 2), "{entry}");
    }
    assert_eq!(page("/Rotate 0", "/Form Do"), (false, 2));
    assert_eq!(page("/Rotate 0", "/Lost Do /Form Do"), (true, 2));
}

/// Files with bytes that were changed, left out or cut off: read or refused, but never a crash. Not compressed, so that
/// the changes reach the content of the page too.
#[test]
fn damaged_files_do_not_end_the_program() {
    let good = with(&format!(
        "/OC /On BDC {} EMC q 50 50 100 100 re W n [3 2] 0 d 1 0 0 1 5 5 cm 0 0 m 10 20 30 40 50 60 c h B Q",
        text("60 H7", 100.0, 200.0)
    ))
    .bytes();
    let mut state = 20_261_227_u64;
    let mut random = |n: usize| {
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        usize::try_from(state >> 33).unwrap_or(0) % n
    };
    for _ in 0..4000 {
        let mut bad = good.clone();
        for _ in 0..=random(4) {
            let at = random(bad.len());
            match random(4) {
                0 => bad[at] = b"0123456789-./<>[]() RmlcWq"[random(26)],
                1 => bad.truncate(at.max(1)),
                2 => drop(bad.drain(at..(at + 1 + random(20)).min(bad.len()))),
                _ => bad.splice(at..at, *b"99999999").for_each(drop),
            }
            if bad.is_empty() {
                bad.push(b' ');
            }
        }
        let _ = Drawing::open(bad).and_then(|d| d.read(0));
    }
}
