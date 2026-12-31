//! Which way round the rows of a picture stand. 60 on its head is a clean 09, so each row is read both ways, and those that can be
//! read only one way say how the sheet lies.
//! Provenance: original code; that the way needs a proof is docs/decisions/5-scans.md, of this repository.

use super::crowd::Load;
use super::signs::{DOWN, HEAD, LEVEL, Sheet, UP, Way};
use super::text::{Reader, Said};
use super::words::Word;
use crate::Refusal;

/// The worst sign of a row that can be read is at least so sure, and that of one that cannot is less sure than the second.
pub(super) const GOOD: f32 = 0.9;
pub(super) const BAD: f32 = 0.6;
/// Signs: with fewer of them a sheet does not say that it is turned.
const FEW: usize = 3;
/// Letters of words: with fewer, a sheet whose words stand on their side does not lie on its side.
const WORDS: usize = 8;

type Seen = Option<(Said, f32)>;

/// 09 and 06 are no numbers that stand on a drawing, but 60 and 90 on their head.
fn is_number_on_its_head(text: &str) -> bool {
    let mut all = text.chars();
    all.next() == Some('0') && text.len() > 1 && all.all(|c| c.is_ascii_digit())
}

/// How sure a row is that is read from one side.
pub(super) fn sure(seen: &Seen) -> f32 {
    match seen {
        Some((said, _)) if is_number_on_its_head(&said.text) => 0.0,
        Some((_, sure)) => *sure,
        None => 0.0,
    }
}

/// How many signs say that a row stands the first way, and how many the second.
fn proofs<'a>(both: impl Iterator<Item = &'a [Seen; 2]>) -> [usize; 2] {
    let mut out = [0; 2];
    for pair in both {
        for (k, own) in pair.iter().enumerate() {
            if let Some((said, _)) = own
                && sure(own) > GOOD
                && sure(&pair[1 - k]) < BAD
            {
                out[k] += said.text.chars().count();
            }
        }
    }
    out
}

/// The letters of whole words among these rows.
fn letters<'a>(rows: impl Iterator<Item = &'a Seen>) -> usize {
    let said = rows.flatten().filter(|s| s.1 > BAD).map(|s| &s.0.text);
    let count = said.map(|t| t.chars().filter(|c| c.is_alphabetic()).count());
    count.filter(|n| *n >= FEW).sum()
}

struct Row {
    /// As it stands, and on its head.
    level: [Seen; 2],
    /// Read from below, and from above.
    side: [Seen; 2],
}

/// Of a row on its side: from below, but for one that can be read only from above.
fn on_side([below, above]: [Seen; 2], proofs: [usize; 2]) -> Seen {
    let (first, second) = (sure(&below), sure(&above));
    let from_above = proofs[1] > proofs[0];
    let twice = first > GOOD && second > GOOD;
    let differ = twice && below.as_ref().map(|s| &s.0.text) != above.as_ref().map(|s| &s.0.text);
    let take_above = if twice { from_above } else { second > first };
    let mut own = if take_above { above } else { below };
    // Where rows of both ways stand on the sheet, 66 can be 99.
    if differ
        && proofs[0].min(proofs[1]) > 0
        && let Some((said, _)) = &mut own
    {
        said.doubt(true);
    }
    own
}

impl Reader {
    /// What each row says. An error: the sheet does not lie as it is read, or so much of it is no letter that the picture takes too long.
    pub fn rows(
        &self,
        sheet: &Sheet,
        words: &[Word],
        cap: f64,
        load: &mut Load,
    ) -> Result<Vec<Option<Said>>, Refusal> {
        let read = |word: &Word| {
            // Of a few pieces the shape does not say which way they stand, as two digits that touch are wide.
            let few = word.items.len() <= FEW;
            let of = |ways: [Way; 2], look: bool| {
                ways.map(|way| look.then(|| self.read_as(sheet, word, way, cap)).flatten())
            };
            Row {
                level: of([LEVEL, HEAD], few || !word.up),
                side: of([UP, DOWN], few || word.up),
            }
        };
        let mut rows: Vec<Row> = Vec::new();
        for word in words {
            let row = read(word);
            let is_letter = |id: &u16| {
                let all = row.level.iter().chain(&row.side).flatten();
                all.into_iter().any(|(said, _)| said.ids.contains(id))
            };
            let ids = word.items.iter().map(|p| p.id);
            load.lines_after_all(ids.filter(|id| !is_letter(id)));
            if load.is_too_much() {
                return Err(Refusal::TooMuch);
            }
            rows.push(row);
        }
        let level = proofs(rows.iter().map(|r| &r.level));
        let side = proofs(rows.iter().map(|r| &r.side));
        let [lying, plain] = [
            letters(rows.iter().flat_map(|r| &r.side)),
            letters(rows.iter().map(|r| &r.level[0])),
        ];
        if (level[1] > level[0] && level[1] >= FEW) || (lying >= WORDS && lying > 2 * plain) {
            return Err(Refusal::Turned);
        }
        let one = |row: Row| {
            let [level, _] = row.level;
            match (level, on_side(row.side, side)) {
                (Some(l), Some(u)) => Some(if l.1 > 0.8 || l.1 >= u.1 { l.0 } else { u.0 }),
                (l, u) => l.or(u).map(|o| o.0),
            }
        };
        Ok(rows.into_iter().map(one).collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn seen(text: &str, sure: f32) -> Seen {
        let said = Said {
            text: text.into(),
            unsure: Vec::new(),
            way: UP,
            at: [0.0; 2],
            long: 10.0,
            cap: 10.0,
            ids: Vec::new(),
            ends: Vec::new(),
        };
        Some((said, sure))
    }

    fn text(seen: &Seen) -> &str {
        seen.as_ref().map_or("", |s| &s.0.text)
    }

    #[test]
    fn a_number_that_reads_one_way_only_says_how_it_stands() {
        assert_eq!(
            text(&on_side([seen("09", 1.0), seen("60", 1.0)], [5, 0])),
            "60"
        );
        assert_eq!(
            text(&on_side([seen("35", 1.0), seen("?E", 0.2)], [0, 5])),
            "35"
        );
        let rows = [
            [seen("35", 1.0), seen("S?", 0.3)],
            [seen("0?", 0.4), seen("20", 1.0)],
            [seen("88", 1.0), seen("88", 1.0)],
        ];
        assert_eq!(proofs(rows.iter()), [2, 2]);
    }

    #[test]
    fn a_number_that_reads_both_ways_goes_with_the_others_and_asks_when_they_differ() {
        let both = || [seen("66", 1.0), seen("99", 1.0)];
        for (proofs, wanted, asks) in [
            ([4, 0], "66", false),
            ([0, 4], "99", false),
            ([4, 2], "66", true),
        ] {
            let own = on_side(both(), proofs);
            assert_eq!(text(&own), wanted);
            assert_eq!(own.is_some_and(|s| !s.0.unsure.is_empty()), asks);
        }
    }
}
