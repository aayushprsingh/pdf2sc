//! Slice 8: the few readings of the whole sheet, tried side by side. A reading is a scale, or none, for each group of views.
//! The groups whose numbers can stand at places of each other are tried together; all others by themselves.
//! Provenance: original code, after the plan in issue #301 of this repository (part 2: side by side, kept narrow).

use crate::assign::Work;
use crate::scales::Tried;
use crate::whole::{Scales, Table};

/// No more readings of one cluster of groups are tried.
const MOST_READINGS: usize = 2000;

/// Groups of views that are tried together, and the parts of the sheet whose places are in them.
#[derive(Clone, Debug, Default)]
pub struct Cluster {
    pub groups: Vec<usize>,
    pub parts: Vec<usize>,
}

/// One reading of a cluster, solved.
#[derive(Clone, Debug)]
pub struct Whole {
    pub scales: Scales,
    /// For each part of the cluster the place of each of its numbers.
    pub taken: Vec<Vec<Option<usize>>>,
    pub sums: Vec<f64>,
    pub total: f64,
}

/// The clusters of a sheet. The parts whose places are in no view are one cluster without a group.
pub fn clusters(table: &Table, groups: usize) -> Vec<Cluster> {
    let mut of: Vec<usize> = (0..groups).collect();
    fn root(of: &mut [usize], mut i: usize) -> usize {
        while of[i] != i {
            of[i] = of[of[i]];
            i = of[i];
        }
        i
    }
    for part in &table.parts {
        for pair in part.groups.windows(2) {
            let (a, b) = (root(&mut of, pair[0]), root(&mut of, pair[1]));
            of[a.max(b)] = a.min(b);
        }
    }
    let mut out: Vec<(Option<usize>, Cluster)> = Vec::new();
    for (i, part) in table.parts.iter().enumerate() {
        let key = part.groups.first().map(|g| root(&mut of, *g));
        match out.iter_mut().find(|c| c.0 == key) {
            Some(c) => c.1.parts.push(i),
            None => out.push((
                key,
                Cluster {
                    groups: Vec::new(),
                    parts: vec![i],
                },
            )),
        }
    }
    for g in 0..groups {
        let key = Some(root(&mut of, g));
        if let Some(c) = out.iter_mut().find(|c| c.0 == key) {
            c.1.groups.push(g);
        }
    }
    out.into_iter().map(|c| c.1).collect()
}

/// A scale that only one tie fits says nothing: that tie always fits its own line. The sheet may name a scale, and then
/// one is enough.
fn is_witnessed(table: &Table, cluster: &Cluster, whole: &Whole, tried: &[Vec<Tried>]) -> bool {
    cluster.groups.iter().all(|g| {
        let Some(scale) = whole.scales[*g] else {
            return true;
        };
        let said = tried[*g].iter().any(|t| t.said && t.scale == scale);
        let mut fitting: Vec<usize> = Vec::new();
        for (p, taken) in cluster.parts.iter().zip(&whole.taken) {
            for (n, place) in table.parts[*p].rows.iter().zip(taken) {
                let Some(place) = place.filter(|x| table.group_of[*x] == Some(*g)) else {
                    continue;
                };
                let is_new = !fitting
                    .iter()
                    .any(|o| table.places[*o].is_same(&table.places[place]));
                if is_new && table.fits(*n, place, &whole.scales) == Some(true) {
                    fitting.push(place);
                }
            }
        }
        fitting.len() >= if said { 1 } else { 2 }
    })
}

/// Solves one reading of a cluster. None: the steps are used up.
pub fn solved(table: &Table, cluster: &Cluster, scales: Scales, work: &mut Work) -> Option<Whole> {
    let mut whole = Whole {
        scales,
        taken: Vec::new(),
        sums: Vec::new(),
        total: 0.0,
    };
    for p in &cluster.parts {
        let (taken, sum) = table.solve(&table.parts[*p], &whole.scales, &[], work)?;
        whole.taken.push(taken);
        whole.sums.push(sum);
        whole.total += sum;
    }
    Some(whole)
}

/// All readings of a cluster that hold, the best first; of two that are as good the one that was tried first, which is the
/// one that more numbers proposed. `tried`: for each group its scales. None: the steps are used up.
pub fn readings(
    table: &Table,
    cluster: &Cluster,
    tried: &[Vec<Tried>],
    work: &mut Work,
) -> Option<Vec<Whole>> {
    // For each group how many of its scales are tried; "none" comes after them.
    let mut most: Vec<usize> = cluster.groups.iter().map(|g| tried[*g].len()).collect();
    while most.iter().map(|m| m + 1).product::<usize>() > MOST_READINGS {
        let (widest, _) = most
            .iter()
            .enumerate()
            .max_by_key(|(i, m)| (**m, usize::MAX - i))?;
        most[widest] -= 1;
    }
    let mut out: Vec<Whole> = Vec::new();
    let mut at = vec![0usize; cluster.groups.len()];
    loop {
        let mut scales: Scales = vec![None; tried.len()];
        for ((g, i), m) in cluster.groups.iter().zip(&at).zip(&most) {
            scales[*g] = (i < m).then(|| tried[*g][*i].scale);
        }
        let whole = solved(table, cluster, scales, work)?;
        if is_witnessed(table, cluster, &whole, tried) {
            out.push(whole);
        }
        // The next reading: the first group goes on, and when it is through, the next one.
        let mut k = 0;
        while k < at.len() && at[k] == most[k] {
            at[k] = 0;
            k += 1;
        }
        if k == at.len() {
            break;
        }
        at[k] += 1;
    }
    let key = |w: &Whole| (w.total * 1e6).round();
    out.sort_by(|a, b| key(b).total_cmp(&key(a)));
    Some(out)
}
