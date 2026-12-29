//! What can be taken where a size is missing (#201), or what speaks against it: a hole that is drawn in the middle is there, equal
//! rounds of which one has a size all have it, and any other length is measured from the lines when their scale is sure.
//! Nothing is built here: `assume.rs` puts it into the sizes, where each one says "check this:".
//! Provenance: original code; plane geometry. The rules are docs/decisions/201-assumed.md.

use super::counts::counts;
use super::given::{Sizes, Turn};
use super::page::{Arc, P, View, circle, dist, near};
use super::places::Solver;
use super::sure_scale::{Scale, scale_of};
use super::true_scale::{LIMIT, is_against, is_no_scale, mm_per_point};
use super::unplaced::{EQUAL, equal, is_round, marks, own};
use super::{Given, Stop};
use crate::assume::AS_DRAWN;
use crate::file::{File, Kind};
use crate::short;
use crate::unusable::{Unusable, unusable};

/// Points: how far the middle of a hole may be from that of its view, as for the word CENTERED.
const EVEN: f64 = 0.2;
/// Points: two places that are one.
const SAME: f64 = 0.5;
/// Points: how far a mark or the end of a line may be from the round that it is about, as in unplaced.rs.
const MARKED: f64 = 1.0;
/// mm: a length that can be off by more is not measured. A whole mm could not be told from the next one.
const COARSE: f64 = 0.25;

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
    Round {
        view: usize,
        arc: Arc,
    },
    /// So many equal rounds, and the size that stands at one of them.
    Rounds {
        view: usize,
        size: usize,
        many: usize,
        /// On the paper.
        radius: f64,
    },
}

/// What can be taken there. The sizes have their numbers in the file.
#[derive(Clone, Debug, PartialEq)]
pub enum Lack {
    Middle(usize),
    Equal(usize, usize),
    Lines(Lines),
    /// Nothing, and why.
    Not(String),
}

/// A length, a diameter or a radius as the lines show it.
#[derive(Clone, Debug, PartialEq)]
pub struct Lines {
    pub kind: Kind,
    /// Its marks on the page of the file.
    pub points: Vec<P>,
    /// How often it is there.
    pub many: usize,
    pub mm: f64,
    /// By how much that can be off.
    pub off: f64,
}

/// What a size that is not known has to be about, to speak against what is taken.
enum About {
    /// Where the hole in the middle of the view is.
    Middle,
    /// A length along the paper's k that ends here.
    Along(usize, f64),
    /// How large the rounds with this radius on the paper are.
    Rounds(f64),
}

