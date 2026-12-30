//! The 14 symbols of a tolerance frame (#111), and which of them a drawn sign is. The strokes of the sign are laid over strokes that
//! are drawn here for each symbol, in the forms that programs give it. Both have to cover each other, nothing may be left over, and
//! no second symbol may be nearly as like: else it is not known, and never a guess.
//! Provenance: port of `web/page/symbols.js`, of this repository. The names are those of ASME Y14.5 and ISO 1101; the comparison is
//! textbook, the distance of two sets of points, both ways.

use super::geometry::box_of;
use crate::shapes::{Point, distance};
use std::collections::HashMap;

pub type Strokes = Vec<Vec<Point>>;

const SYMBOLS: &str = "⏤⏥○⌭⌒⌓∠⟂∥⌖◎⌯↗⌰";
/// Other letters of a font that are drawn in the same way.
const SAME: [(&str, char); 6] = [
    ("⊥", '⟂'),
    ("◯", '○'),
    ("⌾", '◎'),
    ("//", '∥'),
    ("⫽", '∥'),
    ("▱", '⏥'),
];

/// Between two points, of the size of the sign.
const STEP: f64 = 0.025;
/// So far apart may the two be at most places, and at every place.
const NEAR: f64 = 0.06;
const FAR: f64 = 0.13;
/// So many times as far away has the next symbol to be.
const CLEAR: f64 = 1.4;
/// No symbol has so many points.
const MOST: usize = 4000;

pub fn symbol_of(text: &str) -> Option<char> {
    let mut letters = text.chars();
    match (letters.next(), letters.next()) {
        (Some(one), None) if SYMBOLS.contains(one) => Some(one),
        _ => SAME.iter().find(|s| s.0 == text).map(|s| s.1),
    }
}

fn round(r: f64, from: f64, to: f64) -> Vec<Point> {
    let at = |i: i32| (from + (to - from) * f64::from(i) / 40.0).to_radians();
    let all = (0..=40).map(|i| [r * at(i).cos(), r * at(i).sin()]);
    all.collect()
}

fn whole(r: f64) -> Vec<Point> {
    round(r, 0.0, 360.0)
}

fn level(x0: f64, x1: f64, y: f64) -> Vec<Point> {
    vec![[x0, y], [x1, y]]
}

/// From one end to the other of a line through the middle, `lean` degrees over the level.
fn turned(lean: f64, from: f64, to: f64) -> Vec<Point> {
    let (sin, cos) = lean.to_radians().sin_cos();
    [from, to].map(|t| [t * cos, t * sin]).to_vec()
}

#[derive(Clone, Copy)]
enum Head {
    Open,
    Closed,
    Filled,
}

const HEADS: [Head; 3] = [Head::Open, Head::Closed, Head::Filled];

/// A runout arrow from (x, 0), `lean` degrees over the level.
fn arrow(x: f64, lean: f64, head: f64, form: Head) -> Strokes {
    let a = lean.to_radians();
    let (from, tip) = ([x, 0.0], [x + a.cos(), a.sin()]);
    let [p, q] = [a - 0.35, a + 0.35].map(|b| [tip[0] - head * b.cos(), tip[1] - head * b.sin()]);
    let back = super::geometry::middle(p, q);
    match form {
        Head::Open => vec![vec![from, tip], vec![p, tip, q]],
        Head::Closed => vec![vec![from, back], vec![p, tip, q, p]],
        Head::Filled => vec![vec![from, tip], vec![p, tip, q, p]],
    }
}

fn each(a: &[f64], b: &[f64]) -> Vec<(f64, f64)> {
    let all = a.iter().flat_map(|x| b.iter().map(|y| (*x, *y)));
    all.collect()
}

/// Half a round, or a little less on two short sides.
fn surfaces() -> Vec<Strokes> {
    let mut out = vec![
        vec![round(1.0, 0.0, 180.0), level(-1.0, 1.0, 0.0)],
        vec![round(1.0, 20.0, 160.0), level(-0.94, 0.94, 0.342)],
    ];
    for cut in [10.0_f64, 22.0] {
        let (y, x) = cut.to_radians().sin_cos();
        let sides = vec![[-x, y], [-x, 0.0], [x, 0.0], [x, y]];
        out.push(vec![round(1.0, cut, 180.0 - cut), sides]);
    }
    out
}

fn cylinders() -> Vec<Strokes> {
    let mut out = Vec::new();
    for shift in [0.0, 0.35] {
        for (lean, long) in each(&[50.0, 60.0, 70.0], &[1.0, 1.35, 1.65]) {
            let (sin, cos) = lean.to_radians().sin_cos();
            let side = |s: f64| {
                let ends = [s * shift - long, s * shift + long];
                ends.map(|t| [s * sin + t * cos, t * sin - s * cos])
                    .to_vec()
            };
            out.push(vec![whole(1.0), side(-1.0), side(1.0)]);
        }
    }
    out
}

