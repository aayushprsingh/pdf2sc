//! How long packed data are when they are unpacked, found out without keeping them in memory: hayro unpacks a part to its
//! end, however long that is.
//! Provenance: original code after ISO 32000-1, 7.4 (the filters), and RFC 1950 and 1951.

use flate2::{Decompress, FlushDecompress, Status};
use hayro_interpret::hayro_syntax::Filter;
use std::borrow::Cow;

/// No part of a file may be longer than this: a large sheet in color at 300 dots to the inch is about 210 MB.
pub const MOST_UNPACKED: usize = 256 << 20;
const WINDOW: usize = 32 << 10;

/// All groups of objects of a file together. hayro keeps them unpacked as long as the file is open, and SolidCraft gives the plugin
/// 128 MiB: beside the picture of a large sheet with many lines 12 were measured to fit, and 16 not.
pub const MOST_GROUPED: usize = 12 << 20;

/// All parts of a file together, and what their filters read and give on the way: eight parts as long as the longest.
pub const MOST_WORK: usize = 8 * MOST_UNPACKED;

/// What it costs to begin a filter, as so many bytes: its tables are made anew for each part.
pub const START: usize = 16 << 10;

/// A file needs two or three filters for a part. Each one costs time, also when little comes out.
const MOST_FILTERS: usize = 8;

/// Why nobody unpacks it.
#[derive(Debug, PartialEq)]
pub enum Unmeasured {
    TooLong,
    /// Nobody can say before how long it becomes.
    Unclear,
    /// The file is damaged, so that its parts are not found in one go.
    Damaged,
}
use Unmeasured::{TooLong, Unclear};

fn within(long: usize, room: usize) -> Result<usize, Unmeasured> {
    if long <= room { Ok(long) } else { Err(TooLong) }
}

/// What a filter, or a row of them, makes of its data.
#[derive(Debug, PartialEq)]
pub struct Measured {
    pub long: usize,
    /// How much of the data was read.
    pub read: usize,
    /// All that was read and given, by each filter.
    pub work: usize,
    /// It came to the end that the data name. Else they are damaged or cut off.
    pub whole: bool,
}

impl Measured {
    fn new(long: usize, read: usize, whole: bool) -> Self {
        Self {
            long,
            read,
            work: long.saturating_add(read),
            whole,
        }
    }
}

/// How long `data` becomes behind this row of filters. With each filter stands whether a predictor changes what it unpacked:
/// the next one gets other data then. All of them together may read and give `most`.
pub fn through(
    data: &[u8],
    row: &[(Filter, bool)],
    room: usize,
    most: usize,
) -> Result<Measured, Unmeasured> {
    if row.len() > MOST_FILTERS {
        return Err(Unclear);
    }
    let grows = |(f, _): &(Filter, bool)| {
        matches!(
            f,
            Filter::FlateDecode | Filter::LzwDecode | Filter::RunLengthDecode
        )
    };
    // The others make it shorter, or they are for pictures.
    let Some(last) = row.iter().rposition(grows) else {
        return Ok(Measured::new(within(data.len(), room)?, 0, true));
    };
    let mut data = Cow::Borrowed(data);
    let (mut first, mut work, mut whole) = (None, START, true);
    let until = |data: &[u8], kept: &[u8], end: u8| {
        let at = data.iter().position(|b| *b == end);
        Measured::new(kept.len(), at.unwrap_or(data.len()), at.is_some())
    };
    for filter in &row[..last] {
        let (kept, one) = match filter {
            (Filter::AsciiHexDecode, _) => {
                let kept = hex(&data);
                let one = until(&data, &kept, b'>');
                (kept, one)
            }
            (Filter::Ascii85Decode, _) => {
                let kept = ascii_85(&data);
                let one = until(&data, &kept, b'~');
                (kept, one)
            }
            (Filter::FlateDecode, false) => {
                let mut kept = Vec::new();
                let one = inflate(&data, room, |part| kept.extend_from_slice(part))?;
                (kept, one)
            }
            (Filter::Crypt, _) => continue,
            _ => return Err(Unclear),
        };
        first.get_or_insert(one.read);
        work = within(work.saturating_add(START + one.work), most)?;
        whole &= one.whole;
        data = Cow::Owned(kept);
    }
    let end = match row[last].0 {
        Filter::FlateDecode => inflate(&data, room, |_| ())?,
        Filter::RunLengthDecode => run_length(&data, room)?,
        // Which of the two ways it is stands in the parameters. The longer one is right for sure.
        _ => {
            let [a, b] = [lzw(&data, room, true)?, lzw(&data, room, false)?];
            Measured {
                long: a.long.max(b.long),
                read: a.read.max(b.read),
                work: a.work + b.work,
                whole: a.whole || b.whole,
            }
        }
    };
    Ok(Measured {
        long: end.long,
        read: first.unwrap_or(end.read),
        work: within(work.saturating_add(end.work), most)?,
        whole: whole && end.whole,
    })
}

