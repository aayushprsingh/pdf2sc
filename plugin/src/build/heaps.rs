//! Lines that belong together, and what stands beside the views (#78): nothing that may be a view of the part is left out in
//! silence. What lines up with a view is one, however small it is; a closed shape that nobody can place is a question.
//! Provenance: original code; plane geometry.

use super::closed::closed_shapes;
use super::frame::{Left, SMALL, encloses_nothing, from_line, is_frame, place};
use super::page::{Arc, Bounds, Group, Line, P, TOUCH, View, bounds, near};
use super::views::SMALL_SHAPE;
use super::{Given, Res, stop};

/// More views than a part has sides that a sheet shows are refused later (sides.rs).
const SIDES: usize = 5;
/// A share of the page: as wide as the frame of the sheet.
const WIDE: f64 = 0.9;

/// Lines and arcs whose boxes touch each other.
pub struct Heap {
    pub bounds: Bounds,
    pub lines: Vec<Line>,
    pub arcs: Vec<Arc>,
}

/// Whether two boxes begin and end at the same places along the paper's x or y, one beside the other.
pub fn line_up(a: &Bounds, b: &Bounds) -> bool {
    let same = |k: usize| near(a[k], b[k], 1.0) && near(a[k + 2], b[k + 2], 1.0);
    let beside = |k: usize| a[k + 2] < b[k] || b[k + 2] < a[k];
    (0..2).any(|k| same(k) && beside(1 - k))
}

pub fn heaps(group: &Group) -> Vec<Heap> {
    let lines = group.lines.iter().map(|l| Heap {
        bounds: bounds(&[l.0, l.1]),
        lines: vec![*l],
        arcs: Vec::new(),
    });
    let arcs = group.arcs.iter().map(|c| Heap {
        bounds: bounds(&c.extremes()),
        lines: Vec::new(),
        arcs: vec![*c],
    });
    let touch =
        |a: &Bounds, b: &Bounds| (0..2).all(|k| a[k] - 1.0 < b[k + 2] && b[k] - 1.0 < a[k + 2]);
    let mut out: Vec<Heap> = Vec::new();
    for mut mine in lines.chain(arcs) {
        while let Some(i) = out.iter().position(|h| touch(&h.bounds, &mine.bounds)) {
            let mut other = out.remove(i);
            let (a, b) = (mine.bounds, other.bounds);
            mine.bounds = [
                a[0].min(b[0]),
                a[1].min(b[1]),
                a[2].max(b[2]),
                a[3].max(b[3]),
            ];
            mine.lines.append(&mut other.lines);
            mine.arcs.append(&mut other.arcs);
        }
        out.push(mine);
    }
    out
}

impl Heap {
    pub fn size(&self) -> f64 {
        let b = self.bounds;
        (b[2] - b[0]).max(b[3] - b[1])
    }

    /// Whether a whole circle goes around all of it.
    pub fn is_round(&self) -> bool {
        let size = self.size();
        let around = |c: &Arc| c.whole() && near(2.0 * c.radius, size, 1.0);
        self.arcs.iter().any(around)
    }

    /// Whether it is larger than the marks of a sheet, so that it is a view wherever it stands.
    pub fn is_large(&self) -> bool {
        self.size() > SMALL
    }

    fn many(&self) -> usize {
        self.lines.len() + self.arcs.len()
    }

    /// Whether each end meets something else, as in the outline of a view. An arrow or a letter has loose ends.
    fn closed(&self) -> bool {
        self.loose() == 0
    }

    /// Whether something in it goes around: a whole circle, or three lines or more that meet others at both ends. The lines of
    /// a size do not, also when they are as wide as an outline.
    pub fn goes_around(&self) -> bool {
        self.arcs.iter().any(Arc::whole) || self.many() >= self.loose() + 3
    }

    /// How many lines and arcs have an end that meets nothing.
    fn loose(&self) -> usize {
        let straight = self.lines.iter().map(|l| (vec![*l], [l.0, l.1]));
        let round = self.arcs.iter().filter(|c| !c.whole());
        let all: Vec<(Vec<Line>, [P; 2])> = straight
            .chain(round.map(|c| (c.pieces(), c.ends())))
            .collect();
        let met = |i: usize, p: P| {
            let others = all.iter().enumerate().filter(|(k, _)| *k != i);
            let mut pieces = others.flat_map(|(_, other)| &other.0);
            pieces.any(|l| from_line(p, *l) < TOUCH)
        };
        let ends = |i: &usize| all[*i].1.iter().all(|p| met(*i, *p));
        (0..all.len()).filter(|i| !ends(i)).count()
    }
}

fn wide(h: &Heap, page: Bounds) -> bool {
    h.bounds[2] - h.bounds[0] >= WIDE * (page[2] - page[0])
}

/// The heaps that may be views, from left to right and from above: so they have their numbers for the person.
pub fn numbered(mut all: Vec<Heap>, page: Bounds) -> Vec<Heap> {
    all.retain(|h| {
        !encloses_nothing(&h.lines, &h.arcs) && !wide(h, page) && (h.size() > SMALL || h.closed())
    });
    all.sort_by(|a, b| {
        let [a, b] = [a, b].map(|h| [h.bounds[0].round(), h.bounds[1]]);
        a[0].total_cmp(&b[0]).then(a[1].total_cmp(&b[1]))
    });
    all
}

