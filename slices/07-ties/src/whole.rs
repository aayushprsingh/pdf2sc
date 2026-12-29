//! The sheet as a whole: the numbers that ask for a place, the places, and the groups of views that have one scale. The
//! numbers and places that have nothing to do with each other are parts of their own, and each part is solved exactly for
//! each scale that is tried.
//! Provenance: original code.

use crate::assign::{Work, best};
use crate::drawn::Number;
use crate::places::Place;
use crate::scales::{Pair, decimals, fits};
use crate::stands::Stand;
use pdf2sc_sheet::Sort;

/// The witnesses of a tie as numbers that are added up. Standing is 0 to 1.
const LIES: f64 = 0.25;
const SORT: f64 = 0.25;
const FITS: f64 = 1.0;

/// Numbers and places that only have to do with each other.
#[derive(Clone, Debug, Default)]
pub struct Part {
    /// The numbers, by their numbers in the sheet.
    pub rows: Vec<usize>,
    /// The places.
    pub columns: Vec<usize>,
    /// The groups of views that its places are in.
    pub groups: Vec<usize>,
}

/// A scale for each group of views, in points for one unit; none where nothing says it.
pub type Scales = Vec<Option<f64>>;

pub struct Table<'a> {
    pub numbers: &'a [&'a Number],
    pub places: &'a [Place],
    pub stands: &'a [Vec<Stand>],
    /// Of each place the group of its view.
    pub group_of: Vec<Option<usize>>,
    pub parts: Vec<Part>,
}

/// Is it a number that something drawn in its view is as long as?
pub fn is_drawn(n: &Number) -> bool {
    let sort = matches!(n.reading.sort, Sort::Length | Sort::Diameter | Sort::Radius);
    sort && n.reading.value.is_some_and(|v| v > 0.0)
}

impl<'a> Table<'a> {
    pub fn new(
        numbers: &'a [&'a Number],
        places: &'a [Place],
        stands: &'a [Vec<Stand>],
        group_of: Vec<Option<usize>>,
    ) -> Self {
        // Numbers first, then places: what is joined by a stand is one part.
        let n = numbers.len();
        let mut of: Vec<usize> = (0..n + places.len()).collect();
        fn root(of: &mut [usize], mut i: usize) -> usize {
            while of[i] != i {
                of[i] = of[of[i]];
                i = of[i];
            }
            i
        }
        let asks: Vec<bool> = numbers.iter().map(|x| is_drawn(x)).collect();
        for (i, all) in stands.iter().enumerate().filter(|(i, _)| asks[*i]) {
            for s in all {
                let (a, b) = (root(&mut of, i), root(&mut of, n + s.place));
                of[a.max(b)] = a.min(b);
            }
        }
        let mut parts: Vec<(usize, Part)> = Vec::new();
        for i in (0..n).filter(|i| asks[*i] && !stands[*i].is_empty()) {
            let key = root(&mut of, i);
            match parts.iter_mut().find(|p| p.0 == key) {
                Some(p) => p.1.rows.push(i),
                None => parts.push((
                    key,
                    Part {
                        rows: vec![i],
                        ..Part::default()
                    },
                )),
            }
        }
        for (p, group) in group_of.iter().enumerate() {
            let key = root(&mut of, n + p);
            if let Some(part) = parts.iter_mut().find(|x| x.0 == key) {
                part.1.columns.push(p);
                if let Some(g) = group.filter(|g| !part.1.groups.contains(g)) {
                    part.1.groups.push(g);
                }
            }
        }
        Self {
            numbers,
            places,
            stands,
            group_of,
            parts: parts.into_iter().map(|p| p.1).collect(),
        }
    }

    fn value(&self, n: usize) -> f64 {
        self.numbers[n].reading.value.unwrap_or(0.0)
    }

    /// Does the number fit the place at these scales? None: no scale, or nothing with a length is drawn there.
    pub fn fits(&self, n: usize, place: usize, scales: &Scales) -> Option<bool> {
        let reading = &self.numbers[n].reading;
        let long = self.places[place].long(reading.sort)?;
        let scale = scales[self.group_of[place]?]?;
        let digits = decimals(&reading.text, reading.value.unwrap_or(0.0));
        Some(fits(self.value(n), digits, long, scale))
    }

    /// What the line of the place says for a number of this sort, in the unit of the numbers.
    pub fn line_says(&self, n: usize, place: usize, scales: &Scales) -> Option<f64> {
        let long = self.places[place].long(self.numbers[n].reading.sort)?;
        Some(long / scales[self.group_of[place]?]?)
    }

    /// The sum of the witnesses of a number at a place where it stands.
    pub fn weight(&self, n: usize, s: &Stand, scales: &Scales) -> f64 {
        let (place, sort) = (&self.places[s.place], self.numbers[n].reading.sort);
        let of_its_sort = !(place.is_round() && sort == Sort::Length);
        s.stands
            + if s.lies { LIES } else { 0.0 }
            + if of_its_sort { SORT } else { 0.0 }
            + if self.fits(n, s.place, scales) == Some(true) {
                FITS
            } else {
                0.0
            }
    }

    /// The numbers of a part that say the same as this one: they may change places, and nothing changes.
    pub fn same_as(&self, part: &Part, n: usize) -> Vec<usize> {
        let says = |i: usize| {
            let r = &self.numbers[i].reading;
            (r.sort, r.count, r.reference)
        };
        let same = |i: &usize| says(*i) == says(n) && (self.value(*i) - self.value(n)).abs() < 1e-9;
        part.rows.iter().copied().filter(same).collect()
    }

    /// The best places for the numbers of a part at these scales: for each row its place or none, and the sum.
    /// `without`: a number that may not take a place, nor a place that is the same. None: the steps are used up.
    pub fn solve(
        &self,
        part: &Part,
        scales: &Scales,
        without: &[(usize, usize)],
        work: &mut Work,
    ) -> Option<(Vec<Option<usize>>, f64)> {
        let barred = |n: usize, place: usize| {
            let is_it = |(m, p): &(usize, usize)| {
                *m == n && (place == *p || self.places[place].is_same(&self.places[*p]))
            };
            without.iter().any(is_it)
        };
        let column = |place: usize| part.columns.iter().position(|c| *c == place);
        let rows: Vec<Vec<(usize, f64)>> = part
            .rows
            .iter()
            .map(|n| {
                let free = self.stands[*n].iter().filter(|s| !barred(*n, s.place));
                free.filter_map(|s| Some((column(s.place)?, self.weight(*n, s, scales))))
                    .collect()
            })
            .collect();
        let (taken, sum) = best(&rows, part.columns.len(), work)?;
        let places = taken.iter().map(|c| c.map(|c| part.columns[c])).collect();
        Some((places, sum))
    }

    /// Each number of a group at each place where it stands and where something with a length is drawn.
    pub fn pairs(&self, group: usize) -> Vec<Pair> {
        let mut out = Vec::new();
        for (n, number) in self.numbers.iter().enumerate().filter(|(_, x)| is_drawn(x)) {
            for s in self.stands[n]
                .iter()
                .filter(|s| self.group_of[s.place] == Some(group))
            {
                if let Some(long) = self.places[s.place].long(number.reading.sort) {
                    out.push(Pair {
                        number: n,
                        value: self.value(n),
                        decimals: decimals(
                            &number.reading.text,
                            number.reading.value.unwrap_or(0.0),
                        ),
                        long,
                    });
                }
            }
        }
        out
    }
}
