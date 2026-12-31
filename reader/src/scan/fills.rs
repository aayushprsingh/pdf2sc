//! Finds the faces of a picture that are filled with a color, one or running from tone to tone (#363): they are areas and no lines.
//! It looks at cells of a few pixels. Faces of different tones side by side are a shaded view of the part, and stay as they are.
//! Provenance: original code; textbook image processing (mean and range of cells, connected components).

use super::grey::Grey;
use std::collections::VecDeque;

/// Pixels on each side of a cell.
pub const CELL: usize = 4;
/// Of the longer side of the picture, and pixels: a fill is somewhere so wide. The head of an arrow and a thick line are not.
const WIDE: usize = 50;
const LEAST: usize = 16;
/// So far from the paper, in the color that differs most, a cell has a color of its own.
const PALE: i32 = 14;
/// In a cell of a fill the values lie so near together, and from one cell to the next they run no faster.
const RANGE: i32 = 20;
const RUN: i32 = 16;
/// Two faces side by side differ by more than this; the same face goes on behind a line with less.
const JUMP: i32 = 24;
/// Black is ink, however large it is.
const BLACK: i32 = 40;
/// A pixel further than this from the tone around it is no noise: at least, and at most.
const NOISE: [i32; 2] = [20, 40];

/// A stroke of a large letter has more than so many squares of its width, and a word has so many letters.
const SLIM: usize = 8;
const WORDS: usize = 3;

pub type Color = [u8; 3];

/// A picture in its colors.
pub struct Colors {
    pub w: usize,
    pub h: usize,
    pub c: Vec<Color>,
}

/// How far two colors are from each other, in the value that differs most.
pub fn far(a: Color, b: Color) -> i32 {
    let one = |k: usize| (i32::from(a[k]) - i32::from(b[k])).abs();
    one(0).max(one(1)).max(one(2))
}

/// How bright a color is, 0 to 255.
pub fn light(c: Color) -> i32 {
    let [r, g, b] = c.map(i32::from);
    (299 * r + 587 * g + 114 * b) / 1000
}

/// White for black, and a light red for a dark one.
pub fn turned(c: Color) -> Color {
    let sum = i32::from(c[0].max(c[1]).max(c[2])) + i32::from(c[0].min(c[1]).min(c[2]));
    c.map(|v| (i32::from(v) + 255 - sum).clamp(0, 255) as u8)
}

/// The color so far on the way from one to the other, 0 to 1.
pub fn mixed(a: Color, b: Color, part: f64) -> Color {
    let one = |k: usize| f64::from(a[k]) + (f64::from(b[k]) - f64::from(a[k])) * part;
    [one(0), one(1), one(2)].map(|v| v.round().clamp(0.0, 255.0) as u8)
}

/// The filled faces of a picture.
pub struct Fills {
    /// Cells in a row.
    pub w: usize,
    /// For each cell in a fill or near one: the color of the fill there, and how many cells it is away.
    pub tone: Vec<Option<(Color, usize)>>,
    pub paper: Color,
    pub noise: i32,
    /// Pixels: a fill is somewhere so wide.
    pub side: usize,
}

pub enum Found {
    Nothing,
    /// There are faces, but they are a shaded view, or they fade away and have no rim.
    Left,
    Fills(Fills),
}

fn side_of(w: usize, h: usize) -> usize {
    (w.max(h) / WIDE).max(LEAST)
}

/// Is there a wide place that is not as light as the edge of the sheet? Only then the colors are looked at: most pictures have none.
pub fn may_be(pic: &Grey) -> bool {
    let tile = side_of(pic.w, pic.h) / 2;
    let mut seen = [0_usize; 256];
    for x in 0..pic.w {
        seen[usize::from(pic.g[x])] += 1;
        seen[usize::from(pic.g[(pic.h - 1) * pic.w + x])] += 1;
    }
    let paper = (0..=255_u8).max_by_key(|v| seen[usize::from(*v)]);
    let paper = i32::from(paper.unwrap_or(255));
    let of_paper = |v: &u8| (i32::from(*v) - paper).abs() <= PALE;
    let wide = pic.w / tile;
    let mut above = vec![false; wide];
    for y in 0..pic.h / tile {
        let own: Vec<bool> = (0..wide)
            .map(|x| {
                (y * tile..(y + 1) * tile).all(|j| {
                    let row = j * pic.w + x * tile;
                    !pic.g[row..row + tile].iter().any(of_paper)
                })
            })
            .collect();
        if (1..wide).any(|x| own[x - 1] && own[x] && above[x - 1] && above[x]) {
            return true;
        }
        above = own;
    }
    false
}

