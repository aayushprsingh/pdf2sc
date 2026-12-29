//! The one test for all slices: each doubt that goes into a slice comes out of it, or is in the list of the closed ones.
//! A narrow margin is one of the doubts, so a narrow claim that became sure without a closer and a reason is found too.
//! A slice's own test calls `lost` with what it got, what it gave and what was closed, and expects nothing back.
//! Provenance: original code, after the plan in issue #301 of this repository.

use crate::claim::{Claim, Raised};
use crate::closed::Closed;

/// What can have open doubts: a claim, a list of them, and each seam type that holds claims.
pub trait Carries<D> {
    /// Puts each open doubt into `all`, in the order in which it stands.
    fn doubts_into<'a>(&'a self, all: &mut Vec<&'a Raised<D>>);
}

impl<T, D> Carries<D> for Claim<T, D> {
    fn doubts_into<'a>(&'a self, all: &mut Vec<&'a Raised<D>>) {
        all.extend(self.doubts());
    }
}

impl<D, C: Carries<D>> Carries<D> for [C] {
    fn doubts_into<'a>(&'a self, all: &mut Vec<&'a Raised<D>>) {
        self.iter().for_each(|one| one.doubts_into(all));
    }
}

impl<D, C: Carries<D>> Carries<D> for Vec<C> {
    fn doubts_into<'a>(&'a self, all: &mut Vec<&'a Raised<D>>) {
        self.as_slice().doubts_into(all);
    }
}

impl<D, C: Carries<D>> Carries<D> for Option<C> {
    fn doubts_into<'a>(&'a self, all: &mut Vec<&'a Raised<D>>) {
        self.iter().for_each(|one| one.doubts_into(all));
    }
}

/// All open doubts of something.
pub fn open<D, C: Carries<D> + ?Sized>(of: &C) -> Vec<&Raised<D>> {
    let mut all = Vec::new();
    of.doubts_into(&mut all);
    all
}

/// The doubts of `before` that are neither in `after` nor in `closed`. Two equal doubts count twice: when two went in and one
/// came out, one is lost. A slice may add doubts, so `after` can have more.
pub fn lost<'a, D: PartialEq>(
    before: &[&'a Raised<D>],
    after: &[&Raised<D>],
    closed: &[Closed<D>],
) -> Vec<&'a Raised<D>> {
    let mut there: Vec<&Raised<D>> = after.to_vec();
    there.extend(closed.iter().map(Closed::doubt));
    let mut gone = Vec::new();
    for one in before {
        match there.iter().position(|d| *d == *one) {
            Some(i) => {
                there.swap_remove(i);
            }
            None => gone.push(*one),
        }
    }
    gone
}
