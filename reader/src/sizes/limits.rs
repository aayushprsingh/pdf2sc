//! Which two numbers are the two limits of one size (#23), and which only stand close together. Two limits stand right above each
//! other, or above and below one dimension line. Two numbers with a dimension line between them are two sizes when one of them
//! has a line for itself; a line at which another number stands is never that.
//! Provenance: port of `alike` and `limitsOf` in `web/page/read-limits.js`, of this repository.

use super::geometry::Area;
use super::ground::Ground;
use super::level::is_signed;
use super::levels::{DIGITS, Level, chained, levels_at, sorted};
use super::near::Near;
use super::pattern::{Found, patterns};
use super::run::{Run, over};
use super::value::plain;
use std::collections::HashMap;

/// Of the letters: two limits around a line. Right above each other they are nearer.
pub const WIDEST: f64 = 2.2;

patterns! {
    /// A number alone, or with its sign and its count: 4X R.377.
    PLAIN = new(r"^(?:(?:\d{{1,3}} ?[X×] ?)?(?<sign>S?[ØR]) ?)?(?<number>\d+[.,]\d+|[.,]\d+|\d+)$");
    LOWER = new(r"^(?<sign>S?[ØR])? ?(?<number>[\d.,]+)$");
    /// A number that can have a dimension line of its own, with its count, its sign and what stands behind it.
    SIZED = any_case(r"^[(\[]?(?:\d+ ?[X×] ?)?(?:Ø|SØ|SR|R|□)? ?[\d.,]*\d");
}

/// Only a number, perhaps with its sign.
pub fn is_plain(text: &str) -> bool {
    PLAIN.is(text)
}

/// The number of such a text, without its sign and its count.
pub fn number_of(text: &str) -> String {
    let number = PLAIN.find(text).and_then(|f| f.named("number"));
    number.unwrap_or_else(|| text.into())
}

fn value(r: &Run) -> f64 {
    plain(&number_of(&r.text)).unwrap_or(f64::NAN)
}

/// One sign holds for both limits, or each of them has it: R.377 over R.373 (#301).
fn is_one_sign(up: &str, down: &str) -> bool {
    let sign = |f: Found| f.named("sign");
    LOWER.find(down).is_some_and(|f| {
        let own = sign(f);
        own.is_none() || own == PLAIN.find(up).and_then(sign)
    })
}

/// Is there the end of a leader for this row alone: a level line that ends beside it, or one right under it?
fn has_leader(ground: &Ground, r: &Run) -> bool {
    let em = r.size;
    let area = r.area(r.x0 - em, r.x1 + em, r.y - 0.4 * em, r.y + 0.6 * em);
    r.lines(ground, area).into_iter().any(|(_, line)| {
        let [a, b] = sorted(line);
        let level = (a[1] - b[1]).abs() < 0.1;
        let beside = a[1] > r.y + 0.1 * em && (b[0] < r.x0 + 0.1 * em || a[0] > r.x1 - 0.1 * em);
        let under = a[1] < r.y && b[0].min(r.x1) - a[0].max(r.x0) > 0.5 * (r.x1 - r.x0);
        level && (beside || under)
    })
}

/// Two rows with a sign and a leader each are two sizes.
fn are_two(ground: &Ground, up: &Run, down: &Run) -> bool {
    !is_digits(&down.text) && has_leader(ground, up) && has_leader(ground, down)
}

fn is_digits(text: &str) -> bool {
    text.starts_with(|c: char| c.is_ascii_digit() || matches!(c, '.' | ','))
}

/// Could these two be the upper and the lower limit of one size, by their texts and places alone?
fn alike(up: &Run, down: &Run) -> bool {
    let (em, away) = (up.size, up.y - down.y);
    let least = (up.x1 - up.x0).min(down.x1 - down.x0);
    let cos = up.along[0] * down.along[0] + up.along[1] * down.along[1];
    away >= 0.6 * em
        && away < WIDEST * em
        && over(up, down) >= 0.5 * least
        && (em - down.size).abs() <= 0.2 * em
        && cos > 1.0 - 1e-6
        && is_plain(&up.text)
        && is_one_sign(&up.text, &down.text)
        && [up, down].iter().all(|r| r.text.contains(['.', ',']))
        && (value(up) - value(down)).abs() < 0.1 * value(up)
}