/// The color of the sheet: nearly all of its edge has it, and a good part of the rest.
fn paper(pic: &Colors) -> Option<Color> {
    let band = (pic.w.min(pic.h) / 50).max(2);
    let is_edge = |i: usize| {
        let (x, y) = (i % pic.w, i / pic.w);
        x.min(y).min(pic.w - 1 - x).min(pic.h - 1 - y) < band
    };
    let mut seen = [[0_usize; 256]; 3];
    let mut all = 0;
    for (_, c) in pic.c.iter().enumerate().filter(|(i, _)| is_edge(*i)) {
        all += 1;
        for k in 0..3 {
            seen[k][usize::from(c[k])] += 1;
        }
    }
    let most = |k: usize| (0..=255_u8).max_by_key(|v| seen[k][usize::from(*v)]);
    let paper = [most(0)?, most(1)?, most(2)?];
    let (mut edge, mut whole) = (0, 0);
    for (i, _) in (pic.c.iter().enumerate()).filter(|(_, c)| far(**c, paper) <= PALE) {
        whole += 1;
        edge += usize::from(is_edge(i));
    }
    (5 * edge > 3 * all && 7 * whole > pic.c.len()).then_some(paper)
}

/// A picture in cells: the mean color of each, and how far its values lie apart.
struct Cells {
    w: usize,
    h: usize,
    mean: Vec<Color>,
    range: Vec<i32>,
}

impl Cells {
    fn of(pic: &Colors) -> Self {
        let (w, h) = (pic.w / CELL, pic.h / CELL);
        let (mut mean, mut range) = (Vec::with_capacity(w * h), Vec::with_capacity(w * h));
        for y in 0..h {
            for x in 0..w {
                let (mut sum, mut low, mut high) = ([0_usize; 3], [255_u8; 3], [0_u8; 3]);
                for j in 0..CELL {
                    let row = (y * CELL + j) * pic.w + x * CELL;
                    for c in &pic.c[row..row + CELL] {
                        for k in 0..3 {
                            sum[k] += usize::from(c[k]);
                            low[k] = low[k].min(c[k]);
                            high[k] = high[k].max(c[k]);
                        }
                    }
                }
                mean.push(sum.map(|s| (s / (CELL * CELL)) as u8));
                range.push(far(low, high));
            }
        }
        Self { w, h, mean, range }
    }

    /// The cell so many steps from this one, when it is on the picture.
    fn step(&self, i: usize, [x, y]: [isize; 2]) -> Option<usize> {
        let x = (i % self.w).checked_add_signed(x)?;
        let y = (i / self.w).checked_add_signed(y)?;
        (x < self.w && y < self.h).then_some(y * self.w + x)
    }
}

const WAYS: [[isize; 2]; 4] = [[1, 0], [0, 1], [-1, 0], [0, -1]];

/// The areas in which the color runs smoothly. The number of its area for each cell, from 1; and how many cells each has.
fn areas(cells: &Cells, paper: Color) -> (Vec<usize>, Vec<usize>) {
    let smooth = |i: usize| cells.range[i] <= RANGE && far(cells.mean[i], paper) > PALE;
    let mut id = vec![0; cells.mean.len()];
    let mut count = vec![0];
    let mut todo = Vec::new();
    for start in 0..id.len() {
        if id[start] != 0 || !smooth(start) {
            continue;
        }
        let own = count.len();
        id[start] = own;
        todo.push(start);
        let mut n = 0;
        while let Some(i) = todo.pop() {
            n += 1;
            for k in WAYS.iter().filter_map(|way| cells.step(i, *way)) {
                if id[k] == 0 && smooth(k) && far(cells.mean[i], cells.mean[k]) <= RUN {
                    id[k] = own;
                    todo.push(k);
                }
            }
        }
        count.push(n);
    }
    (id, count)
}

/// How wide each area is at its widest place, in cells.
fn widths(cells: &Cells, id: &[usize], areas: usize) -> Vec<usize> {
    let mut wide = vec![0; areas];
    // The largest square of cells of one area that ends at each cell.
    let mut square = vec![0_usize; id.len()];
    for i in (0..id.len()).filter(|i| id[*i] != 0) {
        let before = [[-1, 0], [0, -1], [-1, -1]].map(|way| {
            let k = cells.step(i, way).filter(|k| id[*k] == id[i]);
            k.map_or(0, |k| square[k])
        });
        square[i] = 1 + before.into_iter().min().unwrap_or(0);
        wide[id[i]] = wide[id[i]].max(square[i]);
    }
    wide
}

/// What is known of the areas together.
struct Groups {
    /// The first of the areas that are one face, for each.
    of: Vec<usize>,
    bad: Vec<bool>,
}

impl Groups {
    fn first(&self, mut a: usize) -> usize {
        while self.of[a] != a {
            a = self.of[a];
        }
        a
    }

    fn join(&mut self, a: usize, b: usize) {
        let (a, b) = (self.first(a), self.first(b));
        let (low, high) = (a.min(b), a.max(b));
        self.of[high] = low;
        self.bad[low] |= self.bad[high];
    }
}