struct Sheet<'a> {
    views: &'a [View],
    /// All sizes that the drawing gives.
    sizes: Vec<&'a Given>,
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
        unread: file.unread.as_ref().map(|all| {
            let turned = all.iter().map(|l| l.map(|p| turn.at(p)));
            turned.collect()
        }),
        unusable: unusable(file, turn),
        file,
    };
    let mut lack = sheet.lack(&open).unwrap_or_else(Lack::Not);
    if let Lack::Lines(l) = &mut lack {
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
        let not = matches!(self.lack.as_deref(), None | Some(Lack::Not(_)));
        !not && self.rule == other.rule && self.lack == other.lack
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
        if self.unread.is_none() {
            return Err("the file of sizes does not say what else stands on the drawing".into());
        }
        if let Some(text) = self.against() {
            return Err(format!("on the drawing stands \"{}\"", short(text, 40)));
        }
        let (Open::Place { view, .. } | Open::Round { view, .. } | Open::Rounds { view, .. }) =
            open;
        let v = &self.views[*view];
        let scale = scale_of(v, &self.sizes);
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
            Open::Round { ref arc, .. } => (About::Rounds(arc.radius), self.round(v, arc, &scale)),
            Open::Place { k, at, from, .. } => match self.in_the_middle(v, k, at) {
                Some(size) => (About::Middle, Ok(Lack::Middle(size))),
                None => {
                    // When nothing has a place, the first thing that is missing is how long all of it is.
                    let ends = from.map_or(ends(v, k), |from| [from, at]);
                    (About::Along(k, at), length(v, k, ends, &scale))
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
        found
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

    /// A round without a size, with all that are equal to it and have none either.
    fn round(&self, v: &View, arc: &Arc, scale: &Scale) -> Result<Lack, String> {
        let rounds = self.sizes.iter().filter(|s| is_round(s));
        let given: Vec<&Arc> = rounds.filter_map(|s| own(v, s)).collect();
        let free = |a: &Arc| {
            !given.iter().any(|g| {
                let same = dist(g.centre, a.centre) < 0.3 && near(g.radius, a.radius, LIMIT);
                g.id == a.id || same
            })
        };
        let (kind, by) = if arc.whole() {
            (Kind::Diameter, 2.0)
        } else {
            (Kind::Radius, 1.0)
        };
        let [mm, off] = measured(v, None, arc.radius * by, scale)?;
        Ok(Lack::Lines(Lines {
            kind,
            points: marks(arc.centre, arc.radius),
            many: equal(v, arc, free).len().max(1),
            mm,
            off,
        }))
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

/// The middles of the rounds of this view that are as large.
fn rounds(v: &View, radius: f64) -> impl Iterator<Item = P> {
    let like = move |a: &&Arc| near(a.radius, radius, EQUAL);
    v.arcs.iter().filter(like).map(|a| a.centre)
}

/// Whether the drawing gives with this dimension line what is missing: where the hole is, when it ends at the middle of the view; how
/// large a round is, when it goes from one side of it to the other or from its edge towards its middle; or a length.
fn is_about(l: &[P; 2], about: &About, v: &View) -> bool {
    let level = |k: usize| near(l[0][1 - k], l[1][1 - k], SAME);
    let ends_at = |k: usize, at: f64| l.iter().any(|p| near(p[k], at, 2.0 * SAME));
    match *about {
        About::Middle => (0..2).any(|k| level(k) && ends_at(k, middle(v)[k])),
        // Any place can follow from the number of a line that runs this way at the view, not only its ends.
        About::Along(k, at) => {
            let [low, high] = ends(v, k);
            let there = |p: &P| low - 2.0 * SAME < p[k] && p[k] < high + 2.0 * SAME;
            let runs = level(k) && !near(l[0][k], l[1][k], SAME);
            runs && (l.iter().all(there) || ends_at(k, at))
        }
        About::Rounds(radius) => rounds(v, radius).any(|c| {
            let side = |k: usize, at: f64| l.iter().any(|p| near(p[k], at, MARKED));
            let beside = |k: usize| level(k) && side(k, c[k] - radius) && side(k, c[k] + radius);
            let [a, b] = *l;
            let long = dist(a, b).max(SAME);
            let off = ((b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])).abs() / long;
            let towards = off < MARKED && l.iter().any(|p| near(dist(*p, c), radius, MARKED));
            towards || (0..2).any(beside)
        }),
    }
}

/// The same for a size that was seen. One without a line can stand for any place or round of its kind; a number without the sign
/// of a diameter for both. An angle says neither.
fn can_be_about(u: &Unusable, about: &About, v: &View) -> bool {
    match (u.points.as_slice(), about) {
        _ if u.kind == Kind::Angle => false,
        ([], About::Middle | About::Along(..)) => u.kind == Kind::Length,
        ([], About::Rounds(_)) => true,
        (&[p, q], _) => is_about(&[p, q], about, v),
        (points, About::Rounds(radius)) => circle(points).is_some_and(|(c, r)| {
            near(r, *radius, MARKED) && rounds(v, *radius).any(|o| dist(o, c) < MARKED)
        }),
        _ => false,
    }
}

/// The two ends of the view along the paper's k.
fn ends(v: &View, k: usize) -> P {
    [[v.x0, v.x1], [v.y0, v.y1]][k]
}

fn length(v: &View, k: usize, [from, at]: P, scale: &Scale) -> Result<Lack, String> {
    let mut points = [middle(v); 2];
    (points[0][k], points[1][k]) = (from, at);
    let [mm, off] = measured(v, Some(k), (at - from).abs(), scale)?;
    Ok(Lack::Lines(Lines {
        kind: Kind::Length,
        points: points.to_vec(),
        many: 1,
        mm,
        off,
    }))
}

fn middle(v: &View) -> P {
    [(v.x0 + v.x1) / 2.0, (v.y0 + v.y1) / 2.0]
}

/// What is told about a hole whose middle is that of its view.
pub fn told_middle(s: &Given, v: &View) -> String {
    let (name, view) = (s.name(), v.called());
    if s.centered.as_deref() == Some(AS_DRAWN) {
        return format!("{name} is drawn in the middle of {view}, and no text says where it is");
    }
    format!("{name} is CENTERED: its middle is that of {view}")
}

fn measured(v: &View, k: Option<usize>, points: f64, scale: &Scale) -> Result<[f64; 2], String> {
    let sure = match scale {
        Scale::Sure(s) if s.runs(k) => s,
        Scale::Sure(_) => return Err(format!("no size of {} runs this way", v.called())),
        Scale::Unknown(why) | Scale::Wrong(why) => return Err(why.clone()),
    };
    let [mm, off] = sure.measure(points);
    if off > COARSE {
        return Err("the drawing is too small to measure on it".into());
    }
    Ok([mm, off])
}
