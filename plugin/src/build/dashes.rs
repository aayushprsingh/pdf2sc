//! Dashed lines that a file has as single short strokes in one pen of their own (#201): many programs write each dash as a line
//! by itself. A pen that draws nothing else is that of the hidden lines, and its dashes are put together to whole lines and rounds.
//! Provenance: original code; plane geometry. The rule is docs/decisions/201-dashes.md.

use super::page::{Arc, Group, Line, MOST, P, dist, near};
use super::strokes::fit;
use super::work;
use std::collections::BTreeMap;
use std::f64::consts::{PI, TAU};

/// Points: one stroke ends where the next one begins.
const MEET: f64 = 0.05;
/// Points: a longer gap is none between two dashes.
const GAP: f64 = 6.0;
/// Points: a shorter stroke does not say which way it goes, because the places of a file are rounded.
const SHORT: f64 = 1.0;
/// The cosine of 30 degrees: a line goes on so far aslant, and no more.
const AHEAD: f64 = 0.866;
/// Points: how far the places of the dashes may be beside their line or round.
const OFF: f64 = 0.3;
/// So many dashes between two gaps say how long a dash is.
const LEAST: usize = 3;
/// So many times as long as the usual dash between the gaps of its row, a dash at the end of the row is the long one of a middle line.
const OUTER: f64 = 1.75;
/// The share of these dashes that are equally long, by a quarter more or less, and the share of the pen that is dashes.
const EQUAL: f64 = 0.7;
const ALL: f64 = 0.9;

/// The way of a stroke, from end to end.
fn way(a: P, b: P) -> [f64; 2] {
    let long = dist(a, b).max(1e-9);
    [(b[0] - a[0]) / long, (b[1] - a[1]) / long]
}

fn dot(a: [f64; 2], b: [f64; 2]) -> f64 {
    a[0] * b[0] + a[1] * b[1]
}

/// Strokes that go on from one to the next, each with its places in their order.
struct Row {
    strokes: Vec<usize>,
    /// The places of all strokes, and how long each piece between two gaps is.
    places: Vec<P>,
    dashes: Vec<f64>,
    closed: bool,
}

/// The ends of strokes by their place, so that each is compared only with those around it (#288).
struct Near(BTreeMap<[i64; 2], Vec<usize>>);

impl Near {
    /// As wide as the farthest that is asked for: then all of it lies in a cell or in one beside it.
    fn cell(p: P) -> [i64; 2] {
        p.map(|v| (v / GAP).floor() as i64)
    }

    fn new(ends: impl Iterator<Item = P>) -> Self {
        let mut cells: BTreeMap<_, Vec<usize>> = BTreeMap::new();
        for (e, p) in ends.enumerate() {
            cells.entry(Self::cell(p)).or_default().push(e);
        }
        Near(cells)
    }

    /// All that can be nearer than `GAP`, in their order: of two that are equally near, the first one counts.
    fn around(&self, p: P) -> Vec<usize> {
        let [x, y] = Self::cell(p);
        let beside = |v: i64| [v.saturating_sub(1), v, v.saturating_add(1)];
        let cells = beside(x)
            .into_iter()
            .flat_map(|x| beside(y).map(|y| [x, y]));
        let ends = cells.filter_map(|cell| self.0.get(&cell)).flatten();
        let mut out: Vec<usize> = ends.copied().collect();
        out.sort_unstable();
        out.dedup();
        work::compared(out.len());
        out
    }
}

/// The strokes of one pen. The end 2n is the first one of stroke n, and 2n + 1 its last one.
struct Strokes {
    all: Vec<Vec<P>>,
    /// The end that each end goes on at, and whether a gap is between them.
    next: Vec<Option<(usize, bool)>>,
}

