//! Small filled shapes of many corners: a letter or a sign that is drawn is one (#301).
//! Provenance: original code.

use crate::Page;
use crate::shapes::{Run, small};

/// A sign has fewer corners, also with eight steps for each curve.
const MOST: usize = 400;

impl Page {
    /// Keeps its box, and its corners when they can be those of a sign.
    pub(crate) fn blot(&mut self, run: &Run) {
        if let Some(area) = small(run) {
            let is_few = run.points.len() <= MOST;
            let points = is_few.then(|| run.points.clone());
            self.blots.push(area);
            self.blot_shapes.push(points.unwrap_or_default());
        }
    }
}
