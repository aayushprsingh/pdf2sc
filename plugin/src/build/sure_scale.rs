//! Is the scale of a view sure? Only then a length can be measured from its lines (#201): two sizes or more of this view agree
//! with each other, and one of them runs the same way.
//! Provenance: original code; plane geometry. The rules are docs/decisions/201-assumed.md.

use super::Given;
use super::page::{View, near};
use super::true_scale::{Compared, LIMIT, all, longest};

/// What the sizes of a view say about its scale.
#[derive(Clone, Debug, PartialEq)]
pub enum Scale {
    Sure(Sure),
    /// The sizes say so, or there is something else against it, in words for behind "But".
    Wrong(String),
    /// Too little to compare with, in the same way.
    Unknown(String),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sure {
    /// How many mm of the part a point of the page is.
    by: f64,
    /// Points: the longest size that says so.
    longest: f64,
    /// Whether a size runs along the paper's x, and its y.
    along: [bool; 2],
}

impl Sure {
    /// So many points in mm, and by how much that can be off.
    pub fn measure(&self, points: f64) -> [f64; 2] {
        [
            points * self.by,
            LIMIT * self.by * (1.0 + points / self.longest),
        ]
    }

    /// Whether a size of this view runs the same way. `None`: a round, which needs both.
    pub fn runs(&self, k: Option<usize>) -> bool {
        k.map_or(self.along == [true; 2], |k| self.along[k])
    }
}

/// `sizes`: all that the drawing gives, also those for reference.
pub fn scale_of(v: &View, sizes: &[&Given]) -> Scale {
    let all = all(v, sizes);
    // A number with a second reading may have been read by the length of its line: it cannot prove that line.
    let witnesses = || all.iter().filter(|c| c.given.one_reading);
    let no_size = || Scale::Unknown(format!("no size at {} says its scale", v.called()));
    let Some(first) = longest(witnesses()).or_else(|| longest(all.iter())) else {
        return no_size();
    };
    let by = first.mm / first.points;
    for c in &all {
        let slip = LIMIT * (1.0 + c.points / first.points);
        if !near(c.points * by, c.mm, slip * by) {
            let why = format!(
                "{} and {} are not drawn in one scale in {}",
                first.given.name(),
                c.given.name(),
                v.called()
            );
            return Scale::Wrong(why);
        }
    }
    if witnesses().next().is_none() {
        return no_size();
    }
    let same = |c: &Compared| {
        let ends = (0..2).all(|i| near(c.ends[i], first.ends[i], 1.0));
        ends && c.along == first.along && near(c.points, first.points, 1.0)
    };
    if witnesses().all(same) {
        let why = format!(
            "only {} says the scale of {}",
            first.given.name(),
            v.called()
        );
        return Scale::Unknown(why);
    }
    Scale::Sure(Sure {
        by,
        longest: first.points,
        along: [0, 1].map(|k| witnesses().any(|c| c.along[k])),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::file::Kind;

    fn length(size: usize, value: f64, points: [[f64; 2]; 2]) -> Given {
        Given {
            value,
            points: points.to_vec(),
            ..Given::new(size, Kind::Length)
        }
    }

    /// 100 by 50 points, with a line at 40 from the left.
    fn view() -> View {
        let corners = [[0.0, 0.0], [100.0, 0.0], [100.0, 50.0], [0.0, 50.0]];
        let mut lines: Vec<_> = (0..4).map(|i| (corners[i], corners[(i + 1) % 4])).collect();
        lines.push(([40.0, 0.0], [40.0, 50.0]));
        View::new(lines, &[])
    }

    fn scale(sizes: &[Given]) -> Scale {
        scale_of(&view(), &sizes.iter().collect::<Vec<_>>())
    }

    fn wide(value: f64) -> Given {
        length(0, value, [[0.0, -9.0], [100.0, -9.0]])
    }

    fn part(value: f64) -> Given {
        length(1, value, [[0.0, -5.0], [40.0, -5.0]])
    }

    fn high(value: f64) -> Given {
        length(2, value, [[-9.0, 0.0], [-9.0, 50.0]])
    }

    #[test]
    fn sizes_that_agree_say_the_scale_along_the_ways_that_they_run() {
        let Scale::Sure(s) = scale(&[wide(200.0), part(80.0)]) else {
            panic!("two agree");
        };
        assert!(s.runs(Some(0)) && !s.runs(Some(1)) && !s.runs(None));
        assert_eq!(s.measure(25.0)[0], 50.0);
        let Scale::Sure(s) = scale(&[wide(200.0), high(100.0)]) else {
            panic!("two agree");
        };
        assert!(s.runs(None));
    }

    #[test]
    fn one_size_alone_proves_nothing_also_when_it_stands_there_twice() {
        let is_unknown = |sizes: &[Given]| matches!(scale(sizes), Scale::Unknown(_));
        assert!(is_unknown(&[]));
        assert!(is_unknown(&[wide(200.0)]));
        assert!(is_unknown(&[wide(200.0), wide(200.0)]));
    }

    #[test]
    fn a_size_that_does_not_fit_its_lines_says_that_the_scale_is_wrong() {
        let is_wrong = |sizes: &[Given]| matches!(scale(sizes), Scale::Wrong(_));
        assert!(is_wrong(&[wide(200.0), part(81.0)]));
        // Stretched: 100 points are 200 mm one way, and 50 points are 104 mm the other way.
        assert!(is_wrong(&[wide(200.0), high(104.0)]));
        // 0.2 points of the paper are 0.4 mm of this part, and a little more for the long one.
        assert!(!is_wrong(&[wide(200.0), part(80.4)]));
        assert!(is_wrong(&[wide(200.0), part(80.7)]));
    }

    #[test]
    fn what_was_measured_or_can_be_read_in_two_ways_is_no_witness() {
        let is_unknown = |sizes: &[Given]| matches!(scale(sizes), Scale::Unknown(_));
        let mut other = part(80.0);
        other.one_reading = false;
        assert!(is_unknown(&[wide(200.0), other.clone()]));
        // But when it does not fit, that counts.
        other.value = 90.0;
        assert!(matches!(
            scale(&[wide(200.0), other.clone()]),
            Scale::Wrong(_)
        ));
        let mut both = wide(200.0);
        both.one_reading = false;
        assert!(matches!(scale(&[both, other]), Scale::Wrong(_)));
        let mut own = part(80.0);
        own.measured = true;
        assert!(is_unknown(&[wide(200.0), own]));
    }
}
