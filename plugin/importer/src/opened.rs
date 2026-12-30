//! What a person opens: a PDF, of which the first page is read, or a picture. After that both are the same to the importer.
//! Provenance: original code.

use pdf2sc_reader::picture::Painted;
use pdf2sc_reader::scan::{Format, Shot, format_of};
use pdf2sc_reader::{Drawing, Page, Refusal};

pub struct Seen {
    pub page: Page,
    pub painted: Option<Painted>,
    pub pages: usize,
    /// As docs/format.md names it.
    pub kind: &'static str,
}

/// The ends of names of picture files that SolidCraft hands over (plugin.json).
const PICTURES: [&str; 4] = [".png", ".jpg", ".jpeg", ".webp"];

fn is_named_as_picture(name: &str) -> bool {
    let name = name.to_lowercase();
    PICTURES.iter().any(|end| name.ends_with(end))
}

/// What a file is stands in its first bytes. Only when they say nothing its name tells which sentence helps.
pub fn seen(bytes: Vec<u8>, name: &str) -> Result<Seen, Refusal> {
    if let Some(format) = format_of(&bytes) {
        let shot = Shot::open(&bytes)?;
        drop(bytes);
        let page = shot.read()?;
        return Ok(Seen {
            painted: shot.paint(),
            page,
            pages: 1,
            kind: match format {
                Format::Png => "png",
                Format::Jpeg => "jpeg",
                Format::Webp => "webp",
            },
        });
    }
    if is_named_as_picture(name) {
        return Err(Refusal::BadPicture);
    }
    let drawing = Drawing::open(bytes)?;
    let (page, turn) = drawing.read_upright(0)?;
    Ok(Seen {
        painted: drawing.paint_turned(0, turn)?,
        page,
        pages: drawing.pages(),
        kind: "pdf",
    })
}
