//! The order in which a person sees the sizes.
//! Provenance: original code; moved out of read.rs.

use super::Size;

/// What does not fit or has no line stands first, then what needs a look; each from top to bottom.
pub fn order(sizes: &mut [Size]) {
    let worry = |s: &Size| match s.fits {
        _ if s.points.is_empty() || s.value.is_none() => 0,
        Some(false) => 0,
        _ if s.doubts.is_empty() && !s.reference => 2,
        _ => 1,
    };
    sizes.sort_by(|a, b| {
        let by_place = a.at[1]
            .total_cmp(&b.at[1])
            .then(a.at[0].total_cmp(&b.at[0]));
        worry(a).cmp(&worry(b)).then(by_place)
    });
}