/// Two numbers that can be limits, how well they stand, and others that they could belong to.
struct Pair {
    up: usize,
    down: usize,
    order: f64,
    shared: Vec<usize>,
}

pub struct Limits {
    /// Of an upper limit the lower one.
    pub pairs: HashMap<usize, usize>,
    /// Of each run the texts of the others that can be a limit with it.
    pub vague: Vec<Vec<String>>,
}

struct Finder<'a> {
    ground: &'a Ground,
    runs: &'a [Run],
    places: Near<usize>,
    /// Of each number the lines at which it can stand.
    lines: HashMap<usize, Vec<Level>>,
    vague: Vec<Vec<String>>,
    found: Vec<Pair>,
}

impl Finder<'_> {
    fn mark(&mut self, list: &[usize]) {
        let mut all = list.to_vec();
        all.sort_unstable();
        all.dedup();
        for n in &all {
            for o in all.iter().filter(|o| *o != n) {
                let text = &self.runs[*o].text;
                if !self.vague[*n].contains(text) {
                    self.vague[*n].push(text.clone());
                }
            }
        }
    }

    /// Does the number `n` stand at this line, in the same dimension: not farther away than its line is from it, or as far over
    /// it as the upper one stands over its line (`usual`)? One below it that stands so over the next line belongs there.
    fn stands(&self, n: usize, line: &Level, usual: f64) -> bool {
        let y = self.runs[n].y;
        let is_over = |l: &Level, gap: f64| y > l.y && (gap - usual).abs() < 0.1;
        let own = &self.lines[&n];
        let gap = own[0].gap;
        is_over(line, gap)
            || (gap < line.gap + 0.1
                && (y > line.y || !own.iter().any(|l| !l.is_same(line) && is_over(l, l.gap))))
    }

    /// The numbers that are none of these two and stand at this line.
    fn others(&self, line: &Level, up: usize, down: usize, usual: f64) -> Vec<usize> {
        let r = &self.runs[up];
        let e = 1.5 * r.size;
        let area = r.area(line.from - e, line.to + e, line.y - e, line.y + e);
        let mut out = self.places.within(area);
        out.retain(|n| {
            let o = &self.runs[*n];
            *n != up
                && *n != down
                && o.along[0] * r.along[0] + o.along[1] * r.along[1] > 1.0 - 1e-6
                && self.lines[n].first().is_some_and(|l| l.is_same(line))
                && self.stands(*n, line, usual)
                && !chained(self.ground, line.y, o, r)
        });
        out
    }

    fn look(&mut self, i: usize, k: usize) {
        let (up, down) = (&self.runs[i], &self.runs[k]);
        let em = up.size;
        let (low, high) = (down.y + DIGITS * down.size, up.y);
        let (x0, x1) = (up.x0.max(down.x0), up.x1.min(down.x1));
        let lines = self.lines[&i].iter();
        let between: Vec<Level> = lines
            .filter(|l| {
                l.y > low - 0.02 * em
                    && l.y < high - 0.02 * em
                    && l.to.min(x1) - l.from.max(x0) > 0.5 * (x1 - x0)
            })
            .copied()
            .collect();
        let away = (up.y - down.y) / em;
        let Some(line) = between.first().copied() else {
            // Limits right above each other have the space of two lines of text between them, about 0.4 of a letter.
            if away < 1.6 {
                let cost = 0.25 + ((high - low) / em - 0.4).abs();
                self.put(i, k, cost, Vec::new());
            }
            return;
        };
        // Each of the two at the line between them, or one of them at a line of its own.
        let gaps = [(up.y - line.y) / em, (line.y - low) / em];
        let even = (gaps[0] - gaps[1]).abs() < 0.15;
        if away >= 1.6 && !even {
            return;
        }
        let (mut own, mut other, mut shared) = (f64::INFINITY, f64::INFINITY, Vec::new());
        for (side, n) in [i, k].into_iter().enumerate() {
            for l in &self.lines[&n] {
                let inner = if side == 1 { l.y > low } else { l.y < high };
                if inner || between.iter().any(|m| m.is_same(l)) {
                    continue;
                }
                let others = self.others(l, i, k, gaps[0]);
                let more = l.gap - gaps[side];
                if !others.is_empty() {
                    if more <= 0.15 {
                        shared.extend(others);
                    }
                } else if (l.gap - gaps[1 - side]).abs() < 0.12 {
                    // On one drawing the numbers stand equally far from their lines: this is a line of its own.
                    own = own.min(more);
                } else {
                    other = other.min(more);
                }
            }
        }
        // Limits stand equally far above and below their line. When only one of the two signs speaks for them, it is asked.
        if own < f64::INFINITY {
            if even || own > -0.15 {
                self.mark(&[i, k]);
            }
        } else if other > 0.5 || even {
            if other <= 0.5 {
                shared.extend([i, k]);
            }
            self.put(i, k, gaps[0].max(gaps[1]), shared);
        } else if other > -0.15 {
            self.mark(&[i, k]);
        }
    }

    /// Of two pairs with one number in both the one with its upper limit above, with its numbers right below each other and
    /// with the smaller distance comes first.
    fn put(&mut self, up: usize, down: usize, cost: f64, shared: Vec<usize>) {
        let (a, b) = (&self.runs[up], &self.runs[down]);
        let middle = (a.x0 + a.x1 - b.x0 - b.x1).abs() / 2.0;
        let apart = (a.x0 - b.x0).abs().min((a.x1 - b.x1).abs()).min(middle);
        let turned = f64::from(u8::from(value(a) < value(b)));
        let loose = f64::from(u8::from(apart >= 0.05 * a.size));
        self.found.push(Pair {
            up,
            down,
            order: cost + turned + loose,
            shared,
        });
    }
}

