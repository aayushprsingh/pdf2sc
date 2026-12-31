//! Takes the filled faces out of a picture (#363): what is filled becomes paper, the lines on it stay with their color, and where a
//! face ends without a line, its rim is drawn. What comes out is the same drawing without its fill.
//! Provenance: original code.

use super::fills::{CELL, Color, Colors, Fills, far};

/// Pixels: so far from a fill the blur of its rim and of the lines at it reaches.
const NEAR: usize = 3;
/// A line on a fill is at least so far from it in color, or it is paler than a whole one by so much less.
const INK: i32 = 96;
/// Of 255: a line is so far from what is beside it that it is the rim, and no other one has to be drawn.
const PLAIN: i32 = 48;
/// Pixels: a JPEG is packed in blocks of this size, and no ripple beside a line goes further.
const BLOCK: usize = 8;
/// Pixels: a light line on a dark fill is not wider, at least, and in parts of the width of a fill.
const LIGHT: usize = 6;
const SHARE: usize = 4;
/// Of 255: so much darker than the paper a fill is dark.
const DARK: i32 = 100;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Is {
    /// Too far from any fill to be looked at.
    Else,
    Fill,
    Paper,
    /// Between the two, nearer to the first or to the second: the soft edge of a face.
    Inner,
    Outer,
    /// A line that is as light as the paper, on the fill.
    Light,
    Ink,
}

/// How bright a color is, 0 to 255.
fn light(c: Color) -> i32 {
    let [r, g, b] = c.map(i32::from);
    (299 * r + 587 * g + 114 * b) / 1000
}

/// White for black, and a light red for a dark one.
fn turned(c: Color) -> Color {
    let sum = i32::from(c[0].max(c[1]).max(c[2])) + i32::from(c[0].min(c[1]).min(c[2]));
    c.map(|v| (i32::from(v) + 255 - sum).clamp(0, 255) as u8)
}

fn mixed(a: Color, b: Color, part: f64) -> Color {
    let one = |k: usize| f64::from(a[k]) + (f64::from(b[k]) - f64::from(a[k])) * part;
    [one(0), one(1), one(2)].map(|v| v.round().clamp(0.0, 255.0) as u8)
}

struct Flat<'a> {
    pic: &'a Colors,
    fills: &'a Fills,
    is: Vec<Is>,
}

