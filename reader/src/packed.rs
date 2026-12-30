//! Which parts of a file are packed, and by which filters, so that each one is measured (`unpack`) before hayro unpacks it.
//! Provenance: original code after ISO 32000-1, 7.3.8 and 7.4, on the public interface of hayro-syntax (MIT or
//! Apache-2.0).

use crate::unpack::Unmeasured::{self, Damaged, TooLong, Unclear};
use crate::unpack::{MOST_GROUPED, MOST_UNPACKED, MOST_WORK, Measured, through};
use hayro_interpret::hayro_syntax::Filter;
use hayro_interpret::hayro_syntax::object::dict::keys::{
    DECODE_PARMS, DP, F, FILTER, FIRST, LENGTH, OBJ_STM, PREDICTOR, TYPE,
};
use hayro_interpret::hayro_syntax::object::{
    Array, Dict, FromBytes, MaybeRef, Name, Object, Stream,
};
use std::collections::BTreeSet;

/// Its name in a file, as hayro knows it. One that hayro does not know is passed over.
fn filter(name: &Name<'_>) -> Option<Filter> {
    Some(match name.as_ref() {
        b"ASCIIHexDecode" | b"AHx" => Filter::AsciiHexDecode,
        b"ASCII85Decode" | b"A85" => Filter::Ascii85Decode,
        b"LZWDecode" | b"LZW" => Filter::LzwDecode,
        b"FlateDecode" | b"Fl" => Filter::FlateDecode,
        b"RunLengthDecode" | b"RL" => Filter::RunLengthDecode,
        b"CCITTFaxDecode" | b"CCF" => Filter::CcittFaxDecode,
        b"JBIG2Decode" => Filter::Jbig2Decode,
        b"DCTDecode" | b"DCT" => Filter::DctDecode,
        b"JPXDecode" => Filter::JpxDecode,
        b"Crypt" => Filter::Crypt,
        _ => return None,
    })
}

/// Has the filter at place `i` a predictor? Also when nobody can say.
fn is_changed(dict: &Dict<'_>, i: usize) -> bool {
    [DP, DECODE_PARMS].iter().any(|key| {
        let given = match dict.get_raw::<Object<'_>>(key) {
            Some(MaybeRef::NotRef(Object::Array(all))) => all.raw_iter().nth(i),
            Some(MaybeRef::Ref(_)) => return true,
            _ => None,
        };
        match given {
            Some(MaybeRef::NotRef(Object::Dict(of))) => {
                of.contains_key(PREDICTOR) && of.get::<u32>(PREDICTOR) != Some(1)
            }
            Some(MaybeRef::Ref(_)) => true,
            _ => false,
        }
    })
}

/// The filters of a part in their order, each with whether it has a predictor. hayro looks at the entries in this order too: when
/// it does not know the filter that one of them names, it goes on to the next.
fn row(dict: &Dict<'_>) -> Vec<(Filter, bool)> {
    let keys = [F, FILTER];
    let name = keys.iter().find_map(|k| dict.get::<Name<'_>>(k));
    if let Some(one) = name.and_then(|name| filter(&name)) {
        return vec![(one, false)];
    }
    let Some(all) = keys.iter().find_map(|k| dict.get::<Array<'_>>(k)) else {
        return Vec::new();
    };
    all.iter::<Name<'_>>()
        .enumerate()
        .filter_map(|(i, name)| Some((filter(&name)?, is_changed(dict, i))))
        .collect()
}

/// Does the part hold a group of other objects? Such a part has to say where the first one begins.
pub fn is_group(dict: &Dict<'_>) -> bool {
    dict.contains_key(FIRST) || dict.get::<Name<'_>>(TYPE).as_deref() == Some(OBJ_STM)
}

/// What becomes of the packed data of a stream, if that is not longer than `room`.
pub fn measure(stream: &Stream<'_>, room: usize) -> Result<Measured, Unmeasured> {
    let row = row(stream.dict());
    // hayro has the last word on which filters these are.
    if row.iter().map(|(f, _)| *f).ne(stream.filters()) {
        return Err(Unclear);
    }
    through(&stream.raw_data(), &row, room, MOST_WORK)
}

/// Does the entry stand in an object of its own, or a piece of it?
fn is_elsewhere(dict: &Dict<'_>, key: &[u8]) -> bool {
    match dict.get_raw::<Object<'_>>(key) {
        Some(MaybeRef::Ref(_)) => true,
        Some(MaybeRef::NotRef(Object::Array(all))) => {
            all.raw_iter().any(|one| matches!(one, MaybeRef::Ref(_)))
        }
        _ => false,
    }
}