fn runouts() -> [Vec<Strokes>; 2] {
    let (mut one, mut two) = (Vec::new(), Vec::new());
    for form in HEADS {
        for (lean, head) in each(&[40.0, 45.0, 52.0, 60.0], &[0.25, 0.35, 0.48]) {
            one.push(arrow(0.0, lean, head, form));
        }
        for (lean, apart) in each(&[45.0, 52.0, 60.0], &[0.45, 0.6, 0.8]) {
            for head in [0.25, 0.38] {
                let mut both = arrow(0.0, lean, head, form);
                both.extend(arrow(apart, lean, head, form));
                both.push(level(0.0, apart, 0.0));
                two.push(both);
            }
        }
    }
    [one, two]
}

fn flats() -> Vec<Strokes> {
    let mut out = Vec::new();
    for wide in [1.0, 1.35] {
        for (lean, high) in each(&[0.3, 0.45, 0.6], &[0.45, 0.6, 0.75]) {
            let x = lean * high;
            let corners = [[0.0, 0.0], [wide, 0.0], [wide + x, high], [x, high]];
            out.push(vec![[corners.as_slice(), &[[0.0, 0.0]]].concat()]);
        }
    }
    out
}

fn angles() -> Vec<Strokes> {
    let all = each(&[25.0, 30.0, 37.0, 45.0], &[0.85, 1.0, 1.15]).into_iter();
    let one = |(lean, long): (f64, f64)| {
        let (sin, cos) = lean.to_radians().sin_cos();
        vec![vec![[1.0, 0.0], [0.0, 0.0], [long * cos, long * sin]]]
    };
    all.map(one).collect()
}

fn parallels() -> Vec<Strokes> {
    let all = each(&[55.0, 60.0, 68.0], &[0.25, 0.35, 0.45, 0.55]).into_iter();
    let one = |(lean, apart): (f64, f64)| {
        let (sin, cos) = lean.to_radians().sin_cos();
        vec![
            vec![[0.0, 0.0], [cos, sin]],
            vec![[apart, 0.0], [apart + cos, sin]],
        ]
    };
    all.map(one).collect()
}

fn symmetries() -> Vec<Strokes> {
    let all = each(&[0.45, 0.6, 0.7], &[0.2, 0.28, 0.36]).into_iter();
    let one = |(short, apart): (f64, f64)| {
        let own = |y| level(-short / 2.0, short / 2.0, y);
        vec![level(-0.5, 0.5, 0.0), own(apart), own(-apart)]
    };
    all.map(one).collect()
}

/// Each symbol in the forms that programs give it: strokes, y up, in any size.
fn forms() -> Vec<(char, Strokes)> {
    let [one, two] = runouts();
    let bows = [0.0, 12.0, 25.0].map(|cut| vec![round(1.0, cut, 180.0 - cut)]);
    let post = |high| vec![level(-0.5, 0.5, 0.0), vec![[0.0, 0.0], [0.0, high]]];
    let cross = |l: f64| vec![whole(1.0), level(-l, l, 0.0), vec![[0.0, -l], [0.0, l]]];
    let all = [
        ('⏤', vec![vec![level(0.0, 1.0, 0.0)]]),
        ('⏥', flats()),
        ('○', vec![vec![whole(1.0)]]),
        ('⌭', cylinders()),
        ('⌒', bows.to_vec()),
        ('⌓', surfaces()),
        ('∠', angles()),
        ('⟂', [0.6, 0.75, 0.9, 1.05].map(post).to_vec()),
        ('∥', parallels()),
        ('⌖', [1.25, 1.5, 1.75, 2.0].map(cross).to_vec()),
        (
            '◎',
            [0.45, 0.55, 0.65, 0.75]
                .map(|r| vec![whole(1.0), whole(r)])
                .to_vec(),
        ),
        ('⌯', symmetries()),
        ('↗', one),
        ('⌰', two),
    ];
    let all = all.into_iter();
    all.flat_map(|(sign, forms)| forms.into_iter().map(move |f| (sign, f)))
        .collect()
}

/// Signs that look like one of them and are none: a stroke, a diameter, a box, a counterbore, a countersink, a depth, equal lines.
fn others() -> Vec<Strokes> {
    let strokes = [30.0, 45.0, 60.0, 75.0].map(|lean| vec![turned(lean, 0.0, 1.0)]);
    let mut out = strokes.to_vec();
    let slashed = each(&[45.0, 55.0, 65.0], &[1.0, 1.3, 1.6]).into_iter();
    out.extend(slashed.map(|(lean, long)| vec![whole(1.0), turned(lean, -long, long)]));
    for high in [0.4, 0.6, 1.0] {
        let [a, b, c, d] = [[0.0, 0.0], [1.0, 0.0], [1.0, high], [0.0, high]];
        out.push(vec![vec![a, b, c, d, a]]);
        out.push(vec![vec![d, a, b, c]]);
    }
    out.push(vec![vec![[-0.6, 1.0], [0.0, 0.0], [0.6, 1.0]]]);
    out.push(vec![
        level(-0.5, 0.5, 1.0),
        vec![[0.0, 1.0], [0.0, 0.0]],
        vec![[-0.3, 0.5], [0.0, 0.0], [0.3, 0.5]],
    ]);
    for apart in [0.25, 0.4] {
        let two = vec![level(0.0, 1.0, 0.0), level(0.0, 1.0, apart)];
        let mut three = two.clone();
        three.push(level(0.0, 1.0, -apart));
        out.extend([two, three]);
    }
    out
}

