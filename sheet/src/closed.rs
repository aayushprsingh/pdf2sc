//! A doubt that was closed: by which slice, and by what. Only Settle and Check get the right to close one, and nobody closes
//! one without a reason. The report is made from the open doubts and from this list.
//! Provenance: original code, after the plan in issue #301 of this repository.

use crate::claim::Raised;
use crate::slice::Slice;

/// The right to close a doubt. Only `Slice::closer` makes one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Closer {
    by: Slice,
}

impl Closer {
    pub fn by(&self) -> Slice {
        self.by
    }
}

impl Slice {
    /// None for every slice but Settle and Check.
    /// It keeps the honest from a slip, not more: any code can ask for the closer of Settle, so a review has to look for that.
    pub fn closer(self) -> Option<Closer> {
        self.may_close().then_some(Closer { by: self })
    }
}

/// By what a doubt is closed, in plain words for the person: "its line is as long as the number says".
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reason(String);

impl Reason {
    /// None for a reason without a word in it.
    pub fn new(words: &str) -> Option<Self> {
        let words = words.trim();
        (!words.is_empty()).then(|| Self(words.to_string()))
    }

    pub fn words(&self) -> &str {
        &self.0
    }
}

/// Nothing but `Claim::close` makes one: so each closed doubt was a doubt of a claim, and has its closer and its reason.
#[derive(Clone, Debug, PartialEq)]
pub struct Closed<D> {
    doubt: Raised<D>,
    by: Slice,
    by_what: String,
}

impl<D> Closed<D> {
    pub(crate) fn new(doubt: Raised<D>, closer: &Closer, by_what: &Reason) -> Self {
        Self {
            doubt,
            by: closer.by(),
            by_what: by_what.words().to_string(),
        }
    }

    pub fn doubt(&self) -> &Raised<D> {
        &self.doubt
    }

    /// The slice that closed it.
    pub fn by(&self) -> Slice {
        self.by
    }

    pub fn by_what(&self) -> &str {
        &self.by_what
    }
}