fn is_blank(b: u8) -> bool {
    matches!(b, 0 | b'\t' | b'\n' | 0x0c | b'\r' | b' ')
}

/// Where the next thing stands that is no blank and no comment.
fn next(file: &[u8], mut at: usize) -> usize {
    while let Some(b) = file.get(at) {
        if *b == b'%' {
            let line = file[at..].iter().position(|b| matches!(b, b'\n' | b'\r'));
            at = line.map_or(file.len(), |n| at + n);
        } else if is_blank(*b) {
            at += 1;
        } else {
            break;
        }
    }
    at
}

/// Where the data begin, when the word `stream` stands at `at`.
fn data_at(file: &[u8], at: usize) -> Option<usize> {
    let rest = file.get(at..)?.strip_prefix(b"stream")?;
    let blanks = rest.iter().take_while(|b| matches!(b, b' ' | b'\t'));
    let rest = &rest[blanks.count()..];
    let data = rest
        .strip_prefix(b"\r\n")
        .or_else(|| rest.strip_prefix(b"\n"))
        .or_else(|| rest.strip_prefix(b"\r"))?;
    Some(file.len() - data.len())
}

/// How many bytes the data at the beginning of `rest` have, as hayro finds it: `/Length`, when the part ends there, else up
/// to the first `endstream`. Without that word it is no part. Behind it: how many bytes were looked at to find that out.
fn long(rest: &[u8], dict: &Dict<'_>) -> (Option<usize>, usize) {
    const END: &[u8] = b"endstream";
    let said = dict
        .get::<u32>(LENGTH)
        .and_then(|n| usize::try_from(n).ok());
    let mut looked = 0;
    if let Some(n) = said
        && let Some(after) = rest.get(n..)
    {
        looked = after.iter().take_while(|b| is_blank(**b)).count();
        if after[looked..].starts_with(END) {
            return (said, looked);
        }
    }
    let found = rest.windows(END.len()).position(|w| w == END);
    (found, looked + found.unwrap_or(rest.len()))
}

/// Each place where `word` stands.
fn places<'a>(file: &'a [u8], word: &'a [u8]) -> impl Iterator<Item = usize> + 'a {
    file.windows(word.len())
        .enumerate()
        .filter(move |(_, w)| *w == word)
        .map(|(at, _)| at)
}

/// The budget for the whole file.
struct Left {
    /// Each byte is read about once. More than that is a damaged file: its parts stand inside of each other, or what looks
    /// like the beginning of one is none.
    bytes: usize,
    work: usize,
    /// For what the groups of objects hold.
    grouped: usize,
}

impl Left {
    fn take(&mut self, read: usize) -> Result<(), Unmeasured> {
        self.bytes = self.bytes.checked_sub(read).ok_or(Damaged)?;
        Ok(())
    }

    /// The dictionary that begins at `at`, when a part stands behind it, and where the data of that begin.
    fn dictionary<'a>(
        &mut self,
        file: &'a [u8],
        at: usize,
    ) -> Result<Option<(Dict<'a>, usize)>, Unmeasured> {
        let Some(dict) = Dict::from_bytes(&file[at..]) else {
            self.take(file.len() - at)?;
            return Ok(None);
        };
        let after = next(file, at + dict.data().len());
        self.take(after - at)?;
        Ok(data_at(file, after).map(|data| (dict, data)))
    }

    /// Measures the part whose data begin at `data`.
    fn part(&mut self, file: &[u8], dict: &Dict<'_>, data: usize) -> Result<(), Unmeasured> {
        // hayro looks these up in other objects, and which ones these are is known only when the file is open.
        if is_elsewhere(dict, F) || is_elsewhere(dict, FILTER) {
            return Err(Unclear);
        }
        let rest = &file[data..];
        let part = if is_elsewhere(dict, LENGTH) {
            rest
        } else {
            let (long, looked) = long(rest, dict);
            self.take(looked)?;
            let Some(long) = long else {
                return Ok(());
            };
            &rest[..long]
        };
        let group = is_group(dict);
        let room = if group { self.grouped } else { MOST_UNPACKED };
        let found = through(part, &row(dict), room, self.work)?;
        self.grouped -= if group { found.long } else { 0 };
        self.work = self.work.checked_sub(found.work).ok_or(TooLong)?;
        let read = if part.len() < rest.len() {
            part.len()
        } else {
            found.read
        };
        self.take(read)
    }
}

