//! Two limits above each other that both have the sign of the size: R.377 over R.373 (#301). All sheets are made here.
//! Original code.

mod common;

use common::drawn::{arm, one, sizes_of};
use common::{text, with};
use pdf2sc_reader::sizes::{Doubt, Sizes};

/// One leader at a round, and two rows behind its end.
fn rows(up: &str, down: &str) -> Sizes {
    let (x, y, r) = (200.0, 200.0, 20.0);
    let u = x + r + 43.0;
    sizes_of(&with(
        &(arm(x, y, r) + &text(up, u, y + 2.5) + &text(down, u, y - 9.5)),
    ))
}

fn is_near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-9
}

#[test]
fn two_limits_with_the_same_sign_are_one_size_that_asks() {
    for (up, down, said, limits) in [
        ("R.377", "R.373", "R.377", [0.0, -0.004]),
        ("\\330.750", "\\330.748", "Ø.750", [0.0, -0.002]),
        ("R.377", ".373", "R.377", [0.0, -0.004]),
        ("R9.8", "R10.2", "R9.8", [0.4, 0.0]),
    ] {
        let all = rows(up, down);
        assert_eq!(all.sizes.len(), 1, "{up} over {down}: {:#?}", all.sizes);
        let size = one(&all, said);
        let own = size.tolerance.unwrap_or_else(|| panic!("{size:?}"));
        assert!(
            is_near(own.upper, limits[0]) && is_near(own.lower, limits[1]),
            "{own:?}"
        );
        let asks = |d: &Doubt| matches!(d, Doubt::TwoLimits(..));
        assert!(size.doubts.iter().any(asks), "{:?}", size.doubts);
    }
}

#[test]
fn a_count_before_the_upper_limit_stays_a_count() {
    let all = rows("4X R.377", "R.373");
    let size = one(&all, "R.377");
    assert_eq!((all.sizes.len(), size.count), (1, 4), "{:#?}", all.sizes);
    assert!(size.tolerance.is_some_and(|t| is_near(t.lower, -0.004)));
}

/// Two sizes whose notes stand close together, each at the end of its own leader.
#[test]
fn two_rows_with_a_leader_each_are_two_sizes() {
    let (x, u) = (200.0, 303.0);
    let sheet = arm(x, 206.0, 60.0)
        + &arm(x, 194.0, 60.0)
        + &text("R.377", u, 202.5)
        + &text("R.373", u, 190.5);
    let all = sizes_of(&with(&sheet));
    for said in ["R.377", "R.373"] {
        assert_eq!(one(&all, said).tolerance, None, "{said}");
    }
}

/// Another sign is another size.
#[test]
fn a_radius_over_a_diameter_is_no_pair() {
    let all = rows("R.377", "\\330.373");
    assert_eq!(all.sizes.len(), 2, "{:#?}", all.sizes);
}
