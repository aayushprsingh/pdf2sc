//! Views that stand on the page as pictures, as some CAD programs save shaded ones (#188): the texts and the dimension lines are
//! there, and the edges of the part are not.
//! Provenance: original code.

use super::Sizes;
use crate::Page;

/// A larger share of the page is no view: a background, or the whole sheet as a picture under its own lines.
const PAGE: f64 = 0.5;
/// A dimension line ends so near to its picture, in points.
const NEAR: f64 = 2.0;
/// So many sizes, and one of so many: one that ends at a logo by chance says nothing.
const FEWEST: usize = 2;
const SHARE: usize = 3;

impl Page {
    /// How many sizes end at a picture, and how many have a line at all. None when these are too few to say that views are
    /// pictures.
    pub fn sizes_at_pictures(&self, sizes: &Sizes) -> Option<[usize; 2]> {
        let most = self.width * self.height * PAGE;
        let small = self.picture_boxes.0.iter();
        let small: Vec<_> = small
            .filter(|a| (a[2] - a[0]) * (a[3] - a[1]) <= most)
            .collect();
        let at = |p: &[f64; 2]| {
            let on = |k: usize, a: &[f64; 4]| (a[k] - NEAR..=a[k + 2] + NEAR).contains(&p[k]);
            small.iter().any(|a| on(0, a) && on(1, a))
        };
        let placed = sizes.sizes.iter().filter(|s| !s.points.is_empty());
        let there = placed.clone().filter(|s| s.points.iter().any(at)).count();
        let all = placed.count();
        (there >= FEWEST && there * SHARE >= all).then_some([there, all])
    }
}