impl Strokes {
    fn new(group: &Group) -> Self {
        let arc = |c: &Arc| {
            let n = (c.sweep / 0.2).ceil().max(1.0) as u32;
            let at = |i: u32| c.at(c.sweep * f64::from(i) / f64::from(n));
            (0..=n).map(at).collect()
        };
        let lines = group.lines.iter().map(|(a, b)| vec![*a, *b]);
        let mut out = Strokes {
            all: lines.chain(group.arcs.iter().map(arc)).collect(),
            next: Vec::new(),
        };
        let ends = 0..2 * out.all.len();
        let near = Near::new(ends.clone().map(|e| out.end(e)));
        let touch: Vec<Vec<usize>> = ends
            .clone()
            .map(|e| {
                let at = |f: &usize| *f != e && dist(out.end(e), out.end(*f)) < MEET;
                near.around(out.end(e)).into_iter().filter(at).collect()
            })
            .collect();
        // Where three strokes meet, or two of them at a corner, a line ends.
        let nearest = |e: usize| {
            let free = near.around(out.end(e)).into_iter();
            let free = free.filter(|f| touch[*f].is_empty() && f / 2 != e / 2);
            let far = |f: &usize| dist(out.end(e), out.end(*f));
            let gaps = free.filter(|f| far(f) < GAP && out.goes_on(e, *f, true));
            gaps.min_by(|f, g| far(f).total_cmp(&far(g)))
        };
        let gaps: Vec<Option<usize>> = ends
            .clone()
            .map(|e| touch[e].is_empty().then(|| nearest(e)).flatten())
            .collect();
        let next = |e: usize| match touch[e][..] {
            [] => gaps[e].filter(|f| gaps[*f] == Some(e)).map(|f| (f, true)),
            // `f` may touch one more than `e` does. Only when each touches just the other, a walk comes back to where it began.
            [f] if f / 2 != e / 2 && touch[f].len() == 1 && out.goes_on(e, f, false) => {
                Some((f, false))
            }
            _ => None,
        };
        out.next = ends.clone().map(next).collect();
        out
    }

    fn end(&self, e: usize) -> P {
        let places = &self.all[e / 2];
        places[if e.is_multiple_of(2) {
            0
        } else {
            places.len() - 1
        }]
    }

    fn long(&self, n: usize) -> f64 {
        self.all[n].windows(2).map(|p| dist(p[0], p[1])).sum()
    }

    /// The way that a stroke has where it leaves itself at this end. None when it is too short to say.
    fn out(&self, e: usize) -> Option<[f64; 2]> {
        let places = &self.all[e / 2];
        let from = if e.is_multiple_of(2) {
            1
        } else {
            places.len() - 2
        };
        (self.long(e / 2) >= SHORT).then(|| way(places[from], self.end(e)))
    }

    /// Whether the line goes on at `f` when it leaves at `e`.
    fn goes_on(&self, e: usize, f: usize, gap: bool) -> bool {
        let ahead = |a: Option<[f64; 2]>, b: Option<[f64; 2]>| {
            a.zip(b).is_none_or(|(a, b)| dot(a, b) > AHEAD)
        };
        let (out, into) = (self.out(e), self.out(f).map(|w| [-w[0], -w[1]]));
        let across = gap.then(|| way(self.end(e), self.end(f)));
        ahead(out, into) && ahead(out, across) && ahead(into, across)
    }

    fn rows(&self) -> Vec<Row> {
        let mut used = vec![false; self.all.len()];
        let mut out = Vec::new();
        for n in 0..self.all.len() {
            if used[n] {
                continue;
            }
            // Back to where it begins, or once around.
            let (mut first, mut closed) = (2 * n, false);
            while let Some((e, _)) = self.next[first] {
                first = e ^ 1;
                if first == 2 * n {
                    closed = true;
                    break;
                }
            }
            let mut row = Row {
                strokes: Vec::new(),
                places: Vec::new(),
                dashes: vec![0.0],
                closed,
            };
            let mut at = first;
            loop {
                let stroke = at / 2;
                used[stroke] = true;
                row.strokes.push(stroke);
                if at.is_multiple_of(2) {
                    row.places.extend(&self.all[stroke]);
                } else {
                    row.places.extend(self.all[stroke].iter().rev());
                }
                if let Some(last) = row.dashes.last_mut() {
                    *last += self.long(stroke);
                }
                match self.next[at ^ 1] {
                    Some((e, gap)) if !used[e / 2] => {
                        if gap {
                            row.dashes.push(0.0);
                        }
                        at = e;
                    }
                    _ => break,
                }
            }
            out.push(row);
        }
        out
    }
}