pub fn limits_of(runs: &[Run], ground: &Ground) -> Limits {
    let mut places = Near::new(&ground.work);
    let mut lines = HashMap::new();
    let at = |r: &Run, e: f64| -> Area { r.area(r.x0 - e, r.x1 + e, r.y - e, r.y + e) };
    let numbers: Vec<usize> = (0..runs.len())
        .filter(|i| SIZED.is(&runs[*i].text) && !is_signed(&runs[*i].text))
        .collect();
    for i in &numbers {
        places.add(*i, at(&runs[*i], 0.0));
    }
    let mut both = Vec::new();
    for i in &numbers {
        let r = &runs[*i];
        let near = places.within(at(r, (WIDEST + 0.1) * r.size)).into_iter();
        both.extend(
            near.filter(|k| alike(r, &runs[*k]) && !are_two(ground, r, &runs[*k]))
                .map(|k| (*i, k)),
        );
    }
    // Only a page with such numbers needs to know their lines.
    if !both.is_empty() {
        lines = numbers
            .iter()
            .map(|i| (*i, levels_at(ground, &runs[*i])))
            .collect();
    }
    let mut finder = Finder {
        ground,
        runs,
        places,
        lines,
        vague: vec![Vec::new(); runs.len()],
        found: Vec::new(),
    };
    for (i, k) in both {
        finder.look(i, k);
    }
    let mut found = std::mem::take(&mut finder.found);
    found.sort_by(|a, b| {
        let (p, q) = (&runs[a.up], &runs[b.up]);
        let by_place = q.y.total_cmp(&p.y).then(p.x0.total_cmp(&q.x0));
        a.order.total_cmp(&b.order).then(by_place)
    });
    let mut pairs = HashMap::new();
    let mut taken: HashMap<usize, [usize; 2]> = HashMap::new();
    for f in found {
        let own = [f.up, f.down];
        if !f.shared.is_empty() {
            finder.mark(&[&own[..], &f.shared].concat());
        }
        let before: Vec<[usize; 2]> = own.iter().filter_map(|n| taken.get(n).copied()).collect();
        for pair in &before {
            finder.mark(&[pair[0], pair[1], f.up, f.down]);
        }
        if before.is_empty() {
            taken.extend(own.map(|n| (n, own)));
            pairs.insert(f.up, f.down);
        }
    }
    Limits {
        pairs,
        vague: finder.vague,
    }
}