/// The heaps that are views; what the others are is counted in `left`, or it is a question.
pub fn views_among(all: Vec<Heap>, page: Bounds, left: &mut Left) -> Res<Vec<Heap>> {
    let (nothing, shapes): (Vec<Heap>, Vec<Heap>) = all
        .into_iter()
        .partition(|h| encloses_nothing(&h.lines, &h.arcs));
    left.single += nothing.iter().map(Heap::many).sum::<usize>();
    if let Some(h) = shapes.iter().find(|h| wide(h, page)) {
        return Err(stop("a shape as wide as the page", &place(h.bounds, page)));
    }
    let (mut views, small): (Vec<Heap>, Vec<Heap>) = shapes.into_iter().partition(Heap::is_large);
    let large: Vec<Bounds> = views.iter().map(|h| h.bounds).collect();
    for h in small {
        // Where all is small there is no large view to line up with, and each closed shape is a view.
        if large.iter().any(|b| line_up(b, &h.bounds)) || large.is_empty() && h.closed() {
            views.push(h);
        } else if h.closed() {
            let at = place(h.bounds, page);
            return Err(stop(SMALL_SHAPE, &at));
        } else {
            left.small += h.many();
        }
    }
    Ok(views)
}

/// A view that is drawn in another kind of line than the others, or that hangs on the frame of the sheet, is none for the
/// builder: that is a question. A closed shape in line with no view is counted in `left`. `gone`: the lines that were taken
/// for the frame.
pub fn no_other_view(
    (groups, sizes): (&[Group], &[Given]),
    outline: &Group,
    gone: &Group,
    views: &[View],
    page: Bounds,
    left: &mut Left,
) -> Res<()> {
    let all_groups = groups;
    let kind = |g: &Group| (g.width, g.dash, g.chain);
    // One shape can have lines in two widths.
    let others = [(false, false), (true, false), (true, true)].map(|how| {
        let like = |g: &&Group| (g.dash, g.chain) == how && kind(g) != kind(outline);
        groups.iter().filter(like).collect::<Vec<_>>()
    });
    // What lies inside of a view is looked at with that view.
    let inside = |b: &Bounds| {
        let has = |v: &View| v.holds(&[b[0], b[1]]) && v.holds(&[b[2], b[3]]);
        views.iter().any(has)
    };
    let around = |b: &Bounds| {
        let has = |v: &View| b[0] < v.x0 && b[1] < v.y0 && v.x1 < b[2] && v.y1 < b[3];
        views.iter().any(has)
    };
    let view = |b: &&Bounds| {
        let beside = |v: &View| line_up(&[v.x0, v.y0, v.x1, v.y1], b);
        views.iter().any(beside) && !inside(b)
    };
    let find = |groups: &[&Group], rule: &str| {
        let Some(found) = closed_shapes(groups) else {
            let rule = "more lines close to each other than the builder can look through";
            return Err(stop(rule, ""));
        };
        if let Some(b) = found.whole.iter().chain(&found.parts).find(view) {
            return Err(stop(rule, &place(*b, page)));
        }
        // Without the lines of a size that touch it and go on beyond the view beside it. What goes around a view is a frame, and
        // two of its marks can stand in line with the view.
        let strips = views
            .iter()
            .flat_map(|v| [(0, v.x0, v.x1), (1, v.y0, v.y1)]);
        for (k, low, high) in strips.filter(|_| views.len() <= SIDES) {
            if let Some(b) = found.between(k, low, high, &around).iter().find(view) {
                return Err(stop(rule, &place(*b, page)));
            }
        }
        Ok(found)
    };
    for groups in others {
        let mut found = find(&groups, "a view in another kind of line")?;
        for b in found.whole.into_iter().filter(|b| !inside(b)) {
            left.count_shape(b, around(&b));
            left.has_frame |= is_frame(&b, (all_groups, sizes, views), page);
        }
        left.loose.lines.append(&mut found.loose.lines);
        left.loose.arcs.append(&mut found.loose.arcs);
    }
    find(&[gone], "a view that touches the frame of the sheet")?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn group(lines: &[[f64; 4]]) -> Group {
        Group {
            lines: lines.iter().map(|l| ([l[0], l[1]], [l[2], l[3]])).collect(),
            ..Group::default()
        }
    }

    #[test]
    fn a_letter_and_an_arrow_are_not_closed() {
        let heap = |lines: &[[f64; 4]]| heaps(&group(lines)).remove(0);
        let letter = [[0.0, 0.0, 8.0, 0.0], [4.0, 0.0, 4.0, 9.0]];
        assert!(!heap(&letter).closed());
        let arrow = [[0.0, 0.0, 8.0, 0.0], [0.0, 0.0, 0.0, 9.0]];
        assert!(!heap(&arrow).closed());
        let roof = [
            [0.0, 0.0, 8.0, 0.0],
            [8.0, 0.0, 4.0, 9.0],
            [4.0, 9.0, 0.0, 0.0],
        ];
        assert!(heap(&roof).closed());
    }
}
