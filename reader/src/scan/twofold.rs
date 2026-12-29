//! Sizes in two units, 40 [1.575in]. When a line or another text runs through the second one, the first one stands alone and is not
//! sure; when both are read and differ, it is not sure either.
//! Provenance: original code; the rule is that of point 1 in docs/decisions/163-pictures.md, of this repository.

use super::beside::on_row;
use super::grey::Piece;
use super::net::NONE;
use super::sheet::Doubtful;
use super::text::Said;
use std::collections::HashSet;

/// So many sizes that are read whole in both units show that the sheet has two.
const SHOWN: usize = 3;
/// Heights of a capital: so far the next sign of a row can be.
const GAP: f64 = 0.6;

/// The first size of a text with a second one in brackets, how many signs it has, and what stands behind the bracket.
fn parted(text: &str) -> Option<(usize, &str)> {
    // A bracket with a line through its end looks like an L.
    let at = text.char_indices().find(|(_, c)| "[L".contains(*c))?.0;
    let first = text[..at].trim_end();
    let is_size = first.chars().all(|c| "0123456789.,ØRX× ".contains(c));
    let (whole, more) = (
        first.ends_with(|c: char| c.is_ascii_digit()),
        &text[at + 1..],
    );
    (is_size && whole).then(|| (first.chars().count(), more))
}

/// "1.575in]": the number and how many millimeters its unit is.
fn second(more: &str) -> Option<(f64, f64)> {
    let inner = more.strip_suffix(']')?;
    let units = [("in", 25.4), ("\"", 25.4), ("mm", 1.0)];
    let (number, unit) = units
        .iter()
        .find_map(|(u, mm)| Some((inner.strip_suffix(u)?, *mm)))?;
    Some((number.trim_end().parse().ok()?, unit))
}

/// Half of the last digit that is written.
fn half_step(number: &str) -> f64 {
    let digits = number.split('.').nth(1).map_or(0, str::len);
    0.5 * 10_f64.powi(-(digits as i32))
}

/// Do both say the same length, as exactly as they are written?
fn agree(first: &str, more: &str) -> Option<bool> {
    let own = first.rsplit([' ', 'Ø', 'R', 'X', '×']).next()?;
    let value: f64 = own.parse().ok()?;
    let (other, unit) = second(more)?;
    let digits: String = more
        .chars()
        .take_while(|c| "0123456789.".contains(*c))
        .collect();
    // The first one is in the other unit of the two.
    let first_unit = if unit > 1.0 { 1.0 } else { 25.4 };
    let slip = half_step(own) * first_unit + half_step(&digits) * unit;
    Some((value * first_unit - other * unit).abs() <= 1.05 * slip)
}

/// What no sign explains right behind the closing bracket is an arrow or the end of a line.
fn without_tail(s: &mut Said) {
    let Some((whole, _)) = s.text.split_once(']') else {
        return;
    };
    let n = whole.chars().count() + 1;
    if s.text.chars().skip(n).all(|c| c == NONE || c == ' ') {
        s.cut(n);
    }
}

/// `taken`: the pieces of ink that are letters.
pub fn told(said: &mut [Said], list: &[Piece], taken: &mut HashSet<u16>) {
    let is_whole = |s: &&Said| parted(&s.text).is_some_and(|(_, m)| second(m).is_some());
    if said.iter().filter(is_whole).count() < SHOWN {
        return;
    }
    for s in said.iter_mut() {
        without_tail(s);
        let text = s.text.clone();
        let Some((n, more)) = parted(&text) else {
            continue;
        };
        let first: String = text.chars().take(n).collect();
        match agree(&first, more) {
            Some(true) => {}
            Some(false) => s.doubt_at(n - 1),
            None => {
                s.cut(n);
                s.doubt_at(n - 1);
                rest_of(s, list, taken);
            }
        }
    }
}

/// The pieces that go on behind a row that was cut are letters that touch something, and no lines of the part.
fn rest_of(s: &Said, list: &[Piece], taken: &mut HashSet<u16>) {
    let mut end = s.long / s.cap;
    let mut near: Vec<([f64; 2], u16)> = list
        .iter()
        .filter_map(|p| {
            let (u, v) = on_row(s, p);
            let in_row = v[0] < 0.6 && v[1] > 0.4;
            let small = u[1] - u[0] < 2.2 && v[1] - v[0] < 2.2;
            (in_row && small && u[1] > end).then_some((u, p.id))
        })
        .collect();
    near.sort_by(|a, b| a.0[0].total_cmp(&b.0[0]));
    for (u, id) in near {
        if u[0] > end + GAP {
            return;
        }
        taken.insert(id);
        end = end.max(u[1]);
    }
}

