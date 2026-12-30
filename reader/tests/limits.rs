//! A small file that asks for a lot of work is refused soon, in a sentence (#166). Original code.

mod common;

use common::{Sheet, stream, with};
use flate2::{Compression, write::DeflateEncoder};
use pdf2sc_reader::{Drawing, Refusal};
use std::io::Write;
use std::time::{Duration, Instant};

/// `rows` forms, each of which draws the next one `times` times. The last one holds `inside`.
fn nested(rows: usize, times: usize, inside: &str) -> Sheet {
    let mut sheet = with("/Next Do");
    sheet.resources = "/XObject << /Next 7 0 R >>";
    for row in 0..rows {
        let next = 8 + row;
        let (entries, content) = if row + 1 < rows {
            let entries = format!("/Resources << /XObject << /Next {next} 0 R >> >>");
            (entries, "/Next Do ".repeat(times))
        } else {
            (String::new(), inside.to_string())
        };
        let form = format!("/Type /XObject /Subtype /Form /BBox [0 0 600 400] {entries}");
        sheet.more.push(stream(&form, &content));
    }
    sheet
}

#[test]
fn forms_that_are_drawn_too_often() {
    for inside in ["", "10 50 m 200 50 l S"] {
        let start = Instant::now();
        assert_eq!(nested(9, 10, inside).read().err(), Some(Refusal::TooMuch));
        let took = start.elapsed();
        assert!(took < Duration::from_secs(10), "{took:?}");
    }
}

#[test]
fn forms_of_a_usual_drawing() {
    let page = nested(3, 30, "10 50 m 200 50 l S")
        .read()
        .expect("a drawing");
    assert_eq!(page.lines.len(), 901);
}

#[test]
fn a_form_that_draws_itself_comes_to_an_end() {
    let form = |content: &str| {
        let mut sheet = with("/Next Do");
        sheet.resources = "/XObject << /Next 7 0 R >>";
        let entries = "/Type /XObject /Subtype /Form /BBox [0 0 600 400]";
        sheet.more.push(stream(entries, content));
        sheet.read().map(|page| page.lines.len())
    };
    assert_eq!(form("/Next Do"), Ok(1));
    assert_eq!(form("/Next Do /Next Do"), Err(Refusal::TooMuch));
}

/// What lies on the page is painted, so its forms count like those of the page.
#[test]
fn comments_that_draw_too_much() {
    let read = |comment: &'static str| {
        let mut sheet = nested(9, 10, "");
        sheet.content = "10 10 m 200 10 l S".into();
        sheet.page = comment;
        sheet.read().map(|page| page.lines.len())
    };
    let looks = [
        "/Annots [<< /Subtype /Stamp /Rect [0 0 9 9] /AP << /N 7 0 R >> >>]",
        "/Annots [<< /Subtype /Widget /Rect [0 0 9 9] /AS /On /AP << /N << /On 7 0 R >> >> >>]",
        "/Annots [<< /Subtype /Widget /Rect [0 0 9 9] /AP << /N << /Off 7 0 R >> >> >>]",
    ];
    for look in looks {
        assert_eq!(read(look), Err(Refusal::TooMuch), "{look}");
    }
    // One that is hidden is not painted.
    let hidden = "/Annots [<< /Subtype /Stamp /F 2 /Rect [0 0 9 9] /AP << /N 7 0 R >> >>]";
    assert_eq!(read(hidden), Ok(1));
}

/// Letters that nobody sees need their place in memory too.
#[test]
fn letters_with_a_clear_fill_count_too() {
    let read = |state: &str, times: usize| {
        let row = format!("({}) Tj ", "A".repeat(1000));
        let sheet = Sheet {
            resources: "/ExtGState << /Fill << /ca 0 >> >>",
            ..with(&format!("{state} BT /F1 1 Tf {} ET", row.repeat(times)))
        };
        sheet.read().map(|page| page.unseen)
    };
    assert_eq!(read("/Fill gs", 10), Ok(1));
    for state in ["", "/Fill gs"] {
        assert_eq!(read(state, 101), Err(Refusal::TooMuch), "{state}");
    }
}

#[test]
fn masks_and_patterns_count_too() {
    let read = |resources: &'static str, entries: &str, content: &str| {
        let mut sheet = with(content);
        sheet.resources = resources;
        sheet.more.push(stream(entries, ""));
        sheet.read().map(|page| page.lines.len())
    };
    let mask = "/ExtGState << /M << /SMask << /S /Alpha /G 7 0 R >> >> >>";
    let form = "/Type /XObject /Subtype /Form /BBox [0 0 600 400] /Group << /S /Transparency >>";
    assert_eq!(read(mask, form, &"/M gs ".repeat(100)), Ok(1));
    assert_eq!(
        read(mask, form, &"/M gs ".repeat(10_001)),
        Err(Refusal::TooMuch)
    );
    let tiles = |step: &str| {
        let entries = format!(
            "/PatternType 1 /PaintType 1 /TilingType 1 /BBox [0 0 100 100] /XStep {step} /YStep {step} /Resources << >>"
        );
        read(
            "/Pattern << /P 7 0 R >>",
            &entries,
            "/Pattern cs /P scn 20 20 50 50 re f",
        )
    };
    assert_eq!(tiles("100"), Ok(1));
    assert_eq!(tiles("0.5"), Err(Refusal::TooMuch));
}

