//! Places as coordinates along the three edges of the body: numbers place, lines witness. Places that are drawn on one line
//! are one coordinate. The faces of the body are known; a size between two coordinates carries the value on. A size across
//! one shape (the diameter of a ring, the width of a slot) is halved at the middle of that shape, and at no other middle: that
//! two holes stand alike on both sides of a groove is what the drawing shows, and no number says it. A size that fits both ways of the page may serve one way only: which, is chosen so that the most
//! coordinates get a number. What no number reaches keeps its place of the drawing, and says so.
//! Provenance: original code. That a number has to be as long as its line is the second witness of the plan in issue #301.

/// A coordinate, by its axis and its number there.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Id {
    pub axis: usize,
    n: usize,
}

/// By what a coordinate has its value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum By {
    /// A face of the body, or the axis of a turned part.
    Body,
    Number,
    Drawing,
}

#[derive(Clone, Debug)]
struct Node {
    drawn: f64,
    near: f64,
    value: Option<f64>,
    by: By,
    /// The readings that its value comes from.
    from: Vec<usize>,
}

/// A size between two coordinates of one axis, in mm.
#[derive(Clone, Copy, Debug)]
pub struct Link {
    pub a: Id,
    pub b: Id,
    pub value: f64,
    pub reading: usize,
}

/// What is odd about a size, by the number of its reading.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Odd {
    NumberAndLine(usize),
    TwoNumbers(usize),
}

#[derive(Clone, Debug, Default)]
pub struct Coords {
    nodes: [Vec<Node>; 3],
    links: Vec<Link>,
    /// Sizes that fit both ways of the page: at most one link of each holds.
    choices: Vec<Vec<Link>>,
    pub odd: Vec<Odd>,
    used: Vec<usize>,
    /// The two sides of one shape, and its middle.
    halves: Vec<[Id; 3]>,
}

impl Coords {
    /// The coordinate at this place of the drawing, in mm; `near`: how far apart two places are that are drawn on one line.
    pub fn node(&mut self, axis: usize, drawn: f64, near: f64) -> Id {
        let all = &mut self.nodes[axis];
        let found = all
            .iter()
            .position(|n| (n.drawn - drawn).abs() <= near.max(n.near));
        let n = found.unwrap_or_else(|| {
            all.push(Node {
                drawn,
                near,
                value: None,
                by: By::Drawing,
                from: Vec::new(),
            });
            all.len() - 1
        });
        Id { axis, n }
    }

    /// A face of the body or the axis of a turned part: known without a size.
    pub fn known(&mut self, axis: usize, value: f64, near: f64) -> Id {
        let id = self.node(axis, value, near);
        let node = &mut self.nodes[axis][id.n];
        node.value = Some(value);
        node.by = By::Body;
        id
    }

    /// `a` and `b` are the two sides of one shape and `middle` is its middle: a size from side to side can be halved there.
    pub fn across(&mut self, a: Id, b: Id, middle: Id) {
        self.halves.push([a, b, middle]);
    }

    pub fn link(&mut self, link: Link) {
        self.links.push(link);
    }

    pub fn choice(&mut self, links: Vec<Link>) {
        self.choices.push(links);
    }

    pub fn drawn(&self, id: Id) -> f64 {
        self.nodes[id.axis][id.n].drawn
    }

    /// Its value in mm: by a number, or as it is drawn.
    pub fn mm(&self, id: Id) -> f64 {
        let node = &self.nodes[id.axis][id.n];
        node.value.unwrap_or(node.drawn)
    }

    pub fn by(&self, id: Id) -> By {
        self.nodes[id.axis][id.n].by
    }

    /// The readings that its value comes from.
    pub fn from(&self, id: Id) -> &[usize] {
        &self.nodes[id.axis][id.n].from
    }

    /// The readings whose size was used for a coordinate, or was compared with two that are known.
    pub fn used(&self) -> &[usize] {
        &self.used
    }

    fn value(&self, id: Id) -> Option<f64> {
        self.nodes[id.axis][id.n].value
    }

    fn set(&mut self, id: Id, value: f64, via: Id, reading: usize) {
        let mut from = self.nodes[via.axis][via.n].from.clone();
        from.push(reading);
        let node = &mut self.nodes[id.axis][id.n];
        // The line has to agree with the number: within a hundredth of the length, and what two places on one line may differ.
        if (value - node.drawn).abs() > 2.0 * node.near + 0.01 * value.abs() {
            self.odd.push(Odd::NumberAndLine(reading));
        }
        node.value = Some(value);
        node.by = By::Number;
        node.from = from;
        self.used.push(reading);
    }

