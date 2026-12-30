//! The picture of the sheet with a line above it that says that it is the original (#188). What it says, its color and its place
//! stand in `plugin/src/mark.rs`, for the web page too. The line is painted as a small PDF page of its own, by the same painter.
//! Provenance: original code on the public interface of the crate png (MIT or Apache-2.0), after ISO 32000 for the page.

use pdf2sc_plugin::mark::{COLOR, strip, words};
use pdf2sc_reader::Drawing;
use pdf2sc_reader::picture::{Painted, Picture};
use std::io::Write;

#[cfg(test)]
#[path = "mark_tests.rs"]
mod packing_tests;

/// `Drawing::paint` makes two pixels of each point.
const PIXELS: f64 = 2.0;

/// The strip as a page of one line, in points.
fn page(wide: f64, high: f64, with_part: bool) -> Vec<u8> {
    let s = strip(wide);
    let [r, g, b] = COLOR.map(|c| f64::from(c) / 255.0);
    let content = format!(
        "{r:.3} {g:.3} {b:.3} rg BT /F1 {} Tf {} {} Td ({}) Tj ET",
        s.letters,
        s.from[0],
        s.from[1],
        words(with_part)
    );
    let font = "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica-Bold >>";
    format!(
        "%PDF-1.7\n1 0 obj\n<< /Type /Catalog /Pages 2 0 R >>\nendobj\n\
         2 0 obj\n<< /Type /Pages /Kids [3 0 R] /Count 1 >>\nendobj\n\
         3 0 obj\n<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {wide} {high}] /Contents 4 0 R \
         /Resources << /Font << /F1 {font} >> >> >>\nendobj\n\
         4 0 obj\n<< /Length {} >>\nstream\n{content}\nendstream\nendobj\n\
         trailer\n<< /Root 1 0 R >>\n%%EOF\n",
        content.len()
    )
    .into_bytes()
}

/// The decided 240 grays and 16 reds (#288): gray error is at most 1/255; black, white and COLOR are exact.
fn palette() -> Vec<u8> {
    let grays = (0..240).flat_map(|i| [((i * 255 + 119) / 239) as u8; 3]);
    let reds =
        (0..16).flat_map(|i| COLOR.map(|c| (255 - ((255 - u16::from(c)) * i + 7) / 15) as u8));
    grays.chain(reds).collect()
}

/// Both pictures as one. PNG can write each row as what it differs in from the one above. To look for the best way takes three times
/// as long on a drawing, which is white nearly everywhere, and makes the file 6 to 11 % smaller (#288).
fn stacked(above: &Painted, below: &Painted) -> Option<Picture> {
    let [[wide, high], [its, more]] = [below.pixels(), above.pixels()];
    if wide != its {
        return None;
    }
    let pixels = [wide, high + more];
    // Only the sheet decides: the strip always has red lettering. Any colour of
    // the sheet itself keeps the entire picture in exact RGB.
    let indexed = below.rows().flatten().all(|p| p[0] == p[1] && p[1] == p[2]);
    let mut out = Vec::new();
    let mut encoder = png::Encoder::new(&mut out, pixels[0], pixels[1]);
    encoder.set_color(if indexed {
        png::ColorType::Indexed
    } else {
        png::ColorType::Rgb
    });
    if indexed {
        encoder.set_palette(palette());
    }
    encoder.set_depth(png::BitDepth::Eight);
    encoder.set_filter(png::Filter::NoFilter);
    let mut writer = encoder.write_header().ok()?;
    let mut rows = writer.stream_writer().ok()?;
    let mut buffer = Vec::with_capacity(wide as usize * if indexed { 1 } else { 3 });
    let gray: [u8; 256] = std::array::from_fn(|v| ((v * 239 + 127) / 255) as u8);
    let red: [u8; 256] = std::array::from_fn(|g| {
        let span = 255 - usize::from(COLOR[1]);
        240 + (((255 - g) * 15 + span / 2) / span).min(15) as u8
    });
    for (picture, lookup) in [(above, &red), (below, &gray)] {
        for row in picture.rows() {
            buffer.clear();
            if indexed {
                buffer.extend(row.map(|p| lookup[usize::from(p[1])]));
            } else {
                buffer.extend(row.flatten());
            }
            rows.write_all(&buffer).ok()?;
        }
    }
    rows.finish().ok()?;
    writer.finish().ok()?;
    Some(Picture { png: out, pixels })
}

/// None when the line cannot be painted: then the name of the picture alone says it.
pub fn marked(sheet: &Painted, with_part: bool) -> Option<Picture> {
    let wide = f64::from(sheet.pixels()[0]) / PIXELS;
    let high = (strip(wide).high * PIXELS).ceil() / PIXELS;
    let line = Drawing::open(page(wide, high, with_part)).ok()?;
    stacked(&line.paint(0).ok()??, sheet)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    /// The rows of a picture.
    fn rows(p: &Picture) -> Vec<Vec<u8>> {
        let mut decoder = png::Decoder::new(Cursor::new(p.png.clone()));
        decoder.set_transformations(png::Transformations::EXPAND);
        let mut reader = decoder.read_info().expect("a PNG");
        let mut out = Vec::new();
        while let Some(row) = reader.next_row().expect("a row") {
            out.push(row.data().to_vec());
        }
        out
    }

    #[test]
    fn the_line_stands_above_the_sheet_and_covers_nothing() {
        let sheet = Drawing::open(crate::tests::sheet()).expect("a PDF");
        let sheet = sheet.paint(0).expect("a page").expect("a picture");
        for with_part in [true, false] {
            let both = marked(&sheet, with_part).expect("a picture");
            let old: Vec<Vec<u8>> = sheet.rows().map(|r| r.flatten().collect()).collect();
            let all = rows(&both);
            let above = all.len() - old.len();
            assert_eq!(both.pixels, [sheet.pixels()[0], all.len() as u32]);
            assert!(
                all[above..]
                    .iter()
                    .flatten()
                    .zip(old.iter().flatten())
                    .all(|(a, b)| a.abs_diff(*b) <= 1),
                "the sheet stays within one gray level"
            );
            let red = |p: &[u8]| p[0] > 150 && p[1] < 80 && p[2] < 80;
            let is_red = |row: &Vec<u8>| row.chunks(3).rposition(red);
            let ends: Vec<usize> = all[..above].iter().filter_map(is_red).collect();
            let end = *ends.iter().max().expect("letters") as f64 / f64::from(both.pixels[0]);
            // All of the words are there, and none runs over the edge.
            let whole = if with_part { 0.7..0.98 } else { 0.1..0.4 };
            assert!(whole.contains(&end), "{end}");
        }
    }
}
