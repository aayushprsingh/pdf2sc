//! What can be taken where a size is missing (#201), or what speaks against it: a hole that is drawn in the middle is there, equal
//! rounds of which one has a size all have it, and any other length or round is measured from the lines when their scale is sure.
//! Nothing is built here: `assume.rs` puts it into the sizes, where each one says "?? check this:".
//! Provenance: original code; plane geometry. The rules are docs/decisions/201-assumed.md.

use super::about::{About, Run, SAME, at_round, can_be_about, ends, is_about, middle};
use super::alike::in_two_widths;
use super::counts::counts;
use super::diameters::from_edge_to_edge;
use super::given::{Sizes, Turn};
use super::page::{Arc, P, View, circle, dist, near};
use super::places::Solver;
use super::sides::{page_at, place_on, runs};
use super::sure_scale::{Scale, scale_of};
use super::true_scale::{is_against, is_no_scale, mm_per_point};
use super::unplaced::own;
use super::{Given, Stop};
use crate::assume::AS_DRAWN;
use crate::file::{File, Kind};
use crate::short;
use crate::unusable::{Unusable, unusable};
use std::f64::consts::PI;

/// Points: how far the middle of a hole may be from that of its view, as for the word CENTERED.
const EVEN: f64 = 0.2;
/// mm: a length that can be off by more is not measured. A whole mm could not be told from the next one.
pub const COARSE: f64 = 0.25;

/// What has no size, in the view with this number.
#[derive(Clone, Debug, PartialEq)]
pub enum Open {
    /// A place along the paper's k. `from`: the nearer end of the view that has a place, or else what is nearest and has one.
    Place {
        view: usize,
        k: usize,
        at: f64,
        from: Option<f64>,
    },
    /// So many equal rounds, and the size that stands at one of them.
    Rounds {
        view: usize,
        size: usize,
        many: usize,
        /// On the paper.
        radius: f64,
    },
    /// A length at 45 degrees between two holes (diagonal.rs).
    Aslant {
        view: usize,
        size: usize,
        ends: [P; 2],
    },
    /// A round without a size. Its middle can lie in another view than the one that it belongs to.
    Bare { view: usize, arc: Arc },
}

/// What can be taken there. The sizes have their numbers in the file.
#[derive(Clone, Debug, PartialEq)]
pub enum Lack {
    Middle(usize),
    Diagonal(usize),
    Equal(usize, usize),
    Lines(Lines),
    /// A diameter or a radius. Only the person says yes to it (measured.rs).
    Round(Kind, Lines),
    /// Nothing, and why.
    Not(String),
}

/// A length or a round as the lines show it.
#[derive(Clone, Debug, PartialEq)]
pub struct Lines {
    /// Its marks on the page of the file.
    pub points: Vec<P>,
    pub mm: f64,
    /// By how much that can be off.
    pub off: f64,
    /// Which way it runs in which view, or in which view the round is, in words for behind "measured".
    pub way: String,
}

struct Sheet<'a> {
    views: &'a [View],
    /// All sizes that the drawing gives.
    sizes: Vec<&'a Given>,
    /// Those of them that are only for reference and that the builder did not use.
    aside: Vec<&'a Given>,
    /// The view of a turned part from its side.
    side: Option<usize>,
    /// The dimension lines without a number that could be read.
    unread: Option<Vec<[P; 2]>>,
    /// The sizes that no part can go by.
    unusable: Vec<Unusable>,
    file: &'a File,
}