    /// One step of a size. True: a coordinate got its value.
    fn carry(&mut self, link: Link, checked: &mut Vec<usize>) -> bool {
        let (a, b) = (link.a, link.b);
        let way = if self.drawn(b) >= self.drawn(a) {
            1.0
        } else {
            -1.0
        };
        match (self.value(a), self.value(b)) {
            (Some(at), None) => self.set(b, at + way * link.value, a, link.reading),
            (None, Some(at)) => self.set(a, at - way * link.value, b, link.reading),
            (Some(one), Some(other)) => {
                if !checked.contains(&link.reading) {
                    checked.push(link.reading);
                    self.used.push(link.reading);
                    if ((one - other).abs() - link.value).abs() > 1e-6 * link.value.max(1.0) {
                        self.odd.push(Odd::TwoNumbers(link.reading));
                    }
                }
                return false;
            }
            (None, None) => {
                let sides = |h: &&[Id; 3]| (h[0] == a && h[1] == b) || (h[0] == b && h[1] == a);
                let middle = self
                    .halves
                    .iter()
                    .filter(sides)
                    .map(|h| h[2])
                    .find(|m| self.value(*m).is_some());
                let Some(m) = middle else { return false };
                let Some(at) = self.value(m) else {
                    return false;
                };
                self.set(a, at - way * link.value / 2.0, m, link.reading);
                self.set(b, at + way * link.value / 2.0, m, link.reading);
            }
        }
        true
    }

    fn carry_all(&mut self, checked: &mut Vec<usize>) {
        loop {
            let links = self.links.clone();
            let mut any = false;
            for link in links {
                any |= self.carry(link, checked);
            }
            if !any {
                return;
            }
        }
    }

    /// The group of unknown coordinates that sizes hold together, for each unknown coordinate: the smallest of the group.
    fn groups(&self) -> Vec<(Id, Id)> {
        let mut group: Vec<(Id, Id)> = Vec::new();
        for axis in 0..3 {
            for n in 0..self.nodes[axis].len() {
                let id = Id { axis, n };
                if self.value(id).is_none() {
                    group.push((id, id));
                }
            }
        }
        let of = |group: &[(Id, Id)], id: Id| group.iter().find(|g| g.0 == id).map(|g| g.1);
        for link in &self.links {
            if let (Some(a), Some(b)) = (of(&group, link.a), of(&group, link.b))
                && a != b
            {
                group.iter_mut().filter(|g| g.1 == b).for_each(|g| g.1 = a);
            }
        }
        group
    }

    /// Gives each size that fits both ways one way, so that the most groups of coordinates get a number (each group needs one
    /// size from a known coordinate). True: one was given.
    fn choose(&mut self) -> bool {
        let groups = self.groups();
        let of = |id: Id| groups.iter().find(|g| g.0 == id).map(|g| g.1);
        // For each choice: the links that lead from a known coordinate into a group.
        let mut offers: Vec<Vec<(Id, Link)>> = Vec::new();
        for links in &self.choices {
            let mut some = Vec::new();
            for link in links {
                let ends = (self.value(link.a), self.value(link.b));
                let into = match ends {
                    (Some(_), None) => of(link.b),
                    (None, Some(_)) => of(link.a),
                    _ => None,
                };
                if let Some(group) = into {
                    some.push((group, *link));
                }
            }
            offers.push(some);
        }
        let mut taken: Vec<(Id, usize, Link)> = Vec::new();
        for choice in 0..offers.len() {
            let mut seen = Vec::new();
            augment(choice, &offers, &mut taken, &mut seen);
        }
        let any = !taken.is_empty();
        let mut gone: Vec<usize> = taken.iter().map(|t| t.1).collect();
        self.links.extend(taken.iter().map(|t| t.2));
        gone.sort_unstable();
        for choice in gone.into_iter().rev() {
            self.choices.remove(choice);
        }
        any
    }

    /// Carries each number as far as it goes. After it, `mm` and `by` hold.
    pub fn solve(&mut self) {
        let mut checked = Vec::new();
        loop {
            self.carry_all(&mut checked);
            if !self.choose() {
                break;
            }
        }
        // A size that fits both ways and was needed for neither: one of its ways has to agree with what is known.
        for links in std::mem::take(&mut self.choices) {
            let known = |l: &&Link| self.value(l.a).is_some() && self.value(l.b).is_some();
            let agrees = |l: &Link| {
                let apart = (self.mm(l.a) - self.mm(l.b)).abs();
                (apart - l.value).abs() <= 1e-6 * l.value.max(1.0)
            };
            let all: Vec<&Link> = links.iter().filter(known).collect();
            let found = all
                .first()
                .map(|first| (first.reading, all.iter().any(|l| agrees(l))));
            if let Some((reading, agreed)) = found {
                self.used.push(reading);
                if !agreed {
                    self.odd.push(Odd::TwoNumbers(reading));
                }
            }
        }
    }
}

/// Kuhn's way to give each choice one group: tries to find a group for `choice`, moving others to another of their groups.
fn augment(
    choice: usize,
    offers: &[Vec<(Id, Link)>],
    taken: &mut Vec<(Id, usize, Link)>,
    seen: &mut Vec<Id>,
) -> bool {
    for (group, link) in &offers[choice] {
        if seen.contains(group) {
            continue;
        }
        seen.push(*group);
        let holder = taken.iter().position(|t| t.0 == *group);
        let free = match holder {
            None => true,
            Some(i) => {
                let other = taken[i].1;
                let moved = augment(other, offers, taken, seen);
                if moved {
                    // `other` has another group now: its old entry for this group goes.
                    if let Some(old) = taken.iter().position(|t| t.0 == *group && t.1 == other) {
                        taken.remove(old);
                    }
                }
                moved
            }
        };
        if free {
            taken.push((*group, choice, *link));
            return true;
        }
    }
    false
}
