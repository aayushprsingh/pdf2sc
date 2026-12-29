//! Slices 6 to 8 of the new way (#301): the statements of the reader go into the crate of the ties with the lines of the page
//! and the views, and what comes out is written back into the sizes of the reader, so that the outline and the check of the
//! plugin get the new places in the form that they know. The ties of the old reader are not looked at, and its doubts about
//! them are left behind: they are doubts of another slice 7, which this way does not ask.
//! Provenance: original code.

use super::doubt::Doubt;
use super::seen::{Seen, for_ties};
use super::{Stop, stop};
use pdf2sc_reader::sizes::{About, Doubt as Read, EndMark, Kind, Note, Size, Sizes};
use pdf2sc_sheet::{Area, Claim, Holds, Point, Reading, Shows, Slice, Sort};
use pdf2sc_ties::{Number, STEPS, Sheet, Solved, solve};

/// The steps that the ties of one sheet may take in the plugin: a tenth of what the crate allows on a desk, because a plugin
/// has one click's time. What is not proven then has its doubt.
pub const WORK: u64 = STEPS / 10;
/// Two marks nearer than this, in points, are one mark for the file.
const SAME: f64 = 0.05;

pub struct Tied {
    pub solved: Solved<Doubt>,
    /// Slice 4 in the seam type: first each size of the reader, then each of its notes.
    pub readings: Vec<Claim<Reading, Doubt>>,
    /// The sizes of the reader with the new places written in.
    pub sizes: Sizes,
}

fn area_of(corners: &[Point; 4]) -> Area {
    let side = |i: usize, most: bool| {
        let all = corners.iter().map(|c| c[i]);
        if most {
            all.fold(f64::MIN, f64::max)
        } else {
            all.fold(f64::MAX, f64::min)
        }
    };
    Area::of([side(0, false), side(1, false), side(0, true), side(1, true)])
}

/// How the words are turned, in degrees against the clock: the first two corners lie along them, and y goes down on the page.
fn turn_of(corners: &[Point; 4]) -> f64 {
    let (dx, dy) = (corners[1][0] - corners[0][0], corners[1][1] - corners[0][1]);
    if dx.hypot(dy) < 1e-9 {
        return 0.0;
    }
    (-dy).atan2(dx).to_degrees()
}

/// A doubt of the old reader about where a size stands. The new ties say that anew.
fn is_of_old_ties(doubt: &Read) -> bool {
    matches!(
        doubt,
        Read::NotJoined
            | Read::DoesNotFit
            | Read::AsNear
            | Read::OnlyFits
            | Read::Pushed
            | Read::Twin
            | Read::OtherCircle
            | Read::Circles { .. }
            | Read::Near(_)
            | Read::NearBoth(_)
    )
}

fn reading(run: usize, sort: Sort, text: &str, value: Option<f64>, count: u32) -> Reading {
    Reading {
        run,
        sort,
        text: text.to_string(),
        value,
        limits: None,
        count,
        counted: false,
        reference: false,
        unit: None,
        holds: Holds::Here,
    }
}

fn claim(reading: Reading, corners: &[Point; 4], doubts: &[Read]) -> Claim<Number, Doubt> {
    let mut claim = Claim::only(Number {
        reading,
        area: area_of(corners),
        turn: turn_of(corners),
    });
    for doubt in doubts.iter().filter(|d| !is_of_old_ties(d)) {
        claim.doubt(Slice::Statements, Doubt::Reader(doubt.clone()));
    }
    claim
}

fn of_size(run: usize, s: &Size) -> Claim<Number, Doubt> {
    let sort = match s.kind {
        Kind::Length => Sort::Length,
        Kind::Diameter => Sort::Diameter,
        Kind::Radius => Sort::Radius,
        Kind::Angle => Sort::Angle,
    };
    let mut one = reading(run, sort, &s.text, s.value, s.count);
    one.limits = s.tolerance.map(|t| [t.upper, t.lower]);
    one.counted = s.counted;
    one.reference = s.reference;
    claim(one, &s.corners, &s.doubts)
}

fn of_note(run: usize, n: &Note) -> Claim<Number, Doubt> {
    let sort = match n.about {
        About::Thread => Sort::Thread,
        About::Depth => Sort::Depth,
        About::Other => Sort::Other,
    };
    claim(
        reading(run, sort, &n.text, None, n.count),
        &n.corners,
        &n.doubts,
    )
}

/// Three places on a round, as the reader gives a round to the builder.
fn on_round(middle: Point, radius: f64) -> Vec<Point> {
    vec![
        [middle[0] + radius, middle[1]],
        [middle[0], middle[1] + radius],
        [middle[0] - radius, middle[1]],
    ]
}