/// The same stop, with what can be taken there. `turned`: the number of the only view that the builder of turned parts knows.
pub fn with_lack(
    mut stop: Stop,
    file: &File,
    turn: &Turn,
    views: &[View],
    all: &Sizes,
    turned: Option<usize>,
) -> Stop {
    let Some(mut open) = stop.open.take().map(|o| *o) else {
        return stop;
    };
    if let (Open::Place { view, .. }, Some(side)) = (&mut open, turned) {
        *view = side;
    }
    let sheet = Sheet {
        views,
        sizes: all
            .used
            .iter()
            .chain(all.aside.iter().map(|a| &a.0))
            .collect(),
        aside: all.aside.iter().map(|a| &a.0).collect(),
        side: turned,
        unread: file.unread.as_ref().map(|all| {
            let turned = all.iter().map(|l| l.map(|p| turn.at(p)));
            turned.collect()
        }),
        unusable: unusable(file, turn),
        file,
    };
    let mut lack = sheet.lack(&open).unwrap_or_else(Lack::Not);
    if let Lack::Lines(l) | Lack::Round(_, l) = &mut lack {
        l.points.iter_mut().for_each(|p| *p = turn.back(*p));
    }
    stop.lack = Some(lack.into());
    stop
}

impl Solver<'_> {
    /// The nearest place of a line or a middle in this view that the sizes lead to, for when they lead to no end of it.
    pub fn beside(&self, view: usize, k: usize, on_page: f64) -> Option<f64> {
        let v = &self.views[view];
        let lines = v.lines.iter().flat_map(|(a, b)| [a[k], b[k]]);
        let all = lines.chain(v.arcs.iter().map(|c| c.centre[k]));
        let known = all.filter(|at| {
            let (axis, value) = self.on(view, k, *at);
            self.known(axis, value).is_some()
        });
        known.min_by(|a, b| (a - on_page).abs().total_cmp(&(b - on_page).abs()))
    }
}

impl Stop {
    /// Whether the same can be taken for both, though they call the view by another name.
    pub fn lacks_as(&self, other: &Stop) -> bool {
        let plain = |stop: &Stop| {
            let mut lack = stop.lack.as_deref().cloned();
            if let Some(Lack::Lines(l) | Lack::Round(_, l)) = &mut lack {
                l.way.clear();
            }
            lack.filter(|l| !matches!(l, Lack::Not(_)))
        };
        let own = plain(self);
        own.is_some() && self.rule == other.rule && own == plain(other)
    }
}