/// Measures all parts of a file before anything else reads it: the table of the objects and whole groups of objects can be
/// packed too, and hayro unpacks them while it opens the file. Such a part need not say what it is, so none is left out.
pub fn check(file: &[u8]) -> Result<(), Unmeasured> {
    let mut left = Left {
        bytes: 2 * file.len() + (1 << 20),
        work: MOST_WORK,
        grouped: MOST_GROUPED,
    };
    // Where the data of the parts behind a number begin.
    let mut known = BTreeSet::new();
    for at in places(file, b"obj").filter(|at| !file[..*at].ends_with(b"end")) {
        let start = next(file, at + 3);
        left.take(start - at)?;
        if !file[start..].starts_with(b"<<") {
            continue;
        }
        if let Some((dict, data)) = left.dictionary(file, start)? {
            left.part(file, &dict, data)?;
            known.insert(data);
        }
    }
    // While hayro mends a damaged file, it takes a part without a number too. Such a file is rare, so only then each
    // dictionary is looked at.
    let mut loose = false;
    for at in places(file, b">>") {
        let after = next(file, at + 2);
        left.take(after - at - 2)?;
        loose |= data_at(file, after).is_some_and(|data| !known.contains(&data));
    }
    if loose {
        for at in places(file, b"<<") {
            if let Some((dict, data)) = left.dictionary(file, at)?
                && !known.contains(&data)
            {
                left.part(file, &dict, data)?;
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::unpack::START;

    /// The first filter gives little and the second one a lot: all of it counts for the whole file.
    #[test]
    fn what_each_filter_gives_counts() {
        // 300 bytes as three runs, written in hexadecimal digits.
        let part = b"<< /Filter [/AHx /RL] >>\nstream\n9d209d209d2080>\nendstream";
        let check = |work| {
            let work = 2 * START + work;
            let mut left = Left {
                bytes: 1000,
                work,
                grouped: 0,
            };
            let (dict, data) = left.dictionary(part, 0)?.expect("a part");
            left.part(part, &dict, data).map(|()| left.work)
        };
        // 14 digits are read, 7 bytes come out, 6 of them are read, and 300 come out.
        assert_eq!(check(327), Ok(0));
        assert_eq!(check(326), Err(TooLong));
    }

    /// To begin a filter costs time too, so many small parts are work like a few long ones (#242).
    #[test]
    fn many_small_parts_are_work() {
        let one = b"<< /Filter /Fl >>\nstream\n\x03\x00\nendstream\n";
        let check = |parts: usize| {
            let mut left = Left {
                bytes: 1 << 30,
                work: 1 << 20,
                grouped: 0,
            };
            (0..parts).try_for_each(|_| {
                let (dict, data) = left.dictionary(one, 0)?.expect("a part");
                left.part(one, &dict, data)
            })
        };
        assert_eq!(check(10), Ok(()));
        assert_eq!(check(1000), Err(TooLong));
    }

    /// To look for the end of a part takes time too, also when its `/Length` is not used (#301).
    #[test]
    fn what_is_looked_at_for_the_end_counts() {
        let left = |entry: &str, data: &str| {
            let part = format!("<< {entry} >>\nstream\n{data}");
            let mut left = Left {
                bytes: 1000,
                work: 1000,
                grouped: 0,
            };
            let (dict, at) = left.dictionary(part.as_bytes(), 0)?.expect("a part");
            let before = left.bytes;
            left.part(part.as_bytes(), &dict, at)
                .map(|()| before - left.bytes)
        };
        // The data, and the blanks behind them.
        assert_eq!(left("/Length 4", "data   endstream"), Ok(4 + 3));
        // Blanks at a wrong place, then the search from the beginning, then the data.
        assert_eq!(left("/Length 1", "d  a endstream"), Ok(2 + 5 + 5));
        assert_eq!(left("/Length 99", "data endstream"), Ok(5 + 5));
        // No end, so no part.
        assert_eq!(left("/Length 1", "d  a"), Ok(2 + 4));
        let blanks = " ".repeat(990);
        assert_eq!(left("/Length 0", &(blanks + "d")), Err(Damaged));
    }

    /// Nothing is wrong with such a file: each byte of it is read once (#242).
    #[test]
    fn many_small_parts_are_no_damage() {
        let one = "1 0 obj<</Filter/Fl>>stream\n\x03\0\nendstream endobj\n";
        assert_eq!(super::check(one.repeat(40_000).as_bytes()), Ok(()));
    }
}
