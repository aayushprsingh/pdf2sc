//! The picture that lies behind the lines in the design: as it was read, dark on light, and not larger than a person can look at.
//! Provenance: original code.

use super::Shot;
use crate::picture::Painted;

/// It stands in the design as text, one and a third times as large.
const MOST: usize = 4_000_000;

impl Shot {
    /// `None`: it has no pixels that can be painted.
    pub fn paint(&self) -> Option<Painted> {
        let ([w, h], grey) = self.picture();
        // A whole number of pixels becomes one.
        let by = (1..).find(|k| (w / k) * (h / k) <= MOST)?;
        let [wide, high] = [w / by, h / by];
        let one = |x: usize, y: usize| {
            let all = (0..by).flat_map(|j| {
                let from = (y * by + j) * w + x * by;
                grey[from..from + by].iter()
            });
            let sum: usize = all.map(|v| usize::from(*v)).sum();
            (sum / (by * by)) as u8
        };
        let rows = (0..high).flat_map(|y| (0..wide).map(move |x| (x, y)));
        Painted::grey([wide, high], rows.map(|(x, y)| one(x, y)))
    }
}
