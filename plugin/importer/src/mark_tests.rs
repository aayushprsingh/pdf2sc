//! Pixel limits and packing measurements for the original-sheet picture.
//! Provenance: original tests, PNG decoding through the public png API (MIT/Apache-2.0).

use super::*;
use std::io::Cursor;

fn unpack(picture: &Picture) -> Vec<u8> {
    let mut decoder = png::Decoder::new(Cursor::new(&picture.png));
    decoder.set_transformations(png::Transformations::EXPAND);
    let mut reader = decoder.read_info().expect("PNG");
    let mut bytes = vec![0; reader.output_buffer_size().expect("bounded picture")];
    let info = reader.next_frame(&mut bytes).expect("pixels");
    assert_eq!(info.color_type, png::ColorType::Rgb);
    bytes.truncate(info.buffer_size());
    bytes
}

// The old RGB encoder, including its allocation for each row, is the comparison.
fn original(above: &Painted, below: &Painted) -> Picture {
    let pixels = [below.pixels()[0], above.pixels()[1] + below.pixels()[1]];
    let mut png = Vec::new();
    let mut encoder = png::Encoder::new(&mut png, pixels[0], pixels[1]);
    encoder.set_color(png::ColorType::Rgb);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.set_filter(png::Filter::NoFilter);
    let mut writer = encoder.write_header().expect("header");
    let mut rows = writer.stream_writer().expect("stream");
    for row in [above, below].iter().flat_map(|p| p.rows()) {
        let row: Vec<u8> = row.flatten().collect();
        rows.write_all(&row).expect("row");
    }
    rows.finish().expect("rows finished");
    writer.finish().expect("PNG finished");
    Picture { png, pixels }
}

fn line(sheet: &Painted, with_part: bool) -> Painted {
    let wide = f64::from(sheet.pixels()[0]) / PIXELS;
    let high = (strip(wide).high * PIXELS).ceil() / PIXELS;
    Drawing::open(page(wide, high, with_part))
        .expect("banner PDF")
        .paint(0)
        .expect("banner page")
        .expect("banner pixels")
}

#[test]
fn gray_picture_uses_the_decided_palette() {
    let sheet = Drawing::open(crate::tests::sheet()).expect("sheet");
    let sheet = sheet.paint(0).expect("page").expect("pixels");
    limits(&sheet, false);
}

fn limits(sheet: &Painted, colour: bool) {
    for with_part in [false, true] {
        compare(sheet, colour, with_part);
    }
}

fn compare(sheet: &Painted, colour: bool, with_part: bool) {
    let above = line(sheet, with_part);
    let packed = stacked(&above, sheet).expect("PNG");
    let reference = original(&above, sheet);
    assert_eq!(packed.pixels, reference.pixels);
    let old = unpack(&reference);
    let new = unpack(&packed);
    assert_eq!(old.len(), new.len());
    if colour {
        assert_eq!(packed.png[25], 2, "colour stays RGB");
        assert_eq!(old, new, "every coloured-sheet pixel stays exact");
        return;
    }
    assert_eq!(packed.png[25], 3, "indexed PNG, not three-byte RGB");
    let reader = png::Decoder::new(Cursor::new(&packed.png))
        .read_info()
        .expect("palette");
    let palette = reader.info().palette.as_ref().expect("indexed palette");
    assert_eq!(palette.len(), 256 * 3);
    assert!(
        palette[..240 * 3]
            .chunks(3)
            .all(|p| p[0] == p[1] && p[1] == p[2])
    );
    assert_eq!(&palette[255 * 3..], COLOR);
    let start = (above.pixels()[0] * above.pixels()[1] * 3) as usize;
    assert!(
        old[start..]
            .iter()
            .zip(&new[start..])
            .all(|(a, b)| a.abs_diff(*b) <= 1)
    );
    // At most eight levels per channel on antialiased red letters, and exactly
    // the same letter shapes at half ink coverage: no stroke is lost or added.
    assert!(
        old[..start]
            .iter()
            .zip(&new[..start])
            .all(|(a, b)| a.abs_diff(*b) <= 8)
    );
    for (a, b) in old[..start].chunks(3).zip(new[..start].chunks(3)) {
        assert_eq!(a[1] < 147, b[1] < 147, "half-coverage letter shape");
    }
    for (a, b) in old.chunks(3).zip(new.chunks(3)) {
        if a == [0, 0, 0] || a == [255, 255, 255] || a == COLOR {
            assert_eq!(a, b, "black, white and full red stay exact");
        }
    }
}

#[test]
fn a_sheet_with_its_own_colour_stays_exact() {
    let gray = Drawing::open(crate::tests::sheet()).expect("sheet");
    let gray = gray.paint(0).expect("page").expect("pixels");
    // The made-up banner is itself a sheet with red ink, including antialiasing.
    limits(&line(&gray, true), true);
}

#[test]
fn a_turned_sheet_and_a_scan_keep_their_pixels_within_the_limit() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let turned =
        Drawing::open(std::fs::read(root.join("tests/drawings/09-lying.pdf")).expect("PDF"))
            .expect("made-up turned drawing");
    for (quarters, askew) in [(1, 0.0), (0, 0.03)] {
        let turn = Some(pdf2sc_reader::Turn { quarters, askew });
        limits(
            &turned.paint_turned(0, turn).expect("page").expect("pixels"),
            false,
        );
    }
    let scan = std::fs::read(root.join("tests/pictures/plate.png")).expect("made-up scan");
    let scan = pdf2sc_reader::scan::Shot::open(&scan).expect("scan");
    limits(&scan.paint().expect("pixels"), false);
}

#[test]
fn all_256_grays_stay_within_one_level() {
    let mut png = Vec::new();
    let mut encoder = png::Encoder::new(&mut png, 256, 2);
    encoder.set_color(png::ColorType::Grayscale);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header().expect("header");
    let ramp: Vec<u8> = (0..=255).cycle().take(512).collect();
    writer.write_image_data(&ramp).expect("gray ramp");
    writer.finish().expect("PNG");
    let shot = pdf2sc_reader::scan::Shot::open(&png).expect("ramp");
    limits(&shot.paint().expect("pixels"), false);
}

#[test]
#[ignore = "three-run comparison of PNG packing, not a time limit"]
fn time_picture_packing() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    for name in [
        "tests/full/full-14-0-0.pdf",
        "tests/full/full-6-2-0.pdf",
        "tests/drawings/15-shop-sheet.pdf",
        "tests/drawings/09-lying.pdf",
    ] {
        let drawing =
            Drawing::open(std::fs::read(root.join(name)).expect("made-up PDF")).expect("drawing");
        let sheet = drawing.paint(0).expect("page").expect("pixels");
        measure(name, &sheet);
        if name.ends_with("15-shop-sheet.pdf") {
            measure("coloured-banner", &line(&sheet, true));
        }
    }
    let scan = std::fs::read(root.join("tests/pictures/plate.png")).expect("scan");
    let scan = pdf2sc_reader::scan::Shot::open(&scan).expect("made-up scan");
    measure("tests/pictures/plate.png", &scan.paint().expect("pixels"));
}

fn measure(name: &str, sheet: &Painted) {
    let above = line(sheet, true);
    for run in 1..=3 {
        for (kind, old) in [("before", true), ("after", false)] {
            let start = std::time::Instant::now();
            let picture = if old {
                original(&above, sheet)
            } else {
                stacked(&above, sheet).expect("PNG")
            };
            println!(
                "{name} {kind} run {run}: {:.3} ms, {} B",
                start.elapsed().as_secs_f64() * 1000.0,
                picture.png.len()
            );
        }
    }
}
