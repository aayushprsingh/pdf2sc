//! A count alone at a leader (#301): Ø7 stands at one of five equal holes, and `5x` at a leader to another one. It counts the size of
//! the holes that are as large as the one it leads to.
//! Provenance: original code; the case is `std-count-alone` of `tests/charts/cases`.

use super::Size;
use super::areas::Why;
use super::doubt::Doubt;
use super::finish::{LIKE, WHOLE};
use super::join::{Drawn, at_leader};
use super::letters::{tidy, upper};
use super::pattern::patterns;
use super::run::Run;
use crate::shapes::{Point, distance};

/// Points: so much larger or smaller than its circle can a size be that stands at a line beside the hole.
const NEAR: f64 = 0.4;

patterns! {
    COUNT = new(r"^\(?(\d{{1,3}}) ?(?:[X×]|PLACES?|PLCS?\.?|HOLES?)\)?$");
}

/// The circle at each size, if it has one: its middle and its radius.
pub type Rounds = [Option<(Point, f64)>];

/// Gives the counts that stand alone at leaders to their sizes. Whether so many circles are drawn is looked at too. Where two sizes can have it, or the size has another count, it asks.
pub fn counts_alone(
    sizes: &mut [Size],
    at: &Rounds,
    runs: &[Run],
    others: &mut [Option<Why>],
    drawn: &Drawn,
) {
    for (r, why) in runs.iter().zip(others) {
        if !matches!(why, Some(Why::Note | Why::Letter)) || r.frame.is_some() {
            continue;
        }
        let found = COUNT.find(&upper(&tidy(&r.text)));
        let said = found.and_then(|f| f.group(1)?.parse().ok());
        let Some(n) = said.filter(|n| *n > 0) else {
            continue;
        };
        let leads = drawn.leaders.iter();
        let mut leads = leads.filter_map(|l| at_leader(r, &l.path).map(|far| (far, l.circle)));
        let Some(first) = leads.next() else { continue };
        let (_, circle) = leads.fold(first, |a, b| if b.0 < a.0 { b } else { a });
        let circle = &drawn.circles[circle];
        if circle.sweep < WHOLE {
            continue;
        }
        let is_like =
            |i: &usize| at[*i].is_some_and(|(_, wide)| (wide - circle.radius).abs() < NEAR);
        let its: Vec<usize> = (0..sizes.len()).filter(is_like).collect();
        let whole = drawn.circles.iter().filter(|c| c.sweep > WHOLE);
        let whole =
            whole.filter(|c| c.dash == circle.dash && (c.radius - circle.radius).abs() < LIKE);
        let all: Vec<Point> = whole.map(|c| c.centre).collect();
        match its[..] {
            [] => continue,
            [one] if !sizes[one].counted && sizes[one].count == 1 => {
                (sizes[one].count, sizes[one].counted) = (n, true);
                // `count_circles` compares only a size that stands at one of the circles itself.
                let is_at = |c: &Point| at[one].is_some_and(|(own, _)| distance(own, *c) < 0.5);
                let (said, found) = (n as usize, all.len());
                if said != found && !all.iter().any(is_at) {
                    sizes[one].doubts.push(Doubt::Circles { said, found });
                }
            }
            [one] if sizes[one].count == n => {}
            _ => its
                .iter()
                .for_each(|i| sizes[*i].doubts.push(Doubt::CountElsewhere(r.text.clone()))),
        }
        *why = Some(Why::Joined);
    }
}
