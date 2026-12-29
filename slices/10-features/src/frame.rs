//! The frame that is laid through the views: which two edges of the body each view shows, in which direction, and how many mm
//! one point of it is. The first view that is in line with the most others is the front: x to the right, z up, y away. A part
//! that stands another way is the same part.
//! Provenance: original code. Where a view stands in first and in third angle: ISO 128 as told in rule 107 of
//! docs/standards/RULES.md (branch issue-301-rules).

use crate::doubt::Doubt;
use pdf2sc_sheet::{Area, Body, Form, Point, Projection, Settled, Unit, Views};

/// Points: how far apart two places may be that are drawn as one. The builder of today uses 0.3 to 0.6 for the same.
pub const NEAR: f64 = 0.6;

/// How one view looks at the body.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Look {
    pub view: usize,
    pub area: Area,
    /// The edge of the body that runs to the right on the page, and whether it grows to the right.
    pub across: (usize, bool),
    /// The edge that runs up on the page, and whether it grows upwards.
    pub up: (usize, bool),
    /// The edge along which the view looks.
    pub normal: usize,
    /// mm for one point of the page.
    pub k: f64,
}

impl Look {
    /// A place of the page as two coordinates of the body in mm: along `across.0` and along `up.0`.
    pub fn mm(&self, p: Point) -> [f64; 2] {
        let a = &self.area;
        let u = if self.across.1 {
            p[0] - a.left
        } else {
            a.right - p[0]
        };
        let v = if self.up.1 {
            a.bottom - p[1]
        } else {
            p[1] - a.top
        };
        [u * self.k, v * self.k]
    }

    /// Where a coordinate of the body is on the page: x for `across.0`, y for `up.0`.
    pub fn page(&self, axis: usize, mm: f64) -> f64 {
        let (a, far) = (&self.area, mm / self.k);
        if axis == self.across.0 {
            if self.across.1 {
                a.left + far
            } else {
                a.right - far
            }
        } else if self.up.1 {
            a.bottom - far
        } else {
            a.top + far
        }
    }

    /// How wide and how high the view is, in mm.
    pub fn size(&self) -> [f64; 2] {
        let a = &self.area;
        [(a.right - a.left) * self.k, (a.bottom - a.top) * self.k]
    }

    /// The edge of the body that is not `axis` and lies in the view. None: the view looks along `axis` or does not show it.
    pub fn other(&self, axis: usize) -> Option<usize> {
        match (axis == self.across.0, axis == self.up.0) {
            (true, _) => Some(self.up.0),
            (_, true) => Some(self.across.0),
            _ => None,
        }
    }

    /// Does the view look at the high end of the edge along which it looks? The front view looks at the low end of y, a view
    /// from the right at the high end of x, a view from above at the high end of z.
    pub fn from_high(&self) -> bool {
        match self.normal {
            0 => self.across.1,
            1 => false,
            _ => self.up.1,
        }
    }

