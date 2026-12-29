//! Gives each number its place: the evidence is weighed for all numbers together, and the second best place is kept with its margin.
//! Provenance: original code; the way is the textbook one of an assignment that is improved by exchanges.

use super::length::Measure;
use super::stand::{FAR, Stand};
use super::{Claim, Evidence, Length, Sort, Span, Tie, Unsure};

/// What a number costs that has no place, and one that is not as long as its line.
const NONE: f64 = 2.2;
const OFF: f64 = 1.4;
/// A second place that is no more than this worse is as good.
const MARGIN: f64 = 0.3;
const ROUNDS: usize = 30;

struct Option_ {
    span: usize,
    cost: f64,
    stand: Stand,
    length: Length,
    value: Option<f64>,
}

struct Table<'a> {
    claims: &'a [Claim],
    spans: &'a [Span],
    /// Of each number its places, the best first.
    all: Vec<Vec<Option_>>,
    /// Of each number the one that it has.
    has: Vec<Option<usize>>,
}

/// The number that has to leave its place, and the other place that it goes to, if there is one.
type Moved = (usize, Option<usize>);

impl Table<'_> {
    fn cost(&self, n: usize) -> f64 {
        self.has[n].map_or(NONE, |i| self.all[n][i].cost)
    }

    /// Who else has this place. The numbers of one callout share their leader.
    fn owners(&self, n: usize, span: usize) -> Vec<usize> {
        let mine = |o: &usize| {
            *o != n
                && !(self.claims[*o].block == self.claims[n].block && self.claims[n].sort.is_led())
                && self.has[*o].is_some_and(|i| {
                    let other = self.all[*o][i].span;
                    other == span || self.spans[other].is_same(&self.spans[span])
                })
        };
        (0..self.claims.len()).filter(mine).collect()
    }

    /// The cheapest place of a number that nobody has, but for `not`. `free`: this one becomes free.
    fn other(&self, n: usize, not: usize, free: Option<usize>) -> (f64, Option<usize>) {
        let same = |a: usize, b: usize| a == b || self.spans[a].is_same(&self.spans[b]);
        for (i, o) in self.all[n].iter().enumerate() {
            let is_free =
                free.is_some_and(|f| same(f, o.span)) || self.owners(n, o.span).is_empty();
            if !same(o.span, not) && is_free {
                return (o.cost, Some(i));
            }
        }
        (NONE, None)
    }

    /// What it costs all together when `n` takes the place `i`: its present owner goes to another one.
    fn move_to(&self, n: usize, i: usize) -> Option<(f64, Option<Moved>)> {
        let option = &self.all[n][i];
        match self.owners(n, option.span)[..] {
            [] => Some((option.cost, None)),
            [o] => {
                let free = self.has[n].map(|h| self.all[n][h].span);
                let (cost, to) = self.other(o, option.span, free);
                Some((option.cost + cost - self.cost(o), Some((o, to))))
            }
            _ => None,
        }
    }

    fn settle(&mut self) {
        let mut order: Vec<(f64, usize, usize)> = Vec::new();
        for (n, all) in self.all.iter().enumerate() {
            order.extend(all.iter().enumerate().map(|(i, o)| (o.cost, n, i)));
        }
        order.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (cost, n, i) in order {
            let span = self.all[n][i].span;
            if cost < NONE && self.has[n].is_none() && self.owners(n, span).is_empty() {
                self.has[n] = Some(i);
            }
        }
        for _ in 0..ROUNDS {
            let mut is_better = false;
            for n in 0..self.claims.len() {
                for i in 0..self.all[n].len() {
                    let Some((cost, moved)) = self.move_to(n, i).filter(|_| self.has[n] != Some(i))
                    else {
                        continue;
                    };
                    if cost + 1e-6 < self.cost(n) {
                        if let Some((o, to)) = moved {
                            self.has[o] = to;
                        }
                        self.has[n] = Some(i);
                        is_better = true;
                    }
                }
            }
            if !is_better {
                break;
            }
        }
    }

    /// The second best place, and how much worse all together is with it.
    fn next(&self, n: usize, mine: usize) -> Option<(usize, f64)> {
        let own = &self.all[n][mine];
        let others = self.all[n].iter().enumerate();
        others
            .filter(|(_, o)| !self.spans[o.span].is_same(&self.spans[own.span]))
            .filter_map(|(i, o)| Some((o.span, self.move_to(n, i)?.0 - own.cost)))
            .min_by(|a, b| a.1.total_cmp(&b.1))
    }

    fn unsure(&self, n: usize, mine: usize, next: Option<(usize, f64)>) -> Vec<Unsure> {
        let own = &self.all[n][mine];
        let mut out = Vec::new();
        // The same length twice in the neighbourhood: the length alone does not choose.
        let twice = || {
            let others = self.all[n].iter().filter(|o| o.length == Length::Fits);
            others
                .into_iter()
                .any(|o| !self.spans[o.span].is_same(&self.spans[own.span]))
        };
        let away = own.stand.cost >= FAR;
        if next.is_some_and(|x| x.1 < MARGIN) || (away && twice()) {
            out.push(Unsure::AsGood);
        }
        // It stands clearly better at a line that it does not fit, and that no other number has.
        let left = self.all[n].iter().any(|o| {
            o.stand.cost + 0.25 < own.stand.cost
                && o.length == Length::Off
                && !self.spans[o.span].through
                && self.owners(n, o.span).is_empty()
        });
        if away || left {
            out.push(Unsure::Away);
        }
        match own.length {
            Length::Fits => {}
            Length::Off => out.push(Unsure::Length),
            Length::Unknown => out.push(Unsure::NoLength),
        }
        if !self.claims[n].is_read {
            out.push(Unsure::Number);
        }
        out
    }
}

pub fn ties(
    claims: &[Claim],
    spans: &[Span],
    stands: &[Vec<Stand>],
    measure: &Measure,
) -> Vec<Tie> {
    let options = |n: usize| {
        let c = &claims[n];
        let one = |s: &Stand| {
            let (length, value) = measure.says(c, &spans[s.span]);
            // A number that only is near needs the length, and one that the length speaks against needs a good place.
            let may = s.cost < FAR || (length == Length::Fits && c.sort != Sort::Angle);
            let cost = s.cost + if length == Length::Off { OFF } else { 0.0 };
            may.then_some(Option_ {
                span: s.span,
                cost,
                stand: *s,
                length,
                value,
            })
        };
        let mut all: Vec<Option_> = stands[n].iter().filter_map(one).collect();
        all.sort_by(|a, b| a.cost.total_cmp(&b.cost));
        all.truncate(24);
        all
    };
    let mut table = Table {
        claims,
        spans,
        all: (0..claims.len()).map(options).collect(),
        has: vec![None; claims.len()],
    };
    table.settle();
    let mut out = Vec::new();
    for n in 0..claims.len() {
        let Some(mine) = table.has[n] else { continue };
        let own = &table.all[n][mine];
        let next = table.next(n, mine);
        let rival = (0..claims.len()).filter(|o| *o != n && claims[*o].block != claims[n].block);
        let rival = rival
            .flat_map(|o| &table.all[o])
            .any(|o| o.span == own.span && o.stand.cost < own.stand.cost);
        out.push(Tie {
            claim: n,
            span: own.span,
            evidence: Evidence {
                stands: own.stand.cost,
                length: own.length,
                turned_well: own.stand.turned_well,
                rival,
            },
            value: own.value,
            next,
            unsure: table.unsure(n, mine, next),
        });
    }
    out
}