/// Writes the place that the new ties give into a size of the reader.
fn written(size: &mut Size, solved: &Solved<Doubt>, n: usize) {
    let tie = solved.ties[n].value();
    let place = tie.span.and_then(|p| solved.places.get(p));
    size.doubts.retain(|d| !is_of_old_ties(d));
    let before = std::mem::take(&mut size.points);
    size.fits = tie.fits;
    // The file takes two marks for a length and three places on a round for a diameter or a radius. A diameter between two
    // lines, as in the side view of a turned part, is the round across them, as the reader gives it.
    let is_round = matches!(size.kind, Kind::Diameter | Kind::Radius);
    size.points = match (size.kind, place.map(|p| (p.span.shows, p.tips))) {
        // A place whose two ends are one spot ties nothing that the file could hold: the size stays without marks.
        (Kind::Length, Some((Shows::Length, [p, q]))) if apart(p, q) => vec![p, q],
        (Kind::Length, Some((Shows::Length, _))) => Vec::new(),
        (Kind::Diameter, Some((Shows::Length, [p, q]))) => {
            let middle = [(p[0] + q[0]) / 2.0, (p[1] + q[1]) / 2.0];
            let across = [
                middle[0] - (p[1] - middle[1]),
                middle[1] + (p[0] - middle[0]),
            ];
            if apart(p, q) {
                vec![p, across, q]
            } else {
                Vec::new()
            }
        }
        (_, Some((Shows::Round { middle, radius }, _))) if is_round => on_round(middle, radius),
        _ => Vec::new(),
    };
    let is_same_round = match place.map(|p| p.span.shows) {
        Some(Shows::Round { middle, radius }) => {
            let on = |p: &Point| ((p[0] - middle[0]).hypot(p[1] - middle[1]) - radius).abs() < 0.5;
            before.len() == 3 && before.iter().all(on)
        }
        _ => false,
    };
    if !is_same_round {
        size.alike.clear();
    }
}

/// Two ends that the file can tell apart.
fn apart(p: Point, q: Point) -> bool {
    (p[0] - q[0]).hypot(p[1] - q[1]) > SAME
}

/// The scale that most ties of the sheet fit, in units of the numbers for one point of the page.
fn most(solved: &Solved<Doubt>) -> Option<f64> {
    let mut count = vec![0usize; solved.scales.len()];
    for tie in &solved.ties {
        let view = tie.value().span.and_then(|p| solved.places.get(p));
        if let Some(view) = view.and_then(|p| p.span.view).filter(|v| *v < count.len()) {
            count[view] += 1;
        }
    }
    let known = (0..count.len()).filter(|v| solved.scales[*v].value().is_some());
    let best = known.max_by_key(|v| (count[*v], std::cmp::Reverse(*v)))?;
    *solved.scales[best].value()
}

/// `sizes`: what the reader read. `marks`: the end marks that it found. `fills`: the filled shapes of the page.
pub fn tied(
    sizes: &Sizes,
    seen: &Seen,
    marks: &[EndMark],
    fills: &[Vec<Point>],
) -> Result<Tied, Stop> {
    let count = sizes.sizes.len();
    let of_sizes = sizes.sizes.iter().enumerate().map(|(i, s)| of_size(i, s));
    let of_notes = sizes.notes.iter().enumerate();
    let of_notes = of_notes.map(|(i, n)| of_note(count + i, n));
    let numbers: Vec<Claim<Number, Doubt>> = of_sizes.chain(of_notes).collect();
    let readings = numbers.iter().cloned();
    let readings = readings.map(|c| c.map(|n| n.reading)).collect();
    let said = sizes.scale.per_words.filter(|p| *p > 0.0 && p.is_finite());
    let sheet = Sheet {
        drawn: for_ties(seen, marks, fills),
        numbers,
        views: seen.claims.clone(),
        said: said.map(|p| 1.0 / p).into_iter().collect(),
    };
    let solved = solve(&sheet, WORK).map_err(|no| stop(Slice::Places, &no.0))?;
    let mut new = sizes.clone();
    for (n, size) in new.sizes.iter_mut().enumerate() {
        written(size, &solved, n);
    }
    if let Some(scale) = most(&solved) {
        new.scale.per_point = Some(scale);
    }
    new.bare.clear();
    for place in &solved.bare {
        if let Some(p) = solved.places.get(*place) {
            new.bare.push(p.tips);
        }
    }
    Ok(Tied {
        solved,
        readings,
        sizes: new,
    })
}