    /// What two places of one line may differ, in mm.
    pub fn near(&self) -> f64 {
        NEAR * self.k
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Frame {
    /// For each view of slice 5. None: it is not looked at.
    pub looks: Vec<Option<Look>>,
    /// How long the body is along x, y and z, in mm.
    pub long: [f64; 3],
    /// The axis of a turned part.
    pub turned: Option<usize>,
}

/// Where `other` stands as seen from `base`: 0 right, 1 left, 2 above, 3 below. None: not in line.
fn side(base: &Area, other: &Area) -> Option<usize> {
    let shared = |a0: f64, a1: f64, b0: f64, b1: f64| a1.min(b1) - a0.max(b0);
    let level = shared(base.top, base.bottom, other.top, other.bottom);
    let upright = shared(base.left, base.right, other.left, other.right);
    let high = (base.bottom - base.top).min(other.bottom - other.top);
    let wide = (base.right - base.left).min(other.right - other.left);
    if level > 0.5 * high && upright <= 0.0 {
        Some(if other.left >= base.right { 0 } else { 1 })
    } else if upright > 0.5 * wide && level <= 0.0 {
        Some(if other.bottom <= base.top { 2 } else { 3 })
    } else {
        None
    }
}

/// The frame, and what is doubtful about it. None: no view can be looked at.
pub fn frame<D>(
    views: &Views<D>,
    settled: &Settled<D>,
    body: &Body<D>,
) -> (Option<Frame>, Vec<Doubt>) {
    let mut doubts = Vec::new();
    let mm = match settled.unit.value() {
        Unit::Mm => 1.0,
        Unit::Inch => 25.4,
    };
    let scale = |view: usize| {
        let per_point = settled.scales.get(view).and_then(|s| *s.value());
        per_point
            .filter(|k| k.is_finite() && *k > 0.0)
            .map(|k| k * mm)
    };
    let all: Vec<_> = views.views.iter().map(|v| v.value()).collect();
    let part = all.first().map(|v| v.part);
    let straight = |i: usize| all[i].part == part.unwrap_or(0) && scale(i).is_some();
    let partners = |i: usize| {
        let near = all[i].in_line.iter();
        near.filter(|j| {
            **j < all.len() && straight(**j) && side(&all[i].area, &all[**j].area).is_some()
        })
        .count()
    };
    let candidates = (0..all.len()).filter(|i| straight(*i));
    let Some(base) = candidates.max_by_key(|i| (partners(*i), std::cmp::Reverse(*i))) else {
        doubts.extend((0..all.len()).map(|view| Doubt::ViewNotUsed { view }));
        return (None, doubts);
    };
    let third = *settled.projection.value() == Projection::Third;
    let mut looks = vec![None; all.len()];
    for (i, view) in all.iter().enumerate() {
        let k = scale(i);
        let place = if i == base {
            Some(4)
        } else if all[base].in_line.contains(&i) && view.part == all[base].part {
            side(&all[base].area, &view.area)
        } else {
            None
        };
        // In third angle a view stands on the side from which it is seen, in first angle on the far side.
        let seen = place.map(|p| if third || p == 4 { p } else { p ^ 1 });
        let ways = match seen {
            Some(4) => Some(((0, true), (2, true), 1)),
            Some(0) => Some(((1, true), (2, true), 0)),
            Some(1) => Some(((1, false), (2, true), 0)),
            Some(2) => Some(((0, true), (1, true), 2)),
            Some(3) => Some(((0, true), (1, false), 2)),
            _ => None,
        };
        match (ways, k) {
            (Some((across, up, normal)), Some(k)) => {
                looks[i] = Some(Look {
                    view: i,
                    area: view.area,
                    across,
                    up,
                    normal,
                    k,
                });
            }
            _ => doubts.push(Doubt::ViewNotUsed { view: i }),
        }
    }
    let (long, turned) = lengths(&mut looks, body, &mut doubts);
    (
        Some(Frame {
            looks,
            long,
            turned,
        }),
        doubts,
    )
}

/// Lays the three lengths of the body along the axes so that each view is as long as the body. A view that is not, is not
/// looked at. A length that is open is taken from the drawing.
fn lengths<D>(
    looks: &mut [Option<Look>],
    body: &Body<D>,
    doubts: &mut Vec<Doubt>,
) -> ([f64; 3], Option<usize>) {
    let said: Vec<Option<f64>> = body.long.iter().map(|l| *l.value()).collect();
    let fits = |look: &Look, axis: usize, long: Option<f64>| {
        let size = look.size();
        let drawn = if axis == look.across.0 {
            size[0]
        } else {
            size[1]
        };
        long.is_none_or(|l| (l - drawn).abs() <= 2.0 * look.near() + 0.01 * l)
    };
    const ORDERS: [[usize; 3]; 6] = [
        [0, 1, 2],
        [0, 2, 1],
        [1, 0, 2],
        [2, 0, 1],
        [1, 2, 0],
        [2, 1, 0],
    ];
    // order[axis]: which length of the body lies along it. The best order is the one that the most views fit.
    let misfits = |order: &[usize; 3]| {
        let all = looks.iter().flatten();
        all.filter(|l| {
            ![l.across.0, l.up.0]
                .iter()
                .all(|a| fits(l, *a, said[order[*a]]))
        })
        .count()
    };
    let order = ORDERS
        .iter()
        .min_by_key(|o| misfits(o))
        .unwrap_or(&ORDERS[0]);
    for look in looks.iter_mut() {
        if let Some(l) = look
            && ![l.across.0, l.up.0]
                .iter()
                .all(|a| fits(l, *a, said[order[*a]]))
        {
            doubts.push(Doubt::ViewAndBody { view: l.view });
            *look = None;
        }
    }
    let mut long = [0.0; 3];
    for (axis, length) in long.iter_mut().enumerate() {
        let drawn = looks.iter().flatten().find_map(|l| {
            let size = l.size();
            (axis == l.across.0)
                .then_some(size[0])
                .or((axis == l.up.0).then_some(size[1]))
        });
        *length = match (said[order[axis]], drawn) {
            (Some(l), _) => l,
            (None, Some(l)) => {
                doubts.push(Doubt::BodyFromDrawing { axis });
                l
            }
            (None, None) => 0.0,
        };
    }
    let turned = (*body.form.value() == Form::Turned).then(|| {
        // The length stands first in the body: the axis on which it lies.
        (0..3).find(|a| order[*a] == 0).unwrap_or(0)
    });
    (long, turned)
}
