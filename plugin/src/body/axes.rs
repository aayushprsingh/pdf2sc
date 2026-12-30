//! Which ways of which views run along one axis of the part (#301, slice 9): two views that line up share the way along which
//! they begin and end together, and the two ways that are left of a view beside the front view and of one above or below it are
//! the third axis. No view needs a name for this, and no projection: the mirrored part has the same box.
//! Provenance: original code; plane geometry, as `heaps::line_up`.

use crate::build::page::{View, near};

/// Points: two views begin or end at one place.
const IN_LINE: f64 = 1.0;

/// The axes that the views show.
#[derive(Clone, Debug, PartialEq)]
pub struct Axes {
    /// For each view, the number of the axis along the paper's x and along its y.
    pub of: Vec<[usize; 2]>,
    pub count: usize,
    /// What does not fit views of one part, as sentences.
    pub against: Vec<String>,
    /// The views that line up with no other one, where there is more than one view.
    pub alone: Vec<usize>,
}

impl Axes {
    /// The (view, way along the paper) that show this axis.
    pub fn ways(&self, axis: usize) -> Vec<(usize, usize)> {
        let all = self.of.iter().enumerate();
        all.flat_map(|(v, of)| (0..2).filter(move |k| of[*k] == axis).map(move |k| (v, k)))
            .collect()
    }
}

pub fn ends(v: &View, k: usize) -> [f64; 2] {
    if k == 0 { [v.x0, v.x1] } else { [v.y0, v.y1] }
}

/// Whether two views begin and end together along the paper's k, one beside the other the other way.
fn in_line(a: &View, b: &View, k: usize) -> bool {
    let (p, q) = (ends(a, k), ends(b, k));
    let (s, t) = (ends(a, 1 - k), ends(b, 1 - k));
    near(p[0], q[0], IN_LINE) && near(p[1], q[1], IN_LINE) && (s[1] < t[0] || t[1] < s[0])
}

fn join(axis: &mut [usize], a: usize, b: usize) {
    let (from, to) = (axis[a].max(axis[b]), axis[a].min(axis[b]));
    for x in axis.iter_mut().filter(|x| **x == from) {
        *x = to;
    }
}

pub fn axes(views: &[View]) -> Axes {
    let n = views.len();
    // The ways of all views, each at first an axis of its own: view i has 2 i and 2 i + 1.
    let mut axis: Vec<usize> = (0..2 * n).collect();
    let mut against = Vec::new();
    let mut alone = vec![n > 1; n];
    for (i, j) in (0..n).flat_map(|i| (i + 1..n).map(move |j| (i, j))) {
        for k in 0..2 {
            if in_line(&views[i], &views[j], k) {
                join(&mut axis, 2 * i + k, 2 * j + k);
                (alone[i], alone[j]) = (false, false);
            }
        }
    }
    // One view beside the front view and one above or below it: what is left of both is the way from front to back.
    for f in 0..n {
        let others =
            |k: usize| (0..n).filter(move |a| *a != f && in_line(&views[*a], &views[f], k));
        for (a, b) in others(1).flat_map(|a| others(0).map(move |b| (a, b))) {
            if near(views[a].size()[0], views[b].size()[1], IN_LINE) {
                join(&mut axis, 2 * a, 2 * b + 1);
            } else {
                against.push(format!(
                    "views {} and {} show the part from front to back, and not equally long",
                    a + 1,
                    b + 1
                ));
            }
        }
    }
    for i in (0..n).filter(|i| alone[*i]) {
        against.push(format!("view {} lines up with no other view", i + 1));
    }
    let mut names: Vec<usize> = axis.clone();
    names.sort_unstable();
    names.dedup();
    let name = |a: usize| names.iter().position(|x| *x == a).unwrap_or(0);
    Axes {
        of: (0..n)
            .map(|i| [name(axis[2 * i]), name(axis[2 * i + 1])])
            .collect(),
        count: names.len(),
        against,
        alone: (0..n).filter(|i| alone[*i]).collect(),
    }
}