/// What is damaged ends where the damage is.
pub fn inflate(
    data: &[u8],
    room: usize,
    mut each: impl FnMut(&[u8]),
) -> Result<Measured, Unmeasured> {
    let body = match data {
        [a, b, body @ ..]
            if a & 15 == 8 && u16::from_be_bytes([*a, *b]) % 31 == 0 && b & 0x20 == 0 =>
        {
            body
        }
        _ => data,
    };
    // hayro lets damaged data look back to before its start, as if zeros stood there. A block of zeros that is not packed
    // does the same here.
    let mut zeros = vec![0; 5 + WINDOW];
    zeros[..5].copy_from_slice(&[0, 0x00, 0x80, 0xff, 0x7f]);
    let mut unpacked = Decompress::new(false);
    let mut part = vec![0; WINDOW];
    let (mut given, mut read, mut whole) = (0, 0, false);
    'all: for (from, input) in [&zeros[..], body].into_iter().enumerate() {
        let mut at = 0;
        loop {
            let before = (unpacked.total_in(), unpacked.total_out());
            let status = unpacked.decompress(&input[at..], &mut part, FlushDecompress::None);
            let step = |now: u64, before: u64| usize::try_from(now - before).map_err(|_| TooLong);
            let taken = step(unpacked.total_in(), before.0)?;
            let n = step(unpacked.total_out(), before.1)?;
            at += taken;
            if from == 1 {
                read = at;
            }
            // The zeros come out first.
            let skip = WINDOW.saturating_sub(given).min(n);
            given = within(given + n, room.saturating_add(WINDOW))?;
            if skip < n {
                each(&part[skip..n]);
            }
            match status {
                Ok(Status::StreamEnd) => {
                    whole = true;
                    break 'all;
                }
                Err(_) => break 'all,
                Ok(_) if taken == 0 && n == 0 => break,
                Ok(_) => {}
            }
        }
    }
    Ok(Measured::new(given.saturating_sub(WINDOW), read, whole))
}

fn run_length(data: &[u8], room: usize) -> Result<Measured, Unmeasured> {
    let (mut at, mut long) = (0, 0);
    while let Some(n) = data.get(at).map(|b| usize::from(*b)).filter(|n| *n != 128) {
        let (read, more) = if n < 128 {
            (n + 2, n + 1)
        } else {
            (2, 257 - n)
        };
        at += read;
        long = within(long + more, room)?;
    }
    Ok(Measured::new(long, at.min(data.len()), at < data.len()))
}

/// Only the length of each entry of the table is kept, not its bytes.
fn lzw(data: &[u8], room: usize, early: bool) -> Result<Measured, Unmeasured> {
    const CLEAR: usize = 256;
    const END: usize = 257;
    const FRESH: usize = 258;
    let mut table = vec![1; CLEAR];
    table.extend([0, 0]);
    let (mut before, mut long) = (None, 0);
    let (mut bits, mut have) = (0_usize, 0);
    let (mut read, mut whole) = (0, false);
    for byte in data {
        read += 1;
        bits = (bits << 8 | usize::from(*byte)) & 0xf_ffff;
        have += 8;
        let wide = match table.len() + usize::from(early) {
            2048.. => 12,
            1024.. => 11,
            512.. => 10,
            _ => 9,
        };
        if have < wide {
            continue;
        }
        have -= wide;
        let code = bits >> have & ((1 << wide) - 1);
        match code {
            CLEAR => {
                table.truncate(FRESH);
                before = None;
                continue;
            }
            END => {
                whole = true;
                break;
            }
            _ => {}
        }
        if let Some(before) = before
            && table.len() < 4096
        {
            table.push(table[before] + 1);
        }
        let Some(entry) = table.get(code) else {
            break;
        };
        long = within(long + entry, room)?;
        before = Some(code);
    }
    Ok(Measured::new(long, read, whole))
}