impl Said {
    /// Only its first signs stay. Its place on the sheet does not change, as the ink is still there.
    fn cut(&mut self, n: usize) {
        let end = self
            .ends
            .get(n.saturating_sub(1))
            .copied()
            .unwrap_or(self.long);
        let [a, b] = self.way.map(|n| n as f64);
        let at = self.at;
        self.unsure
            .retain(|d| a * (d.at[0] - at[0]) + b * (d.at[1] - at[1]) < end);
        self.text = self.text.chars().take(n).collect();
        self.ends.truncate(n);
    }

    fn doubt_at(&mut self, n: usize) {
        let (Some(sign), Some(end)) = (self.text.chars().nth(n), self.ends.get(n)) else {
            return;
        };
        let (u, v) = (end - 0.2 * self.cap, -self.cap / 2.0);
        let [a, b] = self.way.map(|n| n as f64);
        self.unsure.push(Doubtful {
            at: [self.at[0] + a * u - b * v, self.at[1] + b * u + a * v],
            sign,
            other: None,
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scan::signs::LEVEL;

    fn row(text: &str) -> Said {
        let n = text.chars().count();
        Said {
            text: text.into(),
            unsure: Vec::new(),
            way: LEVEL,
            at: [100.0, 200.0],
            long: 15.0 * n as f64,
            cap: 20.0,
            ids: vec![1],
            ends: (1..=n).map(|k| 15.0 * k as f64).collect(),
        }
    }

    /// The last of these texts on a sheet whose other sizes have two units.
    fn last(text: &str, list: &[Piece]) -> (Said, HashSet<u16>) {
        let mut said = ["40[1.575in]", "Ø8[0.315in]", "2X Ø6[0.236in]", text].map(row);
        let mut taken = HashSet::new();
        told(&mut said, list, &mut taken);
        assert!(said[..3].iter().all(|s| s.unsure.is_empty()), "{said:?}");
        let [.., last] = said;
        (last, taken)
    }

    #[test]
    fn a_line_through_the_second_unit_leaves_the_first_one_with_a_doubt() {
        for (text, first) in [
            ("20[0.787i\u{fffd}", "20"),
            ("Ø8[0.\u{fffd}315in]", "Ø8"),
            ("14 L0.551i\u{fffd}]", "14"),
            ("R15[", "R15"),
        ] {
            let (s, _) = last(text, &[]);
            assert_eq!(s.text, first, "{text}");
            assert_eq!(s.unsure.len(), 1, "{text}");
            assert_eq!(s.unsure[0].sign, first.chars().last().unwrap());
        }
    }

    #[test]
    fn two_units_that_differ_are_a_doubt_and_two_that_agree_are_none() {
        let (s, _) = last("45[1.172in]", &[]);
        assert_eq!((s.text.as_str(), s.unsure.len()), ("45[1.172in]", 1));
        for text in ["45[1.772in]", "12.7[0.50in]", "1.575[40mm]"] {
            assert!(last(text, &[]).0.unsure.is_empty(), "{text}");
        }
    }

    #[test]
    fn what_is_no_size_or_stands_on_another_sheet_stays() {
        for text in ["1\u{fffd}[0.787in]", "SEE LIST", "A[1.5\u{fffd}", "20"] {
            assert_eq!(last(text, &[]).0.text, text);
        }
        let mut alone = [row("20[0.787i\u{fffd}")];
        told(&mut alone, &[], &mut HashSet::new());
        assert_eq!(alone[0].text, "20[0.787i\u{fffd}");
        assert_eq!(last("30[1.181in]\u{fffd}", &[]).0.text, "30[1.181in]");
    }

    #[test]
    fn letters_behind_the_cut_are_no_lines_of_the_part() {
        let piece = |id: u16, x0: usize, y1: usize| Piece {
            id,
            x0,
            x1: x0 + 12,
            y0: 181,
            y1,
            n: 90,
        };
        // Right behind the row, one more behind that, one that is too long, and one far away.
        let list = [
            piece(2, 163, 199),
            piece(3, 180, 215),
            piece(4, 164, 260),
            piece(5, 260, 199),
        ];
        let (_, taken) = last("R15[", &list);
        assert_eq!(taken, HashSet::from([2, 3]));
    }
}