/// To paint a picture takes time too (#301).
#[test]
fn pictures_that_are_drawn_too_often() {
    let of_file = "/Type /XObject /Subtype /Image /Width 1 /Height 1 /ColorSpace /DeviceGray /BitsPerComponent 8";
    let read = |one: &str, times: usize| {
        let mut sheet = with(&one.repeat(times));
        sheet.resources = "/XObject << /Dot 7 0 R >>";
        sheet.more.push(stream(of_file, "a"));
        sheet.read().map(|page| page.images)
    };
    let written = "BI /W 1 /H 1 /CS /G /BPC 8 ID a\nEI ";
    for one in ["/Dot Do ", written] {
        assert_eq!(read(one, 9_000), Ok(9_000), "{one}");
        assert_eq!(read(one, 10_001), Err(Refusal::TooMuch), "{one}");
    }
}

/// Such a picture needs more memory than a plugin has, whatever its data are. Its mask does too.
#[test]
fn a_picture_with_too_many_pixels() {
    let read = |size: &str, mask: &str, line: &str| {
        let entries = "/Type /XObject /Subtype /Image /ColorSpace /DeviceGray /BitsPerComponent 1";
        let mut sheet = with("");
        sheet.content = format!("{line} q 600 0 0 400 0 0 cm /Large Do Q");
        sheet.resources = "/XObject << /Large 7 0 R >>";
        let own = format!("{entries} {size} /SMask 8 0 R");
        sheet.more.push(stream(&own, "a"));
        sheet.more.push(stream(&format!("{entries} {mask}"), "a"));
        sheet.read().map(|page| page.images)
    };
    let (small, line) = ("/Width 1 /Height 1", "10 10 m 200 10 l S");
    // A3 with 600 dots to the inch.
    let a3 = "/Width 9921 /Height 7016";
    assert_eq!(read(a3, small, line), Ok(1));
    let large = "/Width 10241 /Height 8192";
    let refused = Err(Refusal::PictureOnPage);
    assert_eq!(read(large, small, line), refused);
    assert_eq!(read(small, large, line), refused);
    // Of a page that is only a scan, that is said.
    assert_eq!(read(large, small, ""), Err(Refusal::Picture));
    let written = with("BI /W 10241 /H 8192 /CS /G /BPC 1 ID a\nEI ").read();
    assert_eq!(written.err(), Some(Refusal::PictureOnPage));
}

/// This many megabytes of spaces, packed. Each piece ends at a whole byte, so that they can stand one after the other.
fn packed(megabytes: usize) -> Vec<u8> {
    let mut one = DeflateEncoder::new(Vec::new(), Compression::best());
    one.write_all(&vec![b' '; 1 << 20]).expect("packed");
    one.flush().expect("packed");
    let mut all = one.get_ref().repeat(megabytes);
    all.extend([3, 0]); // an empty last piece
    all
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

#[test]
fn a_page_that_is_too_long_when_it_is_unpacked() {
    let page = |megabytes| Sheet {
        content: hex(&packed(megabytes)),
        content_entries: "/Filter [/ASCIIHexDecode /FlateDecode]",
        ..Sheet::default()
    };
    assert_eq!(page(1).read().err(), Some(Refusal::Empty));
    assert_eq!(page(65).read().err(), Some(Refusal::TooMuch));
}

#[test]
fn a_page_of_many_parts_is_measured_as_one() {
    let mut sheet = with("");
    let part = hex(&packed(20));
    let entries = "/Filter [/ASCIIHexDecode /FlateDecode]";
    sheet.more.push(stream(entries, &part));
    sheet.page = "/Contents [3 0 R 7 0 R 7 0 R 7 0 R]";
    assert!(sheet.read().is_ok());
    sheet.page = "/Contents [3 0 R 7 0 R 7 0 R 7 0 R 7 0 R]";
    assert_eq!(sheet.read().err(), Some(Refusal::TooMuch));
}

/// hayro keeps the groups of objects unpacked, so all of them together have a limit that fits a plugin (#301).
#[test]
fn groups_of_objects_that_are_too_long_together() {
    let open = |groups: &[usize]| {
        let mut sheet = with("");
        for megabytes in groups {
            let entries = "/Type /ObjStm /N 0 /First 0 /Filter [/ASCIIHexDecode /FlateDecode]";
            sheet.more.push(stream(entries, &hex(&packed(*megabytes))));
        }
        Drawing::open(sheet.bytes()).err()
    };
    assert_eq!(open(&[12]), None);
    assert_eq!(open(&[4, 4, 4]), None);
    assert_eq!(open(&[13]), Some(Refusal::TooLong));
    assert_eq!(open(&[4, 4, 5]), Some(Refusal::TooLong));
}

#[test]
fn any_part_that_is_too_long_when_it_is_unpacked() {
    let open = |bytes: Vec<u8>| Drawing::open(bytes).err();
    // The table of the objects can be packed like this, and is unpacked before all others.
    let raw = |megabytes| {
        let mut bytes = with("").bytes();
        bytes.extend(b"\n<< /Filter /FlateDecode >>\nstream\n");
        bytes.extend(packed(megabytes));
        bytes.extend(b"\nendstream\n");
        bytes
    };
    assert_eq!(open(raw(2)), None);
    assert_eq!(open(raw(257)), Some(Refusal::TooLong));
    let mut sheet = with("");
    // 128 times the same byte, again and again.
    let runs = "8120".repeat(2 << 20) + "80>";
    let entries = "/Filter [/ASCIIHexDecode /RunLengthDecode]";
    sheet.more.push(stream(entries, &runs));
    assert_eq!(open(sheet.bytes()), None);
    sheet.more.push(stream(entries, &format!("8120{runs}")));
    assert_eq!(open(sheet.bytes()), Some(Refusal::TooLong));
}
