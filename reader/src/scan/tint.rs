//! The colors of a picture, beside its grey (#361): how far each place is from grey, at half the size.
//! Provenance: original code; the two values of a color without its light are those of JPEG (ITU-T T.871).

/// Pixels of the grey picture on each side of a cell.
pub const CELL: usize = 2;
/// A cell is colored from so far off the paper on, and a picture with fewer such cells, in 10 000, has no colors.
const COLORED: i32 = 12;
const FEW: usize = 2;

/// How far the places of a picture are from grey: to blue and to red.
pub struct Tint {
    pub w: usize,
    pub h: usize,
    pub of: Vec<[i8; 2]>,
}

/// Collects the rows of a picture while it is unpacked.
pub struct Cells {
    w: usize,
    side: usize,
    sums: Vec<[i32; 2]>,
    held: usize,
    of: Vec<[i8; 2]>,
}

impl Cells {
    /// `wide`: of the picture as it comes; `by`: so many of its pixels become one.
    pub fn new(wide: usize, by: usize) -> Self {
        let side = CELL * by;
        let w = wide.div_ceil(side);
        Self {
            w,
            side,
            sums: vec![[0; 2]; w],
            held: 0,
            of: Vec::new(),
        }
    }

    pub fn row(&mut self, pixels: impl Iterator<Item = [u8; 4]>) {
        for (x, [r, g, b, a]) in pixels.enumerate() {
            if r == g && g == b {
                continue;
            }
            let [r, g, b, a] = [r, g, b, a].map(i32::from);
            let sum = &mut self.sums[x / self.side];
            sum[0] += (128 * b - 43 * r - 85 * g) * a / 65280;
            sum[1] += (128 * r - 107 * g - 21 * b) * a / 65280;
        }
        self.held += 1;
        if self.held == self.side {
            self.close();
        }
    }

    fn close(&mut self) {
        let n = (self.side * self.held).max(1) as i32;
        let mean = |v: i32| (v / n).clamp(-127, 127) as i8;
        self.of.extend(self.sums.iter().map(|s| s.map(mean)));
        self.sums.fill([0; 2]);
        self.held = 0;
    }

    /// None: the picture has no colors.
    pub fn finish(mut self) -> Option<Tint> {
        if self.held > 0 {
            self.close();
        }
        // White paper can be yellow on a photo of it, and all that is on it is as yellow.
        let paper = [0, 1].map(|k| {
            let mut seen = [0_usize; 256];
            for cell in &self.of {
                seen[(i32::from(cell[k]) + 128) as usize] += 1;
            }
            let most = (0..256).max_by_key(|v| seen[*v]).unwrap_or(128);
            most as i32 - 128
        });
        for cell in &mut self.of {
            for k in 0..2 {
                cell[k] = (i32::from(cell[k]) - paper[k]).clamp(-127, 127) as i8;
            }
        }
        let is_colored = |c: &&[i8; 2]| c.iter().any(|v| i32::from(*v).abs() >= COLORED);
        let colored = self.of.iter().filter(is_colored).count();
        (colored * 10_000 > FEW * self.of.len()).then_some(Tint {
            w: self.w,
            h: self.of.len() / self.w.max(1),
            of: self.of,
        })
    }
}
