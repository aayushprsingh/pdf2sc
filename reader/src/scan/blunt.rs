//! Arrow heads that a screenshot has blurred: the tip is as thick as its line, and the back is as wide for a third of its length. Such a one
//! is taken only where it touches a line that crosses there: from that line on it never gets thinner, and then it ends at once.
//! Provenance: original code.

/// Where one is, in steps along its line.
#[derive(Debug, PartialEq)]
pub struct Blunt {
    pub back: usize,
    /// The first and the last step of the line that it touches.
    pub at: [usize; 2],
    pub wide: f64,
}

/// `out`: how thick the ink is at each step, below zero when it lies to one side only. `plain`: of the line without an arrow. `tall`: so
/// thick is a line that crosses.
pub fn blunt(out: &[f64], plain: f64, tall: f64, cap: f64) -> Vec<Blunt> {
    let mut all = Vec::new();
    let mut from = None;
    for i in 0..=out.len() {
        if out.get(i).is_some_and(|v| v.abs() >= tall) {
            from.get_or_insert(i);
        } else if let Some(first) = from.take() {
            let at = [first, i - 1];
            let behind = &out[i..];
            let before: Vec<f64> = out[..first].iter().rev().copied().collect();
            let on = |side: &[f64]| beside(side, plain, cap);
            all.extend(on(behind).map(|(k, wide)| Blunt {
                back: i + k,
                at,
                wide,
            }));
            all.extend(on(&before).map(|(k, wide)| Blunt {
                back: first - 1 - k,
                at,
                wide,
            }));
        }
    }
    all
}

/// The arrow that begins with the first step, right beside the line that crosses: where its back is, and how wide it is.
fn beside(side: &[f64], plain: f64, cap: f64) -> Option<(usize, f64)> {
    // The corner to the crossing line is round.
    let round = (0.1 * cap) as usize;
    let least = plain + 0.14 * cap;
    let mut most = 0.0_f64;
    let mut back = None;
    for (k, v) in side.iter().copied().enumerate().skip(round) {
        if k as f64 > 1.7 * cap || v < plain - 1.0 {
            return None;
        }
        if most >= least && v <= plain + 0.5 {
            back = Some(k);
            break;
        }
        // It ends at once.
        let ends = most >= least && v < most - 1.0;
        let long = side[k..].iter().take_while(|v| **v > plain + 0.5).count();
        if v < most - 1.0 && !(ends && long as f64 <= 0.12 * cap) {
            return None;
        }
        most = most.max(v);
    }
    let last = side[..back?].iter().rposition(|v| *v >= most - 1.0)?;
    let long = (last + 1) as f64;
    let tip = &side[round..round + (last.saturating_sub(round) / 3).max(1)];
    let mean = tip.iter().sum::<f64>() / tip.len() as f64;
    let is = (0.55 * cap..1.6 * cap).contains(&long) && most < 0.8 * long && mean < most - 1.5;
    is.then_some((last, most))
}

#[cfg(test)]
mod tests {
    use super::{Blunt, blunt};

    /// As it was measured on a blurred screenshot, with letters 25 pixels high.
    #[test]
    fn a_blurred_arrow_is_found_at_its_line_only() {
        let arrow = [
            8.5, 6.5, 6.5, 5.5, 5.5, 5.5, 5.5, 5.5, 6.5, 6.5, 6.5, 7.5, 8.5, 8.5, 8.5, 8.5, 8.5,
            8.5, 8.5, 7.5, 5.5, 4.5,
        ];
        let line = [4.5; 30];
        let all = [&[0.0, 53.0, 53.0][..], &arrow, &line].concat();
        let want = |back, at| Blunt {
            back,
            at,
            wide: 8.5,
        };
        assert_eq!(blunt(&all, 4.5, 40.0, 25.0), [want(22, [1, 2])]);
        let turned: Vec<f64> = all.iter().rev().copied().collect();
        let n = all.len() - 1;
        assert_eq!(
            blunt(&turned, 4.5, 40.0, 25.0),
            [want(n - 22, [n - 2, n - 1])]
        );
        // Without the line that crosses, and a line that only gets thicker, there is none.
        assert!(blunt(&all[3..], 4.5, 40.0, 25.0).is_empty());
        let wedge = [&[53.0][..], &arrow[1..19], &[8.5; 40]].concat();
        assert!(blunt(&wedge, 4.5, 40.0, 25.0).is_empty());
    }
}