/// Which areas are one face behind the lines on it, and which are a shaded view, or fade away.
fn grouped(cells: &Cells, id: &[usize], count: &[usize], side: usize, paper: Color) -> Groups {
    let mut out = Groups {
        of: (0..count.len()).collect(),
        bad: vec![false; count.len()],
    };
    // Pixels of a line between two faces are in so many cells.
    let line = side / 3 / CELL + 2;
    let large = |a: usize| a != 0 && count[a] * CELL * CELL >= side * side;
    let (mut jumps, mut edge, mut fades) = (
        vec![0; count.len()],
        vec![0; count.len()],
        vec![0; count.len()],
    );
    let of_paper = |i: usize| cells.range[i] <= RANGE && far(cells.mean[i], paper) <= PALE;
    for i in (0..id.len()).filter(|i| large(id[*i])) {
        let own = id[i];
        let is_edge = [i % cells.w, i / cells.w];
        let is_edge =
            is_edge.contains(&0) || is_edge[0] + 1 == cells.w || is_edge[1] + 1 == cells.h;
        // What runs off the picture is a table, a window of a program or a shadow.
        out.bad[own] |= is_edge;
        for (k, [x, y]) in WAYS.into_iter().enumerate() {
            let at = |n: usize| cells.step(i, [x * n as isize, y * n as isize]);
            let next = (1..=line).filter_map(at).find(|j| id[*j] != 0);
            if let Some(j) = next.filter(|j| k < 2 && id[*j] != own && large(id[*j])) {
                if far(cells.mean[i], cells.mean[j]) > JUMP {
                    jumps[own] += CELL;
                    jumps[id[j]] += CELL;
                } else {
                    out.join(own, id[j]);
                }
            }
            if (1..=2).filter_map(at).any(of_paper) {
                edge[own] += 1;
                let deep = cells.step(i, [-4 * x, -4 * y]).filter(|j| id[*j] == own);
                let off = |j: usize| far(cells.mean[j], paper);
                fades[own] += usize::from(deep.is_some_and(|j| 5 * off(i) < 3 * off(j)));
            }
        }
    }
    for a in 1..count.len() {
        let first = out.first(a);
        out.bad[first] |= out.bad[a] || jumps[a] >= side || 10 * fades[a] > edge[a];
    }
    out
}

pub fn found(pic: &Colors) -> Found {
    let side = side_of(pic.w, pic.h);
    let cells = Cells::of(pic);
    let Some(paper) = paper(pic).filter(|_| !cells.mean.is_empty()) else {
        return Found::Nothing;
    };
    let (id, count) = areas(&cells, paper);
    let wide = widths(&cells, &id, count.len());
    let groups = grouped(&cells, &id, &count, side, paper);
    let (mut black, mut all) = (vec![0_usize; count.len()], vec![0_usize; count.len()]);
    for i in (0..id.len()).filter(|i| id[*i] != 0) {
        let first = groups.first(id[i]);
        all[first] += 1;
        black[first] += usize::from(far(cells.mean[i], [0; 3]) < BLACK);
    }
    let mut widest = vec![0; count.len()];
    for (a, own) in wide.iter().enumerate().skip(1) {
        let first = groups.first(a);
        widest[first] = widest[first].max(*own);
    }
    let is_wide = |a: &usize| widest[*a] * CELL >= side;
    // Large words under the drawing are faces as well, but slim ones: a watermark (wash.rs).
    let slim = |a: &usize| is_wide(a) && all[*a] > SLIM * widest[*a].pow(2);
    let is_words = (1..count.len()).filter(slim).count() >= WORDS;
    let mut is_fill = vec![false; count.len()];
    let mut left = false;
    for a in (1..count.len()).filter(is_wide) {
        left |= groups.bad[a];
        is_fill[a] = !groups.bad[a] && !is_words;
    }
    let mut tone = vec![None; id.len()];
    let mut near = VecDeque::new();
    let mut ranges = [0_usize; RANGE as usize + 1];
    for i in (0..id.len()).filter(|i| id[*i] != 0) {
        let first = groups.first(id[i]);
        if is_fill[first] && 2 * black[first] <= all[first] {
            tone[i] = Some((cells.mean[i], 0));
            ranges[cells.range[i] as usize] += 1;
            near.push_back(i);
        }
    }
    if near.is_empty() {
        return if left { Found::Left } else { Found::Nothing };
    }
    let (all, mut before) = (near.len(), 0);
    let usual = ranges.iter().position(|n| {
        before += n;
        20 * before >= 19 * all
    });
    // The color goes on under the lines and the numbers on a fill, and a little beyond its rim.
    while let Some(i) = near.pop_front() {
        let Some((color, steps)) = tone[i].filter(|t| t.1 <= side / CELL) else {
            continue;
        };
        for k in WAYS.iter().filter_map(|way| cells.step(i, *way)) {
            if tone[k].is_none() {
                tone[k] = Some((color, steps + 1));
                near.push_back(k);
            }
        }
    }
    Found::Fills(Fills {
        w: cells.w,
        tone,
        paper,
        noise: (usual.unwrap_or(0) as i32).clamp(NOISE[0], NOISE[1]),
        side,
    })
}