impl Flat<'_> {
    /// The color of the fill at a pixel, and how many cells it is away.
    fn tone(&self, i: usize) -> Option<(Color, usize)> {
        let (x, y) = (i % self.pic.w / CELL, i / self.pic.w / CELL);
        let cell = (x < self.fills.w).then_some(y * self.fills.w + x)?;
        *self.fills.tone.get(cell)?
    }

    /// The places around a pixel, up to `r` away.
    fn around(&self, i: usize, r: usize) -> impl Iterator<Item = usize> {
        let (w, x, y) = (self.pic.w, i % self.pic.w, i / self.pic.w);
        let columns = x.saturating_sub(r)..(x + r + 1).min(w);
        let rows = y.saturating_sub(r)..(y + r + 1).min(self.pic.h);
        rows.flat_map(move |j| columns.clone().map(move |k| j * w + k))
    }

    fn has(&self, i: usize, r: usize, which: impl Fn(Is) -> bool) -> bool {
        self.around(i, r).any(|k| which(self.is[k]))
    }

    /// Fill and paper by their color alone.
    fn plain(&mut self) {
        let noise = self.fills.noise;
        for i in 0..self.is.len() {
            let Some((tone, _)) = self.tone(i) else {
                continue;
            };
            let own = self.pic.c[i];
            let (to_fill, to_paper) = (far(own, tone), far(own, self.fills.paper));
            self.is[i] = if to_fill <= noise && to_fill <= to_paper {
                Is::Fill
            } else if to_paper <= noise {
                Is::Paper
            } else {
                Is::Ink
            };
        }
    }

    /// All that hangs together with a pixel, and was not seen before.
    fn from(&self, start: usize, seen: &mut [bool], which: impl Fn(usize) -> bool) -> Vec<usize> {
        let (w, h) = (self.pic.w, self.pic.h);
        let mut all = Vec::new();
        if !seen[start] && which(start) {
            seen[start] = true;
            all.push(start);
        }
        let mut at = 0;
        while let Some(i) = all.get(at).copied() {
            at += 1;
            let (x, y) = (i % w, i / w);
            let next = [
                (x > 0).then(|| i - 1),
                (x + 1 < w).then(|| i + 1),
                (y > 0).then(|| i - w),
                (y + 1 < h).then(|| i + w),
            ];
            for k in next.into_iter().flatten() {
                if !seen[k] && which(k) {
                    seen[k] = true;
                    all.push(k);
                }
            }
        }
        all
    }

    /// The paper around the faces, and not a light letter on one.
    fn open_paper(&self) -> Vec<bool> {
        let mut open = vec![false; self.is.len()];
        for i in (0..self.is.len()).filter(|i| self.is[*i] == Is::Paper) {
            if !open[i] && self.has(i, 1, |k| k == Is::Else) {
                self.from(i, &mut open, |k| self.is[k] == Is::Paper);
            }
        }
        open
    }

    /// A line in the color of the fill, outside of it, is none of it. The inside of a 0 on the fill is.
    fn only_inside(&mut self) {
        let is_apart = |t: Option<(Color, usize)>| t.is_none_or(|t| t.1 > 2);
        let mut seen = vec![false; self.is.len()];
        for start in 0..self.is.len() {
            let all = self.from(start, &mut seen, |k| {
                self.is[k] == Is::Fill && is_apart(self.tone(k))
            });
            let at_paper = all.iter().filter(|i| self.has(**i, 2, |k| k == Is::Paper));
            if 10 * at_paper.count() > all.len() {
                all.iter().for_each(|i| self.is[*i] = Is::Ink);
            }
        }
    }

    /// What is neither fill nor paper: a line, or the soft edge between them.
    fn told_apart(&mut self) {
        let (noise, paper) = (self.fills.noise, self.fills.paper);
        let mut soft = Vec::new();
        for i in (0..self.is.len()).filter(|i| self.is[*i] == Is::Ink) {
            let Some((tone, _)) = self.tone(i) else {
                continue;
            };
            let own = self.pic.c[i];
            let way = [0, 1, 2].map(|k| f64::from(paper[k]) - f64::from(tone[k]));
            let off = [0, 1, 2].map(|k| f64::from(own[k]) - f64::from(tone[k]));
            let long: f64 = way.iter().map(|v| v * v).sum();
            let part: f64 = way.iter().zip(&off).map(|(a, b)| a * b).sum::<f64>() / long.max(1.0);
            let is_between =
                (0.0..=1.0).contains(&part) && far(own, mixed(tone, paper, part)) <= noise;
            // The packing of a JPEG spreads the color of a fill further than its light. So by its light a line is told from what lies
            // between fill and paper: it is darker than the fill, and at the rim plainly so (lighter on a dark screen).
            let at_rim =
                self.has(i, NEAR, |k| k == Is::Paper) && self.has(i, NEAR, |k| k == Is::Fill);
            let (one, two, its) = (light(tone), light(paper), light(own));
            // Between a dark fill and black there is less room than that.
            let room = if two > 127 {
                one.min(two)
            } else {
                255 - one.max(two)
            };
            let least = if at_rim { (2 * noise).min(room / 2) } else { 0 };
            let is_line = if two > 127 {
                its < one.min(two) - least
            } else {
                its > one.max(two) + least
            };
            if is_between || !is_line {
                soft.push((i, if part < 0.5 { Is::Inner } else { Is::Outer }));
            }
        }
        for (i, own) in soft {
            self.is[i] = own;
        }
    }

    /// Light lines on a dark fill are as light as the paper, and have the fill on both sides.
    fn light_lines(&mut self) {
        let reach = (self.fills.side / SHARE).max(LIGHT) as isize;
        let (w, h) = (self.pic.w as isize, self.pic.h as isize);
        let open = self.open_paper();
        // Ripples of the packing around a letter are fill as well: they have its light.
        let paper = light(self.fills.paper);
        let is_ground = |k: usize| match self.is[k] {
            Is::Fill | Is::Paper | Is::Else => false,
            _ => self.tone(k).is_some_and(|(tone, _)| {
                let (tone, own) = (light(tone), light(self.pic.c[k]));
                let whole = (paper - tone).abs();
                whole > DARK && 3 * (own - tone).abs() < whole
            }),
        };
        let is_fill = |i: usize, inside: bool, [a, b]: [isize; 2]| {
            let (x, y) = (i as isize % w, i as isize / w);
            (1..=reach).any(|n| {
                let (x, y) = (x + a * n, y + b * n);
                let k = (y * w + x) as usize;
                (0..w).contains(&x)
                    && (0..h).contains(&y)
                    && (self.is[k] == Is::Fill || inside && is_ground(k))
            })
        };
        let ways = [[1, 0], [0, 1], [1, 1], [1, -1]];
        let lines = (0..self.is.len()).filter(|i| {
            let i = *i;
            let inside = || !self.around(i, 2).any(|k| open[k]);
            // The soft edge of a black line is darker than the fill. On a pale fill what is a little paler is a ripple.
            let is_lighter = || {
                let tone = self.tone(i).map_or(paper, |t| light(t.0));
                (light(self.pic.c[i]) - tone) * (paper - tone) > 0
                    && (self.is[i] != Is::Inner || (paper - tone).abs() > DARK)
            };
            matches!(self.is[i], Is::Paper | Is::Inner | Is::Outer) && is_lighter() && {
                let inside = inside();
                let both = |[a, b]: &[isize; 2]| {
                    is_fill(i, inside, [*a, *b]) && is_fill(i, inside, [-a, -b])
                };
                ways.iter().any(both)
            }
        });
        for i in lines.collect::<Vec<_>>() {
            self.is[i] = Is::Light;
        }
    }

    /// How plain a pixel of a line stands before what is beside it.
    fn plainness(&self, i: usize) -> i32 {
        let own = self.pic.c[i];
        let to_fill = self.tone(i).map_or(255, |t| far(own, t.0));
        match self.is[i] {
            Is::Light => to_fill,
            _ => to_fill.min(far(own, self.fills.paper)),
        }
    }

    /// So plain a whole line is at least: less on a fill that is itself near to the ink.
    fn whole(&self, i: usize) -> i32 {
        let room = self.tone(i).map_or(255, |t| far(t.0, self.ink()));
        INK.min(3 * room / 4).max(1)
    }

    /// The color of a line on this paper.
    fn ink(&self) -> Color {
        if light(self.fills.paper) > 127 {
            [0; 3]
        } else {
            [255; 3]
        }
    }

    /// The colors without the fill.
    fn cleared(&self) -> Vec<Color> {
        let paper = self.fills.paper;
        let one = |i: usize| {
            let (own, is) = (self.pic.c[i], self.is[i]);
            if is == Is::Fill {
                return paper;
            }
            // Inside of a 0 there may be no place that is plainly filled, and no paper either.
            let is_off =
                || self.has(i, NEAR, |k| k == Is::Paper) && !self.has(i, NEAR, |k| k == Is::Fill);
            if matches!(is, Is::Else | Is::Paper) || (is != Is::Light && is_off()) {
                return own;
            }
            if is != Is::Ink && is != Is::Light {
                // Black fades to the paper by the same greys as a dark fill does: right at a line they are its own.
                let line = self.around(i, 1).filter(|k| self.is[*k] == Is::Ink);
                let line = line.map(|k| (self.plainness(k), k)).max();
                let Some((_, at)) = line.filter(|l| l.0 >= self.whole(l.1)) else {
                    return paper;
                };
                let whole = far(self.pic.c[at], paper).max(1);
                let part = f64::from(far(own, paper)) / f64::from(whole);
                return mixed(paper, self.pic.c[at], part.min(1.0));
            }
            // The darkest place of the line beside it has the color of the line.
            let same = self.around(i, NEAR).filter(|k| self.is[*k] == is);
            let best = same.map(|k| (self.plainness(k), k)).max();
            let (most, at) = best.unwrap_or((self.plainness(i), i));
            // Beside a line the packing of a JPEG leaves ripples, more of color than of light.
            let off = |t: (Color, usize)| (light(own) - light(t.0)).abs();
            let is_plain = |k: usize| {
                matches!(self.is[k], Is::Ink | Is::Light) && self.plainness(k) >= self.whole(k)
            };
            let is_faint = most < self.whole(at) && self.tone(i).is_some_and(|t| off(t) < PLAIN);
            if is_faint && self.around(i, BLOCK).any(is_plain) {
                return paper;
            }
            let part = f64::from(self.plainness(i)) / f64::from(most.max(self.whole(at)));
            let color = self.pic.c[at];
            mixed(
                paper,
                if is == Is::Light {
                    turned(color)
                } else {
                    color
                },
                part,
            )
        };
        (0..self.is.len()).map(one).collect()
    }

    /// The places where a face ends at the paper and no line is there.
    fn bare_rim(&self) -> Vec<usize> {
        let (w, tile) = (self.pic.w, self.fills.side);
        let is_outside = |k: usize| matches!(self.is[k], Is::Paper | Is::Outer);
        let rim: Vec<usize> = (w..self.is.len().saturating_sub(w))
            .filter(|i| matches!(self.is[*i], Is::Fill | Is::Inner))
            .filter(|i| [i - 1, i + 1, i - w, i + w].into_iter().any(is_outside))
            .filter(|i| self.is[*i] == Is::Fill || self.has(*i, NEAR, |k| k == Is::Fill))
            .collect();
        // A line that only crosses the rim is not it: so each part of the rim is judged as a whole.
        // At a corner or a crossing it is short, and has many places near other lines: so with the parts around it.
        let (wide, high) = (w / tile + 1, self.pic.h / tile + 1);
        let of = |i: usize| (i / w / tile) * wide + i % w / tile;
        let mut seen = vec![[0_usize; 2]; wide * high];
        for i in &rim {
            let is_line = |k: usize| self.is[k] == Is::Ink && self.plainness(k) >= PLAIN;
            seen[of(*i)][0] += 1;
            seen[of(*i)][1] += usize::from(self.around(*i, NEAR).any(is_line));
        }
        let is_bare = |i: &usize| {
            let (x, y) = (*i % w / tile, *i / w / tile);
            let rows = y.saturating_sub(1)..(y + 2).min(high);
            let near = rows.flat_map(|j| &seen[j * wide..][x.saturating_sub(1)..(x + 2).min(wide)]);
            let [all, drawn] = near.fold([0, 0], |a, b| [a[0] + b[0], a[1] + b[1]]);
            2 * drawn < all
        };
        rim.into_iter().filter(is_bare).collect()
    }

    /// How wide most lines of the picture are: the most common length of a dark run in its rows.
    fn pen(&self) -> usize {
        let most = self.fills.side / 2;
        let mut seen = vec![0_usize; most + 1];
        for row in self.pic.c.chunks(self.pic.w).step_by(3) {
            let mut run = 0;
            for c in row {
                if far(*c, self.fills.paper) > 127 {
                    run += 1;
                    continue;
                }
                if (1..=most).contains(&run) {
                    seen[run] += 1;
                }
                run = 0;
            }
        }
        (1..=most).rev().max_by_key(|n| seen[*n]).unwrap_or(1)
    }
}

/// The picture without its fills.
pub fn flat(pic: Colors, fills: &Fills) -> Colors {
    let mut own = Flat {
        is: vec![Is::Else; pic.c.len()],
        pic: &pic,
        fills,
    };
    own.plain();
    own.only_inside();
    own.told_apart();
    own.light_lines();
    let mut c = own.cleared();
    // The edges of a part are heavier than its sizes.
    let wide = (3 * own.pen()).div_ceil(2).max(2);
    let ink = own.ink();
    let (before, after) = ((wide - 1) / 2, wide / 2);
    for i in own.bare_rim() {
        let (x, y) = (i % pic.w, i / pic.w);
        for j in y.saturating_sub(before)..(y + after + 1).min(pic.h) {
            let row = j * pic.w;
            c[row + x.saturating_sub(before)..row + (x + after + 1).min(pic.w)].fill(ink);
        }
    }
    Colors {
        w: pic.w,
        h: pic.h,
        c,
    }
}