impl Sheet<'_> {
    /// A text that forbids to go by the lines, wherever it stands.
    fn against(&self) -> Option<&String> {
        let sizes = self.file.dimensions.iter();
        let texts = sizes.flat_map(|d| d.text.iter().chain(d.words.iter()));
        let scale = &self.file.drawing.title_block.scale;
        let mut all = texts.chain(&self.file.texts);
        let field = || scale.as_ref().filter(|t| is_no_scale(t));
        all.find(|t| is_against(t)).or_else(field)
    }

    fn lack(&self, open: &Open) -> Result<Lack, String> {
        if let Open::Rounds { view, size, .. } = *open
            && self.in_two_widths(&self.views[view], size)
        {
            return Err("one of these rounds is drawn in another width of line".into());
        }
        if matches!(open, Open::Bare { arc, .. } if arc.other.is_some()) {
            return Err("it is drawn in another width of line, so it can be only a mark".into());
        }
        if self.unread.is_none() {
            return Err("the file of sizes does not say what else stands on the drawing".into());
        }
        if let Some(text) = self.against() {
            return Err(format!("on the drawing stands \"{}\"", short(text, 40)));
        }
        let (Open::Place { view, .. }
        | Open::Rounds { view, .. }
        | Open::Aslant { view, .. }
        | Open::Bare { view, .. }) = open;
        let v = &self.views[*view];
        let scale = self.scale(*view);
        // What looks even or equal there proves nothing.
        if let Scale::Wrong(why) = scale {
            return Err(why);
        }
        // What can be taken, and what a size that is not known has to be about to speak against it.
        let (about, found) = match *open {
            Open::Rounds { size, .. } if self.counted(size) => {
                return Err(format!("beside {{{size}}} stands how often it is there"));
            }
            Open::Rounds {
                size, many, radius, ..
            } => (About::Rounds(radius), Ok(Lack::Equal(size, many))),
            Open::Aslant { size, ends, .. } => {
                // A size that is not known and says where one of the two holes is can show that it is no square.
                let runs = ends.iter().flat_map(|p| [(0, p[0]), (1, p[1])]);
                let runs = runs.flat_map(|(k, at)| self.shown(v, k, at)).collect();
                (About::Along(runs), Ok(Lack::Diagonal(size)))
            }
            Open::Bare { arc, .. } => (
                About::Rounds(arc.radius),
                round(v, &arc, &scale, self.side == Some(*view)),
            ),
            Open::Place { k, at, from, .. } => match self.in_the_middle(v, k, at) {
                Some(size) => (About::Middle, Ok(Lack::Middle(size))),
                None => {
                    // When nothing has a place, the first thing that is missing is how long all of it is.
                    let about = About::Along(self.shown(v, k, at));
                    (about, length(v, k, from.map(|from| [from, at]), &scale))
                }
            },
        };
        if self.unread.iter().flatten().any(|l| is_about(l, &about, v)) {
            return Err("the number of a dimension line there could not be read".into());
        }
        if let Some(u) = self.can_be_about(&about, v) {
            return Err(format!(
                "the size \"{}\" can be about this, and it could not be used",
                short(&u.text, 40)
            ));
        }
        if let Some(s) = self.reference(&about, v) {
            return Err(format!(
                "this can follow from {}, which is only for reference and could not be used with the other sizes",
                s.name()
            ));
        }
        found
    }

    /// The scale of a view. In the view of a turned part from its side the diameters run from edge to edge, up and down only.
    fn scale(&self, view: usize) -> Scale {
        let side = self.side.filter(|side| *side == view);
        let across = side.map_or_else(Vec::new, |at| {
            from_edge_to_edge(self.views, at, &self.sizes)
        });
        let sizes: Vec<&Given> = self.sizes.iter().copied().chain(&across).collect();
        scale_of(&self.views[view], &sizes)
    }

    /// The axis of this place in each view that shows it: depth runs up and down in one view, and from left to right in another.
    fn shown(&self, v: &View, k: usize, at: f64) -> Vec<Run> {
        let long = |v: &View, k: usize| ends(v, k)[1] - ends(v, k)[0];
        let (axis, along) = place_on(v, k, at);
        let all = self.views.iter().flat_map(|w| [(w, 0), (w, 1)]);
        let same = all.filter(|(w, j)| runs(w.role)[*j].0 == axis);
        let run = |(w, j): (&View, usize)| Run {
            k: j,
            ends: ends(w, j),
            // The other view can have another scale.
            at: page_at(w, j, along * long(w, j) / long(v, k)),
        };
        same.map(run).collect()
    }

    /// A size for reference that can say what is missing, a length that ends there before any other. Those that fit the other sizes
    /// are used before anything is taken (plan.rs, reference.rs), so this one did not.
    fn reference(&self, about: &About, v: &View) -> Option<&Given> {
        let is = |s: &&&Given| match s.points[..] {
            [p, q] => s.kind == Kind::Length && is_about(&[p, q], about, v),
            _ => matches!(about, About::Rounds(r) if at_round(circle(&s.points), v, *r)),
        };
        let elsewhere = |s: &&Given| match about {
            About::Along(all) => !all.iter().any(|r| {
                let mut ends = s.points.iter();
                ends.any(|p| near(p[r.k], r.at, 2.0 * SAME))
            }),
            _ => false,
        };
        self.aside.iter().filter(is).copied().min_by_key(elsewhere)
    }

    /// Whether the equal rounds of this size are drawn in lines of two widths.
    fn in_two_widths(&self, v: &View, size: usize) -> bool {
        let its = self.sizes.iter().find(|s| s.size == size);
        let arc = its.and_then(|s| own(v, s));
        arc.is_some_and(|a| in_two_widths(v, a))
    }

    /// Whether the drawing says for how many a size is, also when that is for one.
    fn counted(&self, size: usize) -> bool {
        if self.file.counted.contains(&size) {
            return true;
        }
        let d = &self.file.dimensions[size];
        let mut said = d.text.iter().chain(d.words.iter());
        said.any(|t| !counts(t).is_empty())
    }

    /// The hole that is drawn in the middle of its view, both ways, when the missing place is its own.
    fn in_the_middle(&self, v: &View, k: usize, at: f64) -> Option<usize> {
        let middle = middle(v);
        let is = |s: &&&Given| {
            let one = s.kind == Kind::Diameter && s.count == 1 && s.centered.is_none();
            let arc = own(v, s).filter(|a| one && a.whole() && near(a.centre[k], at, SAME));
            arc.is_some_and(|a| (0..2).all(|j| near(a.centre[j], middle[j], EVEN)))
        };
        self.sizes.iter().find(is).map(|s| s.size)
    }

    /// A size that was seen and could not be used, when it can be the missing one. A number that is larger than the whole view is
    /// neither a place nor a round in it.
    fn can_be_about(&self, about: &About, v: &View) -> Option<&Unusable> {
        let whole = mm_per_point(v, &self.sizes).map(|by| by * dist([v.x0, v.y0], [v.x1, v.y1]));
        let too_large = |u: &Unusable| {
            let larger = u.value.zip(whole).is_some_and(|(mm, all)| mm > all);
            u.points.is_empty() && larger
        };
        let mut all = self.unusable.iter();
        all.find(|u| !too_large(u) && can_be_about(u, about, v))
    }
}