/// The one in the middle, by length.
fn usual(dashes: &[f64]) -> Option<f64> {
    let mut all = dashes.to_vec();
    all.sort_by(f64::total_cmp);
    all.get(all.len() / 2).copied()
}

impl Row {
    /// The dashes between two gaps.
    fn inner(&self) -> &[f64] {
        let last = self.dashes.len().saturating_sub(1).max(1);
        self.dashes.get(1..last).unwrap_or(&[])
    }

    /// Long, short, long: also where a middle line is so short that no long stroke stands between two gaps.
    fn is_middle(&self) -> bool {
        let ends = [self.dashes.first(), self.dashes.last()];
        let long = |by: f64| ends.iter().flatten().any(|d| **d > OUTER * by);
        usual(self.inner()).is_some_and(long)
    }

    fn line(&self) -> Option<Line> {
        let (a, b) = (*self.places.first()?, *self.places.last()?);
        let along = way(a, b);
        let on = |p: &P| (along[0] * (p[1] - a[1]) - along[1] * (p[0] - a[0])).abs() < OFF;
        (!self.closed && self.places.iter().all(on)).then_some((a, b))
    }

    fn round(&self) -> Option<Arc> {
        let (centre, radius) = fit(&self.places)?;
        let on = |p: &P| near(dist(*p, centre), radius, OFF.min(radius / 10.0));
        if !self.places.iter().all(on) {
            return None;
        }
        let angle = |p: &P| (p[1] - centre[1]).atan2(p[0] - centre[0]);
        let turns = self.places.windows(2);
        let turn: f64 = turns
            .map(|p| (angle(&p[1]) - angle(&p[0]) + PI).rem_euclid(TAU) - PI)
            .sum();
        let (first, last) = (self.places.first()?, self.places.last()?);
        Some(Arc {
            centre,
            radius,
            from: angle(if turn > 0.0 { first } else { last }),
            sweep: if self.closed {
                TAU
            } else {
                turn.abs().min(TAU)
            },
            id: 0,
            other: None,
        })
    }
}

/// Whether these rows are dashed lines, and hardly anything else is there: the long and short strokes of a middle line are not
/// equally long, and an outline or a dimension line has no gaps. With one middle line, the pen draws more than hidden lines.
fn are_dashes(rows: &[Row]) -> bool {
    let inner: Vec<f64> = rows.iter().flat_map(Row::inner).copied().collect();
    let Some(usual) = usual(&inner).filter(|_| inner.len() >= LEAST) else {
        return false;
    };
    if rows.iter().any(Row::is_middle) {
        return false;
    }
    let equal = inner.iter().filter(|d| near(**d, usual, usual / 4.0));
    let long = |r: &Row| r.dashes.iter().sum::<f64>();
    let whole: f64 = rows.iter().map(long).sum();
    let dashed: f64 = rows.iter().filter(|r| r.dashes.len() > 1).map(long).sum();
    equal.count() as f64 >= EQUAL * inner.len() as f64 && dashed >= ALL * whole
}

/// Makes hidden lines of the pens that draw only dashes, each narrower than another one.
pub fn put_together(groups: &mut [Group]) {
    let whole = groups.iter().filter(|g| !g.dash);
    let widest = whole.map(|g| g.width).fold(0.0, f64::max);
    for group in groups.iter_mut().filter(|g| !g.dash && g.width < widest) {
        let many = group.lines.len() + group.arcs.len();
        if !(LEAST..=MOST).contains(&many) || group.arcs.iter().any(Arc::whole) {
            continue;
        }
        let strokes = Strokes::new(group);
        let rows = strokes.rows();
        if !are_dashes(&rows) {
            continue;
        }
        let (mut lines, mut arcs) = (Vec::new(), Vec::new());
        for row in rows {
            match (row.line(), row.round()) {
                (Some(line), _) => lines.push(line),
                (None, Some(arc)) => arcs.push(arc),
                // A bent line that is no round stays in its pieces.
                _ => row.strokes.iter().for_each(|n| {
                    let places = strokes.all[*n].windows(2);
                    lines.extend(places.map(|p| (p[0], p[1])));
                }),
            }
        }
        for (id, arc) in arcs.iter_mut().enumerate() {
            arc.id = id;
        }
        (group.dash, group.lines, group.arcs) = (true, lines, arcs);
    }
}