fn hex(data: &[u8]) -> Vec<u8> {
    let digits: Vec<u8> = data
        .iter()
        .take_while(|b| **b != b'>')
        .filter_map(|b| {
            char::from(*b)
                .to_digit(16)
                .and_then(|d| u8::try_from(d).ok())
        })
        .collect();
    digits
        .chunks(2)
        .map(|two| two[0] << 4 | two.get(1).copied().unwrap_or(0))
        .collect()
}

fn ascii_85(data: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(data.len());
    let mut group = Vec::with_capacity(5);
    let mut put = |group: &mut Vec<u8>| {
        let long = group.len().saturating_sub(1);
        group.resize(5, 84);
        let value = group
            .iter()
            .fold(0_u32, |n, d| n.wrapping_mul(85).wrapping_add(u32::from(*d)));
        out.extend_from_slice(&value.to_be_bytes()[..long]);
        group.clear();
    };
    for byte in data {
        match byte {
            b'!'..=b'u' => group.push(byte - b'!'),
            b'z' => {
                put(&mut group);
                group.resize(5, 0);
            }
            b'~' => break,
            _ => {}
        }
        if group.len() == 5 {
            put(&mut group);
        }
    }
    put(&mut group);
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use flate2::{Compression, write::DeflateEncoder, write::ZlibEncoder};
    use std::io::Write;

    #[test]
    fn deflate_with_and_without_its_head() {
        let plain = [7; 100_000];
        let mut packed = ZlibEncoder::new(Vec::new(), Compression::default());
        packed.write_all(&plain).expect("packed");
        let packed = packed.finish().expect("packed");
        let mut kept = Vec::new();
        let found = inflate(&packed, 100_000, |p| kept.extend_from_slice(p));
        // The check sum of four bytes is not read.
        assert_eq!(found, Ok(Measured::new(100_000, packed.len() - 6, true)));
        assert_eq!(kept, plain);
        assert_eq!(inflate(&packed, 99_999, |_| ()), Err(TooLong));
        let mut bare = DeflateEncoder::new(Vec::new(), Compression::default());
        bare.write_all(&plain).expect("packed");
        let bare = bare.finish().expect("packed");
        let long = |data: &[u8]| inflate(data, 100_000, |_| ()).map(|f| (f.long, f.whole));
        assert_eq!(long(&bare), Ok((100_000, true)));
        assert_eq!(long(b"\xff no data"), Ok((0, false)));
        // Cut off, it gives what it has.
        let cut = long(&bare[..bare.len() - 1]).expect("short");
        assert!(cut.0 <= 100_000 && !cut.1, "{cut:?}");
    }

    /// The third filter is one that nobody measures, but the first two can be too much before.
    #[test]
    fn a_row_of_filters_ends_where_the_work_does() {
        let row = [
            (Filter::AsciiHexDecode, false),
            (Filter::AsciiHexDecode, false),
            (Filter::DctDecode, false),
            (Filter::FlateDecode, false),
        ];
        // 8 digits and 4 bytes, then 4 and 2. The start of the third one counts with that of the second.
        let work = |most| through(b"32303230>", &row, 100, 3 * START + most);
        assert_eq!(work(17), Err(TooLong));
        assert_eq!(work(18), Err(Unclear));
    }

    /// The first example is that of ISO 32000-1, 7.4.4.2.
    #[test]
    fn the_other_filters() {
        let packed = [0x80, 0x0b, 0x60, 0x50, 0x22, 0x0c, 0x0c, 0x85, 0x01];
        assert_eq!(lzw(&packed, 10, true), Ok(Measured::new(10, 9, true)));
        assert!(!lzw(&packed[..8], 10, true).expect("short").whole);
        assert_eq!(lzw(&packed, 9, true), Err(TooLong));
        let runs = [4, 1, 2, 3, 4, 5, 253, 3, 128];
        assert_eq!(run_length(&runs, 9), Ok(Measured::new(9, 8, true)));
        assert!(!run_length(&runs[..8], 9).expect("short").whole);
        assert_eq!(run_length(&[129, 3, 129, 4, 128], 255), Err(TooLong));
        assert_eq!(hex(b"AF3 E2 91>"), [0xaf, 0x3e, 0x29, 0x10]);
        assert_eq!(ascii_85(b"87cURD]i,\"Ebo80~>"), b"Hello World!");
        assert_eq!(ascii_85(b"z87~>"), b"\0\0\0\0H");
    }
}