/// Points along the strokes, moved and made smaller so that the longer side of all of it is 1.
struct Laid {
    points: Vec<Point>,
    wide: f64,
    high: f64,
}

fn laid(strokes: &[Vec<Point>]) -> Option<Laid> {
    let [x0, y0, x1, y1] = box_of(&strokes.concat());
    let size = (x1 - x0).max(y1 - y0);
    if !(size > 0.0 && size.is_finite()) {
        return None;
    }
    let at = |[x, y]: Point| [(x - (x0 + x1) / 2.0) / size, (y - (y0 + y1) / 2.0) / size];
    let mut seen: HashMap<[i64; 2], usize> = HashMap::new();
    let mut points: Vec<Point> = Vec::new();
    let mut put = |p: Point| {
        let key = p.map(|v| (v / STEP).round() as i64);
        let i = *seen.entry(key).or_insert(points.len());
        if i < points.len() {
            points[i] = p;
        } else {
            points.push(p);
        }
    };
    for s in strokes {
        if let [one] = s[..] {
            put(at(one));
        }
        for ends in s.windows(2) {
            let [a, b] = [at(ends[0]), at(ends[1])];
            let n = (distance(a, b) / STEP).ceil().max(1.0) as usize;
            for k in 0..=n {
                let t = k as f64 / n as f64;
                put([a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]);
            }
        }
    }
    Some(Laid {
        points,
        wide: (x1 - x0) / size,
        high: (y1 - y0) / size,
    })
}

/// How far the points of `a` are from those of `b`: at nearly all of them; none when one is too far.
fn away(a: &[Point], b: &[Point]) -> Option<f64> {
    let far = |p: &Point| b.iter().map(|q| distance(*p, *q)).fold(FAR * 2.0, f64::min);
    let mut all: Vec<f64> = a.iter().map(far).collect();
    all.sort_by(f64::total_cmp);
    all.last().filter(|most| **most <= FAR)?;
    all.get((0.92 * (all.len() - 1) as f64) as usize).copied()
}

/// Which symbol these strokes are, y up; none when that is not known.
pub fn symbol_like(strokes: &[Vec<Point>]) -> Option<char> {
    let mine = laid(strokes).filter(|m| m.points.len() < MOST)?;
    let known = forms().into_iter().map(|(sign, f)| (Some(sign), f));
    let known = known.chain(others().into_iter().map(|f| (None, f)));
    let mut by: Vec<(Option<char>, f64)> = Vec::new();
    for (sign, form) in known {
        let Some(form) = laid(&form) else { continue };
        let other = |a: f64, b: f64| (a - b).abs() > 2.0 * NEAR;
        if other(form.wide, mine.wide) || other(form.high, mine.high) {
            continue;
        }
        let there = away(&mine.points, &form.points);
        let Some((a, b)) = there.zip(away(&form.points, &mine.points)) else {
            continue;
        };
        match by.iter_mut().find(|b| b.0 == sign) {
            Some(best) => best.1 = best.1.min(a.max(b)),
            None => by.push((sign, a.max(b))),
        }
    }
    by.sort_by(|a, b| a.1.total_cmp(&b.1));
    let best = by.first().filter(|b| b.1 < NEAR)?;
    let next = by.get(1).map_or(f64::INFINITY, |n| n.1);
    best.0.filter(|_| next >= CLEAR * best.1 + 0.01)
}

#[cfg(test)]
mod tests {
    use super::{forms, others, symbol_like, symbol_of};

    #[test]
    fn a_drawn_symbol_is_never_taken_for_another_one() {
        let all = forms();
        let mut found = 0;
        for (sign, form) in &all {
            let got = symbol_like(form);
            assert!(got.is_none_or(|g| g == *sign), "{sign} as {got:?}");
            found += usize::from(got.is_some());
        }
        assert!(2 * found > all.len(), "{found} of {}", all.len());
    }

    #[test]
    fn what_is_none_of_them_is_not_known() {
        for form in others() {
            assert_eq!(symbol_like(&form), None);
        }
        assert_eq!(symbol_like(&[]), None);
    }

    #[test]
    fn a_letter_is_a_symbol_only_when_it_is_drawn_like_one() {
        assert_eq!(symbol_of("⌖"), Some('⌖'));
        assert_eq!(symbol_of("//"), Some('∥'));
        assert_eq!(symbol_of("⌖⌖"), None);
        assert_eq!(symbol_of("A"), None);
    }
}
