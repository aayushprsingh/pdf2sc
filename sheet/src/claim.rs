//! A claim: the value that a slice takes, what else it can be, how far the second best is behind, and what is doubtful about it.
//! There is no percent. A claim is sure when nothing else fits or the next one is clearly worse, and when it has no open doubt.
//! Provenance: original code, after the plan in issue #301 of this repository.

use crate::closed::{Closed, Closer, Reason};
use crate::slice::Slice;

/// What is open about a claim.
#[derive(Clone, Debug, PartialEq)]
pub enum What<D> {
    /// One of the doubts of the program, such as the reader's `Doubt`.
    Doubt(D),
    /// The second best was as good, or nearly, and nobody has proved the choice yet. It stands among the doubts, so that it is
    /// handed on, closed and found when it is lost, as each of them is.
    Narrow,
}

/// A doubt or a narrow choice, and the slice that raised it. `D` is the list of doubts of the program.
#[derive(Clone, Debug, PartialEq)]
pub struct Raised<D> {
    pub by: Slice,
    pub what: What<D>,
}

/// How far the value that was taken is ahead of the second best.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Margin {
    /// Nothing else fits.
    Only,
    /// Something else fits, and clearly worse.
    Clear,
    /// The second best is as good, or nearly, here or in a claim that this one was made from: a mark or a question, never a
    /// silent choice.
    Narrow,
}

/// `T`: what is claimed. `D`: the doubts of the program.
#[derive(Clone, Debug, PartialEq)]
pub struct Claim<T, D> {
    value: T,
    others: Vec<T>,
    // Not public, so that the only ways to take a doubt away are `close`, which keeps it in a list, and `into_parts`, which
    // hands it to the caller. `lost` finds what a caller dropped then.
    doubts: Vec<Raised<D>>,
}

impl<T, D> Claim<T, D> {
    /// Nothing else fits.
    pub fn only(value: T) -> Self {
        Self {
            value,
            others: Vec::new(),
            doubts: Vec::new(),
        }
    }

    /// `others`: what else it can be, the likeliest first. Without others the margin is `Only`, whatever is said; with others it
    /// is never `Only`: `Narrow` then, which is the careful one. `by`: the slice that chose, for a narrow margin is a doubt.
    pub fn among(by: Slice, value: T, others: Vec<T>, margin: Margin) -> Self {
        let mut doubts = Vec::new();
        if !others.is_empty() && margin != Margin::Clear {
            let what = What::Narrow;
            doubts.push(Raised { by, what });
        }
        Self {
            value,
            others,
            doubts,
        }
    }

    pub fn value(&self) -> &T {
        &self.value
    }

    pub fn others(&self) -> &[T] {
        &self.others
    }

    pub fn margin(&self) -> Margin {
        if self.doubts.iter().any(|d| matches!(d.what, What::Narrow)) {
            Margin::Narrow
        } else if self.others.is_empty() {
            Margin::Only
        } else {
            Margin::Clear
        }
    }

    /// What is open about it, the oldest first: its doubts, and each narrow choice.
    pub fn doubts(&self) -> &[Raised<D>] {
        &self.doubts
    }

    /// One candidate or a clear margin, and no open doubt.
    pub fn is_sure(&self) -> bool {
        self.doubts.is_empty()
    }

    pub fn doubt(&mut self, by: Slice, what: D) {
        let what = What::Doubt(what);
        self.doubts.push(Raised { by, what });
    }

    pub fn with_doubt(mut self, by: Slice, what: D) -> Self {
        self.doubt(by, what);
        self
    }

    /// The same claim about another form of its value. Its doubts stay.
    pub fn map<U>(self, mut f: impl FnMut(T) -> U) -> Claim<U, D> {
        Claim {
            value: f(self.value),
            others: self.others.into_iter().map(f).collect(),
            doubts: self.doubts,
        }
    }

    /// This claim was made from that one, so the doubts of that one are doubts of this one too, and so is its narrow margin. They
    /// come first: they are older.
    pub fn after<U>(mut self, from: Claim<U, D>) -> Self {
        let mut all = from.doubts;
        all.append(&mut self.doubts);
        self.doubts = all;
        self
    }

    /// Takes doubts over from what this claim was made from.
    pub fn inherit(&mut self, doubts: impl IntoIterator<Item = Raised<D>>) {
        self.doubts.extend(doubts);
    }

    /// The value, the others and the doubts, with each narrow choice. Who takes a claim apart has to hand each of them on:
    /// `lost` tells when one is gone.
    pub fn into_parts(self) -> (T, Vec<T>, Vec<Raised<D>>) {
        (self.value, self.others, self.doubts)
    }

    /// Closes the doubts and narrow choices that `which` names, and writes each into `closed` with who closed it and by what.
    /// How many it were.
    pub fn close(
        &mut self,
        closer: &Closer,
        by_what: &Reason,
        which: impl Fn(&Raised<D>) -> bool,
        closed: &mut Vec<Closed<D>>,
    ) -> usize {
        let all = std::mem::take(&mut self.doubts);
        let (gone, open): (Vec<_>, Vec<_>) = all.into_iter().partition(which);
        self.doubts = open;
        let count = gone.len();
        closed.extend(gone.into_iter().map(|d| Closed::new(d, closer, by_what)));
        count
    }
}
