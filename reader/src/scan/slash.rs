//! A small fraction with a slanted bar, whose digits touch the bar or stand over and under it: no upright cut parts 3/16. The bar is
//! found by its ink and taken out, and what stands left above it and right below it is read alone.
//! Provenance: original code. Which fractions of an inch there are: halves down to sixty-fourths, as on a rule.

use super::grey::{Grey, Piece};
use super::net::NONE;
use super::signs::{Frame, LEVEL, Sheet, Span};
use super::text::{Reader, Row, SURE, Sign};

/// Capitals: how wide and how high such a fraction is.
const WIDE: [f64; 2] = [0.6, 2.4];
const HIGH: [f64; 2] = [0.8, 1.4];
/// Signs that a fraction can have been taken for.
const SIGNS: usize = 6;
/// How far the bar leans, in its height.
const LEAN: std::ops::RangeInclusive<usize> = 4..=22;
const STEP: f64 = 0.05;
/// Of the darkest ink: less is paper.
const INK: f32 = 0.4;
/// Heights of the fraction: a digit of it.
const DIGIT: std::ops::Range<f64> = 0.3..0.72;
const GOOD: f32 = 0.6;
/// One row in so many can be without the bar, as a digit can stand a little higher or lower than its ends.
const GAPS: usize = 8;
/// Its height: a digit that is slimmer is a 1, whatever the net says of so few pixels.
const SLIM: f64 = 0.5;

/// The ink of a part of a row, from its first corner.
struct Part {
    w: usize,
    h: usize,
    dark: Vec<f32>,
}

/// Its middle at the foot, how far it leans to the right on its way up, and how wide it is.
struct Bar {
    foot: f64,
    lean: f64,
    wide: f64,
}

impl Bar {
    fn at(&self, v: usize, h: usize) -> f64 {
        self.foot + self.lean * (h - 1 - v) as f64
    }
}

impl Part {
    fn at(&self, u: f64, v: usize) -> f32 {
        let k = u.round();
        if k < 0.0 || k >= self.w as f64 {
            return 0.0;
        }
        self.dark[v * self.w + k as usize]
    }

    /// The slanted stroke that has ink on its whole way from the foot to the head.
    fn bar(&self) -> Option<Bar> {
        let mut best: Option<(f32, Bar)> = None;
        for lean in LEAN.map(|k| k as f64 * STEP) {
            let room = self.w as f64 - lean * (self.h - 1) as f64;
            for foot in 0..room.max(0.0).ceil() as usize {
                let own = Bar {
                    foot: foot as f64,
                    lean,
                    wide: 0.0,
                };
                let ink = |v: usize| self.at(own.at(v, self.h), v);
                let gaps = (0..self.h).filter(|v| ink(*v) < INK).count();
                let sum: f32 = (0..self.h).map(ink).sum();
                if GAPS * gaps <= self.h && best.as_ref().is_none_or(|b| sum > b.0) {
                    best = Some((sum, own));
                }
            }
        }
        let mut bar = best?.1;
        // A digit that touches it makes it wider at some rows only.
        let mut runs: Vec<usize> = (0..self.h)
            .map(|v| {
                let from = bar.at(v, self.h);
                let ends = [-1.0, 1.0].map(|way| {
                    let on = (1..self.w).take_while(|k| self.at(from + way * *k as f64, v) >= INK);
                    on.count()
                });
                1 + ends[0] + ends[1]
            })
            .collect();
        runs.sort_unstable();
        bar.wide = runs[runs.len() / 4] as f64;
        Some(bar)
    }

    /// What stands on one side of the bar, as a picture of its own with some paper around it.
    fn beside(&self, bar: &Bar, left: bool) -> Grey {
        let (w, h) = (self.w + 2 * EDGE, self.h + 2 * EDGE);
        let mut g = vec![255; w * h];
        for v in 0..self.h {
            for u in 0..self.w {
                let off = u as f64 - bar.at(v, self.h);
                let far = off.abs() > bar.wide / 2.0 + 0.5;
                if far && (off < 0.0) == left {
                    let dark = (255.0 * self.dark[v * self.w + u]) as u8;
                    g[(v + EDGE) * w + u + EDGE] = 255 - dark;
                }
            }
        }
        Grey { w, h, g }
    }
}

const EDGE: usize = 3;

/// Is this a fraction as they stand on drawings in inches?
fn is_of_inches(above: &str, below: &str) -> bool {
    let [Ok(a), Ok(b)] = [above, below].map(str::parse::<u32>) else {
        return false;
    };
    [2, 4, 8, 16, 32, 64].contains(&b) && a < b && a % 2 == 1
}

fn text(signs: &[Sign]) -> String {
    signs.iter().map(|s| s.c).collect()
}

impl Reader {
    /// The signs of a row, with those that are a small fraction together read again as one.
    pub(super) fn with_fractions(&self, row: &Row, mut signs: Vec<Sign>) -> Vec<Sign> {
        let mut from = 0;
        while from < signs.len() {
            let most = SIGNS.min(signs.len() - from);
            // The widest first, or 15/16 is 5/16.
            let found = (1..=most).rev().find_map(|n| {
                let all = &signs[from..from + n];
                // A digit that took the bar with it can look sure all the same: 2 5/8 was 258.
                let is_read = |s: &Sign| s.sure >= SURE && (s.c == '/' || s.c.is_ascii_digit());
                if all.iter().all(is_read) && all.iter().any(|s| s.c == '/') {
                    return None;
                }
                Some((n, self.fraction(row, all)?))
            });
            if let Some((n, own)) = found {
                let many = own.len();
                signs.splice(from..from + n, own);
                from += many;
            } else {
                from += 1;
            }
        }
        signs
    }

