//! A small TrueType font that a test makes itself, and its objects in a PDF that does not say what its letters mean.
//! Provenance: original code after the OpenType specification (<https://learn.microsoft.com/typography/opentype/spec/>).

use super::stream;
use std::f64::consts::TAU;

type Corners = Vec<(i16, i16)>;

/// Of 1000 units: what the font paints for one letter, straight pieces only.
pub type Shape = Vec<Corners>;

/// Which table of letters the font has.
#[derive(Clone, Copy)]
pub enum Table {
    Unicode,
    /// The codes are none of letters. They are this much higher, 0xf000 in most fonts.
    Symbols(i32),
    None,
}

/// A box, for a letter whose form does not matter.
pub fn plain() -> Shape {
    vec![vec![(100, 0), (100, 700), (500, 700), (500, 0)]]
}

pub fn counterbore() -> Shape {
    let sides = [
        (0, 700),
        (80, 700),
        (80, 80),
        (1320, 80),
        (1320, 700),
        (1400, 700),
    ];
    vec![
        [(0, 0)]
            .into_iter()
            .chain(sides)
            .chain([(1400, 0)])
            .collect(),
    ]
}

pub fn countersink() -> Shape {
    vec![vec![
        (700, 0),
        (0, 640),
        (60, 700),
        (700, 110),
        (1340, 700),
        (1400, 640),
    ]]
}

pub fn depth() -> Shape {
    let right = [
        (700, 700),
        (700, 620),
        (390, 620),
        (390, 200),
        (560, 420),
        (630, 370),
    ];
    let left = [
        (70, 370),
        (140, 420),
        (310, 200),
        (310, 620),
        (0, 620),
        (0, 700),
    ];
    vec![right.into_iter().chain([(350, 0)]).chain(left).collect()]
}

pub fn diameter() -> Shape {
    round_of(36)
}

/// Ø, its round with so many corners outside, and as many inside.
pub fn round_of(corners: i32) -> Shape {
    let round = |radius: f64, way: f64| {
        let at = |i| f64::from(i) * way * TAU / f64::from(corners);
        let point = |a: f64| (400.0 + radius * a.cos(), 350.0 + radius * a.sin());
        (0..corners)
            .map(|i| point(at(i)))
            .map(|p| (p.0 as i16, p.1 as i16))
            .collect()
    };
    let line = vec![(110, -80), (40, -40), (690, 780), (760, 740)];
    vec![round(350.0, -1.0), round(280.0, 1.0), line]
}

fn words(all: &[i32]) -> Vec<u8> {
    all.iter().flat_map(|n| (*n as u16).to_be_bytes()).collect()
}

/// One segment for each letter.
fn cmap(letters: &[(char, Shape)], table: Table) -> Vec<u8> {
    let (kind, add) = match table {
        Table::Symbols(add) => (0, add),
        _ => (1, 0),
    };
    let mut pairs: Vec<(i32, i32)> = (letters.iter().enumerate())
        .map(|(i, (c, _))| (*c as i32 + add, i as i32 + 1))
        .collect();
    pairs.sort();
    let mut codes: Vec<i32> = pairs.iter().map(|p| p.0).collect();
    let mut deltas: Vec<i32> = pairs.iter().map(|p| p.1 - p.0).collect();
    codes.push(0xffff);
    deltas.push(1);
    let n = codes.len() as i32;
    let head = [0, 1, 3, kind, 0, 12, 4, 16 + 8 * n, 0, 2 * n, 0, 0, 0];
    let ranges = vec![0; codes.len()];
    [&head[..], &codes, &[0], &codes, &deltas, &ranges]
        .map(words)
        .concat()
}

/// The shapes have the numbers 1, 2, 3 ... in this order.
pub fn font(letters: &[(char, Shape)], table: Table) -> Vec<u8> {
    let (mut glyf, mut loca) = (Vec::new(), vec![0u32, 0]);
    for (_, shape) in letters {
        let all: Corners = shape.concat();
        let range = |of: fn(&(i16, i16)) -> i16| {
            let each = || all.iter().map(of).map(i32::from);
            (each().min().unwrap(), each().max().unwrap())
        };
        let ((x0, x1), (y0, y1)) = (range(|p| p.0), range(|p| p.1));
        glyf.extend(words(&[shape.len() as i32, x0, y0, x1, y1]));
        let mut end = -1;
        for corners in shape {
            end += corners.len() as i32;
            glyf.extend(words(&[end]));
        }
        glyf.extend(words(&[0]));
        glyf.extend(vec![1u8; all.len()]);
        for of in [|p: &(i16, i16)| p.0, |p: &(i16, i16)| p.1] {
            let mut last = 0;
            for n in all.iter().map(of) {
                glyf.extend((n - last).to_be_bytes());
                last = n;
            }
        }
        glyf.resize(glyf.len().next_multiple_of(4), 0);
        loca.push(glyf.len() as u32);
    }
    let count = letters.len() as i32 + 1;
    let head = [
        1, 0, 1, 0, 0, 0, 0x5f0f, 0x3cf5, 0, 1000, 0, 0, 0, 0, 0, 0, 0, 0, 0, -200, 1500, 900, 0,
        8, 2, 1, 0,
    ];
    let mut hhea = vec![1, 0, 900, -200, 0, 1500];
    hhea.extend([0; 11]);
    hhea.push(count);
    let mut maxp = vec![1, 0, count, 100, 4, 0, 0, 1];
    maxp.extend([0; 8]);
    let mut tables: Vec<(&[u8], Vec<u8>)> = vec![
        (b"glyf", glyf),
        (b"head", words(&head)),
        (b"hhea", words(&hhea)),
        (b"hmtx", words(&[600, 0].repeat(count as usize))),
        (b"loca", loca.iter().flat_map(|n| n.to_be_bytes()).collect()),
        (b"maxp", words(&maxp)),
    ];
    if !matches!(table, Table::None) {
        tables.insert(0, (b"cmap", cmap(letters, table)));
    }
    let mut out = words(&[1, 0, tables.len() as i32, 0, 0, 0]);
    let mut at = 12 + 16 * tables.len();
    for (name, data) in &tables {
        out.extend(*name);
        out.extend(
            [0, at as u32, data.len() as u32]
                .iter()
                .flat_map(|n| n.to_be_bytes()),
        );
        at += data.len().next_multiple_of(4);
    }
    for (_, data) in tables {
        out.extend(&data);
        out.resize(out.len().next_multiple_of(4), 0);
    }
    out
}

/// Its objects in a PDF, the first with the number `first`. They do not say what a letter means.
pub fn objects(first: usize, font: &[u8]) -> Vec<String> {
    let hex: String = font.iter().map(|b| format!("{b:02x}")).collect();
    let [below, about, file] = [1, 2, 3].map(|n| first + n);
    vec![
        format!(
            "<< /Type /Font /Subtype /Type0 /BaseFont /Made /Encoding /Identity-H /DescendantFonts [{below} 0 R] >>"
        ),
        format!(
            "<< /Type /Font /Subtype /CIDFontType2 /BaseFont /Made /CIDToGIDMap /Identity /DW 600 /CIDSystemInfo << /Registry (Adobe) /Ordering (Identity) /Supplement 0 >> /FontDescriptor {about} 0 R >>"
        ),
        format!(
            "<< /Type /FontDescriptor /FontName /Made /Flags 4 /FontBBox [0 -200 1500 900] /ItalicAngle 0 /Ascent 900 /Descent -200 /CapHeight 700 /StemV 80 /FontFile2 {file} 0 R >>"
        ),
        stream("/Filter /ASCIIHexDecode", &(hex + ">")),
    ]
}
