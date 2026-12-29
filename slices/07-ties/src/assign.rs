//! The assignment problem, solved exactly: each row takes at most one column, each column at most one row, and the sum of
//! the weights is as large as it can be. No random choice and no clock: the limit is a count of steps, so the same input
//! gives the same answer on each computer.
//! Provenance: original code. The way is the textbook one for the assignment problem: shortest augmenting paths with a
//! price for each row and each column, one row after the other. No source was copied.

/// The steps that are left for a sheet.
#[derive(Clone, Copy, Debug)]
pub struct Work {
    left: u64,
}

impl Work {
    pub fn new(steps: u64) -> Self {
        Self { left: steps }
    }

    /// False when there are not so many left: then nothing is taken off, and the caller marks what it could not prove.
    pub(crate) fn spend(&mut self, steps: u64) -> bool {
        if steps > self.left {
            self.left = 0;
            return false;
        }
        self.left -= steps;
        true
    }

    #[cfg(test)]
    pub fn is_used_up(&self) -> bool {
        self.left == 0
    }
}

/// More cells than this are not laid out.
const MOST_CELLS: usize = 4_000_000;
const NEVER: f64 = 1e9;

/// `rows[r]`: the columns that row `r` may take, each with its weight, which is more than 0. Gives the column of each row,
/// or none for a row that stays alone, and the sum. None: the limit of steps is used up.
pub fn best(
    rows: &[Vec<(usize, f64)>],
    columns: usize,
    work: &mut Work,
) -> Option<(Vec<Option<usize>>, f64)> {
    let n = rows.len();
    // Behind the true columns one more for each row: to stay alone costs nothing.
    let m = columns + n;
    if n == 0 {
        return Some((Vec::new(), 0.0));
    }
    if n.saturating_mul(m) > MOST_CELLS || !work.spend((n * m) as u64) {
        return None;
    }
    let mut cost = vec![NEVER; n * m];
    for (r, row) in rows.iter().enumerate() {
        cost[r * m + columns + r] = 0.0;
        for (c, weight) in row.iter().filter(|(c, w)| *c < columns && *w > 0.0) {
            let cell = &mut cost[r * m + c];
            *cell = cell.min(-weight);
        }
    }
    // Prices of rows and columns, and the row of each column; all counted from 1, with 0 for "none".
    let (mut u, mut v) = (vec![0.0; n + 1], vec![0.0; m + 1]);
    let (mut row_of, mut way) = (vec![0usize; m + 1], vec![0usize; m + 1]);
    for r in 1..=n {
        row_of[0] = r;
        let mut j0 = 0;
        let mut least = vec![f64::INFINITY; m + 1];
        let mut done = vec![false; m + 1];
        loop {
            done[j0] = true;
            let (i0, mut delta, mut j1) = (row_of[j0], f64::INFINITY, 0);
            if !work.spend(m as u64) {
                return None;
            }
            for j in 1..=m {
                if done[j] {
                    continue;
                }
                let now = cost[(i0 - 1) * m + j - 1] - u[i0] - v[j];
                if now < least[j] {
                    least[j] = now;
                    way[j] = j0;
                }
                if least[j] < delta {
                    delta = least[j];
                    j1 = j;
                }
            }
            for j in 0..=m {
                if done[j] {
                    u[row_of[j]] += delta;
                    v[j] -= delta;
                } else {
                    least[j] -= delta;
                }
            }
            j0 = j1;
            if row_of[j0] == 0 {
                break;
            }
        }
        while j0 != 0 {
            let j1 = way[j0];
            row_of[j0] = row_of[j1];
            j0 = j1;
        }
    }
    let mut taken = vec![None; n];
    let mut sum = 0.0;
    for j in 1..=columns {
        let r = row_of[j];
        if r > 0 && cost[(r - 1) * m + j - 1] < 0.0 {
            taken[r - 1] = Some(j - 1);
            sum -= cost[(r - 1) * m + j - 1];
        }
    }
    Some((taken, sum))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every way to give each row a column or none, tried one after the other.
    fn by_trying(rows: &[Vec<(usize, f64)>], used: &mut Vec<usize>, r: usize) -> f64 {
        if r == rows.len() {
            return 0.0;
        }
        let mut most = by_trying(rows, used, r + 1);
        for (c, w) in &rows[r] {
            if !used.contains(c) {
                used.push(*c);
                most = most.max(w + by_trying(rows, used, r + 1));
                used.pop();
            }
        }
        most
    }

    #[test]
    fn the_nearest_first_is_not_the_best() {
        // Row 0 likes column 0 a little more than column 1, and row 1 can only take column 0.
        let rows = vec![vec![(0, 1.0), (1, 0.9)], vec![(0, 0.8)]];
        let (taken, sum) = best(&rows, 2, &mut Work::new(1000)).unwrap();
        assert_eq!(taken, vec![Some(1), Some(0)]);
        assert!((sum - 1.7).abs() < 1e-9);
    }

    #[test]
    fn it_is_as_good_as_trying_every_way() {
        let mut dice = 7u64;
        let mut roll = |sides: u64| {
            dice = dice
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            (dice >> 33) % sides
        };
        for _ in 0..300 {
            let (n, columns) = (1 + roll(6) as usize, 1 + roll(6) as usize);
            let mut rows: Vec<Vec<(usize, f64)>> = vec![Vec::new(); n];
            for row in &mut rows {
                for c in 0..columns {
                    if roll(3) > 0 {
                        row.push((c, (1 + roll(40)) as f64 / 8.0));
                    }
                }
            }
            let (taken, sum) = best(&rows, columns, &mut Work::new(1_000_000)).unwrap();
            assert!((sum - by_trying(&rows, &mut Vec::new(), 0)).abs() < 1e-9);
            let mut used: Vec<usize> = taken.iter().flatten().copied().collect();
            used.sort_unstable();
            used.dedup();
            assert_eq!(used.len(), taken.iter().flatten().count());
        }
    }

    #[test]
    fn without_steps_there_is_no_answer() {
        let rows = vec![vec![(0, 1.0)], vec![(0, 2.0)]];
        let mut work = Work::new(3);
        assert!(best(&rows, 1, &mut work).is_none());
        assert!(work.is_used_up());
    }
}