/// `part`: from where to where. None for all of the view.
fn length(v: &View, k: usize, part: Option<P>, scale: &Scale) -> Result<Lack, String> {
    let [from, at] = part.unwrap_or(ends(v, k));
    let way = match part {
        None => [
            "from the left to the right of",
            "from the top to the bottom of",
        ],
        Some(_) => ["from left to right in", "up and down in"],
    };
    let mut points = [middle(v); 2];
    (points[0][k], points[1][k]) = (from, at);
    let [mm, off] = measured(v, k, (at - from).abs(), scale)?;
    Ok(Lack::Lines(Lines {
        points: points.to_vec(),
        mm,
        off,
        way: format!("{} {}", way[k], v.called()),
    }))
}

/// How large a round is, with three marks spread over it. A size of the view proves the scale both ways. Not so in the view of a
/// turned part from its `side`, which has no circle: a round is measured up and down there.
fn round(v: &View, arc: &Arc, scale: &Scale, side: bool) -> Result<Lack, String> {
    let (kind, long) = if arc.whole() {
        (Kind::Diameter, 2.0 * arc.radius)
    } else {
        (Kind::Radius, arc.radius)
    };
    let k = usize::from(side || matches!(scale, Scale::Sure(s) if !s.runs(0)));
    // The less of its circle an arc shows, the more its radius is off for the same slip of its ends, as in alike.rs.
    let shown = (arc.sweep.min(PI) / 2.0).sin();
    let [mm, off] = measured(v, k, long, scale).and_then(|[mm, off]| fine([mm, off / shown]))?;
    let mark = |share: f64| arc.at(arc.sweep * share);
    let lines = Lines {
        points: [0.1, 0.45, 0.8].map(mark).to_vec(),
        mm,
        off,
        way: format!("in {}", v.called()),
    };
    Ok(Lack::Round(kind, lines))
}

/// What is told about a hole whose middle is that of its view.
pub fn told_middle(s: &Given, v: &View) -> String {
    let (name, view) = (s.name(), v.called());
    if s.centered.as_deref() == Some(AS_DRAWN) {
        return format!("{name} is drawn in the middle of {view}, and no text says where it is");
    }
    format!("{name} is CENTERED: its middle is that of {view}")
}

fn measured(v: &View, k: usize, points: f64, scale: &Scale) -> Result<[f64; 2], String> {
    let sure = match scale {
        Scale::Sure(s) if s.runs(k) => s,
        Scale::Sure(_) => return Err(format!("no size of {} runs this way", v.called())),
        Scale::Unknown(why) | Scale::Wrong(why) => return Err(why.clone()),
    };
    fine(sure.measure(k, points))
}

fn fine([mm, off]: [f64; 2]) -> Result<[f64; 2], String> {
    if off > COARSE {
        return Err("the drawing is too small to measure on it".into());
    }
    Ok([mm, off])
}