    fn fraction(&self, row: &Row, all: &[Sign]) -> Option<Vec<Sign>> {
        let whole = all.iter().map(|s| s.span).reduce(|a, b| a.and(&b))?;
        let [w, h] = [whole.wide(), whole.high()];
        let [wide, high] = [w, h].map(|n| n as f64 / row.cap);
        if !(WIDE[0]..WIDE[1]).contains(&wide) || !(HIGH[0]..HIGH[1]).contains(&high) {
            return None;
        }
        let ids: Vec<u16> = all.iter().flat_map(|s| s.ids.iter().copied()).collect();
        let mut dark = row.sheet.ink_of(row.frame, whole, &ids);
        let most = dark.iter().copied().fold(1.0, f32::max);
        dark.iter_mut().for_each(|d| *d /= most);
        let part = Part { w, h, dark };
        let bar = part.bar()?;
        let above = self.digits(&part.beside(&bar, true), &whole, &ids, true)?;
        let below = self.digits(&part.beside(&bar, false), &whole, &ids, false)?;
        if !is_of_inches(&text(&above), &text(&below)) {
            return None;
        }
        let middle = |v: usize| (whole.u0 as f64 + bar.at(v, h)).round() as usize;
        let slash = Sign {
            c: '/',
            sure: 1.0,
            other: None,
            span: Span {
                u0: middle(h - 1),
                u1: middle(0),
                ..whole
            },
            ids: ids.clone(),
        };
        Some([above, vec![slash], below].concat())
    }

    /// One or two digits on this side of the bar. None of them is sure.
    fn digits(&self, pic: &Grey, whole: &Span, ids: &[u16], first: bool) -> Option<Vec<Sign>> {
        let all = pic.ink(255, EDGE).pieces()?;
        let large = all.list.iter().map(|p| p.n).max()?;
        let mut list: Vec<&Piece> = all.list.iter().filter(|p| 4 * p.n > large).collect();
        list.sort_by_key(|p| p.x0);
        let high = whole.high() as f64;
        let stands = |p: &&&Piece| {
            let middle = (p.y0 + p.y1) as f64 / 2.0 - EDGE as f64;
            DIGIT.contains(&(p.high() as f64 / high)) && (middle < high / 2.0) == first
        };
        if list.len() > 2 || list.iter().filter(stands).count() < list.len() {
            return None;
        }
        let sheet = Sheet {
            pic,
            id: &all.id,
            paper: 255,
            specked: false,
        };
        let line = [
            list.iter().map(|p| p.y0).min()? as f64,
            list.iter().map(|p| p.y1 + 1).max()? as f64,
        ];
        let row = Row {
            sheet: &sheet,
            frame: Frame {
                way: LEVEL,
                x: 0,
                y: 0,
            },
            line,
            cap: line[1] - line[0],
        };
        let mut out = Vec::new();
        for p in list {
            let one = self.sign(&row, row.frame.span(p), &[p.id]);
            let is_slim = (p.wide() as f64) < SLIM * p.high() as f64;
            let read = if is_slim {
                vec![Sign { c: '1', ..one }]
            } else if one.c != NONE && one.sure > GOOD {
                vec![one]
            } else {
                self.apart(&row, &one)?
            };
            out.extend(read);
        }
        for s in &mut out {
            s.sure = s.sure.clamp(GOOD, SURE - 0.01);
            s.ids = ids.to_vec();
            let on = |k: usize, from: usize| (k + from).saturating_sub(EDGE);
            s.span = Span {
                u0: on(s.span.u0, whole.u0),
                u1: on(s.span.u1, whole.u0),
                v0: on(s.span.v0, whole.v0),
                v1: on(s.span.v1, whole.v0),
            };
        }
        Some(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_what_stands_on_a_rule_is_a_fraction() {
        for (a, b) in [("1", "8"), ("15", "16"), ("63", "64"), ("1", "2")] {
            assert!(is_of_inches(a, b), "{a}/{b}");
        }
        for (a, b) in [("2", "8"), ("9", "8"), ("1", "3"), ("0", "2"), ("a", "8")] {
            assert!(!is_of_inches(a, b), "{a}/{b}");
        }
    }

    /// A bar that leans by half its height, with a square of ink that touches it.
    #[test]
    fn the_bar_is_the_stroke_that_goes_all_the_way() {
        let (w, h) = (24, 21);
        let mut dark = vec![0.0; w * h];
        for v in 0..h {
            let middle = 5.0 + 0.5 * (h - 1 - v) as f64;
            for u in 0..w {
                let square = u < 9 && v < 9;
                if (u as f64 - middle).abs() <= 1.0 || square {
                    dark[v * w + u] = 1.0;
                }
            }
        }
        let part = Part { w, h, dark };
        let bar = part.bar().unwrap();
        assert!((bar.lean - 0.5).abs() < 0.11 && (bar.foot - 5.0).abs() < 1.6);
        assert!((1.0..=4.0).contains(&bar.wide));
        let left = part.beside(&bar, true);
        assert_eq!(left.g[(4 + EDGE) * left.w + 4 + EDGE], 0);
        let right = part.beside(&bar, false);
        assert!(right.g.iter().filter(|g| **g < 128).count() < 8);
    }
}
