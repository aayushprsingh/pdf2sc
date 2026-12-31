//! A watermark: large words or a sign in one pale grey, under the whole drawing. Each line and number that lies over it would hang
//! together with it. It is divided out of the picture, as light through two sheets is the product of both: its grey becomes paper,
//! and what is black over it stays black. A thin line of the same grey that touches it goes with it, and so does a wide face of the part:
//! the page says that something was taken out (sizes/left_out.rs).
//! Provenance: original code.

use super::grey::{Grey, Ink};

/// How dark it is, in hundredths of the paper. A darker face is one of the drawing.
const PALE: [usize; 2] = [10, 50];
/// So far from its most common value a grey is still the same one.
const SAME: u8 = 14;
/// So many pixels to each side of a place in a wide face have its grey: no thin line has such a place.
const DEEP: usize = 2;
/// Squares of the height of a capital: a smaller face is an arrow head or a dot.
const LEAST: usize = 4;
/// It lies across so much of the width or of the height of the sheet, in hundredths. A shaded picture of the part stands beside the views.
const ACROSS: usize = 40;

/// The picture without its watermark. None: it has none.
pub fn washed(pic: &Grey, paper: u8, cap: f64) -> Option<Grey> {
    let (w, h) = (pic.w, pic.h);
    let dark = |i: usize| paper.saturating_sub(pic.g[i]);
    let is_solid = |i: usize| {
        let same = |k: &u8| k.abs_diff(pic.g[i]) <= SAME;
        (0..=2 * DEEP).all(|j| {
            let row = i + j * w - DEEP * w - DEEP;
            pic.g[row..=row + 2 * DEEP].iter().all(same)
        })
    };
    let inner = |i: &usize| (DEEP..w.saturating_sub(DEEP)).contains(&(i % w));
    let [low, high] = PALE.map(|share| share * usize::from(paper) / 100);
    let places = (DEEP * w..h.saturating_sub(DEEP) * w).filter(inner);
    let pale = |i: &usize| (low..high).contains(&usize::from(dark(*i)));
    let solid: Vec<usize> = places.filter(pale).filter(|i| is_solid(*i)).collect();
    let mut seen = [0_usize; 256];
    solid.iter().for_each(|i| seen[usize::from(dark(*i))] += 1);
    let far = usize::from(SAME);
    let near =
        |v: &usize| -> usize { seen[v.saturating_sub(far)..(v + far).min(256)].iter().sum() };
    let grey = (low..high).max_by_key(near)?;
    let same = |i: usize| usize::from(dark(i)).abs_diff(grey) <= far;
    // The outermost pixels are never ink.
    let is_edge = |i: usize| [0, w - 1].contains(&(i % w)) || [0, h - 1].contains(&(i / w));
    let b = (0..w * h).map(|i| u8::from(same(i) && !is_edge(i)));
    let all = Ink {
        w,
        h,
        b: b.collect(),
    }
    .pieces()?;
    let mut deep = vec![0_usize; all.list.len() + 1];
    solid
        .iter()
        .for_each(|i| deep[usize::from(all.id[*i])] += 1);
    // Most of a face is its inside.
    let least = LEAST as f64 * cap * cap;
    let is_face = |id: u16, n: usize| n as f64 > least && 2 * deep[usize::from(id)] > n;
    let faces: Vec<_> = all.list.iter().filter(|p| is_face(p.id, p.n)).collect();
    let x = [
        faces.iter().map(|p| p.x0).min()?,
        faces.iter().map(|p| p.x1).max()?,
    ];
    let y = [
        faces.iter().map(|p| p.y0).min()?,
        faces.iter().map(|p| p.y1).max()?,
    ];
    if 100 * (x[1] - x[0]) < ACROSS * w && 100 * (y[1] - y[0]) < ACROSS * h {
        return None;
    }
    let mut own = vec![false; all.list.len() + 1];
    faces.iter().for_each(|p| own[usize::from(p.id)] = true);
    let mut out = pic.clone();
    let light = usize::from(paper) - grey;
    // Its soft edge, and that of a line over it, lie right beside it.
    for i in (0..w * h).filter(|i| own[usize::from(all.id[*i])]) {
        let (x, y) = (i % w, i / w);
        for v in y.saturating_sub(DEEP)..(y + DEEP + 1).min(h) {
            for k in v * w + x.saturating_sub(DEEP)..v * w + (x + DEEP + 1).min(w) {
                let clean = usize::from(pic.g[k]) * usize::from(paper) / light;
                out.g[k] = clean.min(usize::from(paper.max(pic.g[k]))) as u8;
            }
        }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 200 by 120 pixels of paper, with a black line across, over a pale band from `x0` to `x1`.
    fn sheet(x0: usize, x1: usize, band: u8) -> Grey {
        let (w, h) = (200, 120);
        let g = (0..w * h).map(|i| match (i % w, i / w) {
            (_, 60..=62) => 10,
            (x, 30..=90) if (x0..=x1).contains(&x) => band,
            _ => 250,
        });
        Grey {
            w,
            h,
            g: g.collect(),
        }
    }

    #[test]
    fn only_a_wide_pale_face_across_the_sheet_is_washed_out() {
        let clean = sheet(1, 0, 0);
        let got = washed(&sheet(40, 160, 190), 250, 10.0).expect("a watermark");
        assert!(got.g.iter().zip(&clean.g).all(|(a, b)| a.abs_diff(*b) < 8));
        // A small face beside the drawing, a dark one, and none.
        for other in [sheet(40, 70, 190), sheet(40, 160, 60), clean] {
            let side = Grey {
                h: 400,
                g: [other.g, vec![250; 200 * 280]].concat(),
                ..other
            };
            assert!(washed(&side, 250, 10.0).is_none());
        }
    }
}
