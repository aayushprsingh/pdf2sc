//! What a person has to know about a size that was read from a picture.
//! Provenance: port of the plain part of `web/page/scan-doubt.js`, of this repository.

use super::Size;
use super::doubt::Doubt;
use super::geometry::box_of;
use crate::Page;
use crate::scan::Doubtful;
use crate::shapes::{Point, distance};

/// So many signs of one text are named.
const MOST: usize = 3;
/// Points: so near a place is the same one.
const SAME: f64 = 1.0;

/// The signs of its text that were not clear.
pub fn unclear(size: &mut Size, signs: &[Doubtful]) {
    let [x0, y0, x1, y1] = box_of(&size.corners);
    let on = |d: &&Doubtful| (x0..=x1).contains(&d.at[0]) && (y0..=y1).contains(&d.at[1]);
    let all = signs.iter().filter(on);
    let mut out: Vec<Doubt> = all
        .map(|d| match d.lost {
            true => Doubt::LostPoint,
            false => Doubt::Sign(d.sign, d.other),
        })
        .collect();
    out.dedup();
    size.doubts.extend(out.into_iter().take(MOST));
    if is_lost_space(&size.text) {
        size.doubts.push(Doubt::Sign('/', None));
    }
    if let Some(point) = open_end(&size.text) {
        size.doubts.push(Doubt::Sign(point, None));
    }
}

/// 2. was 2.2, and its last digit is lost.
fn open_end(text: &str) -> Option<char> {
    text.chars().last().filter(|c| ".,".contains(*c))
}

/// The space of 2 1/2 is often lost, and no shop drawing writes 21/2 for a length.
fn is_lost_space(text: &str) -> bool {
    let digits = |s: &str| -> String { s.chars().take_while(char::is_ascii_digit).collect() };
    let Some((before, behind)) = text.split_once('/') else {
        return false;
    };
    let back: String = before.chars().rev().collect();
    let above: String = digits(&back).chars().rev().collect();
    let number = |s: String| s.parse::<u32>().unwrap_or(0);
    let below = number(digits(behind));
    below > 0 && number(above) > below
}

/// A bare number on a picture that stands at no line can be a mark, a part of the frame or no number at all.
pub fn is_loose(points: usize, text: &str) -> bool {
    points == 0
        && text
            .chars()
            .all(|c| c.is_ascii_digit() || " .,-".contains(c))
}

/// Each size that was read from a picture says so, behind its other doubts.
pub fn from_picture(sizes: &mut [Size], page: &Page) {
    if page.scanned.is_some() {
        for size in sizes {
            let is_end = |p: &Point| size.points.iter().any(|q| distance(*p, *q) < SAME);
            if page.bare.iter().any(|ends| ends.iter().any(is_end)) {
                size.doubts.push(Doubt::NoArrows);
            }
            size.doubts.push(Doubt::Picture);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_number_that_ends_with_a_point_has_lost_a_digit() {
        assert_eq!(open_end("Ø2."), Some('.'));
        assert_eq!(open_end("2,"), Some(','));
        assert_eq!(open_end("2.2"), None);
    }

    #[test]
    fn a_fraction_of_more_than_one_has_lost_its_space() {
        for text in ["21/2", "Ø11/2", "R17/8", "13/8 TYP"] {
            assert!(is_lost_space(text), "{text}");
        }
        for text in ["2 1/2", "1/2", "15/16", "Ø3/4", "12", "+0.1/-0.2"] {
            assert!(!is_lost_space(text), "{text}");
        }
    }
}
