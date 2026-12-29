//! A small neural net that tells which sign a picture of 20 x 20 places shows. Its numbers are in `signs.bin`; `examples/signs` made
//! them from free fonts, and says how.
//! Provenance: original code; two convolutions and two full layers are common practice.

/// Places along each side of the picture of a sign.
pub const SIDE: usize = 20;
/// Numbers beside the picture: how high, how wide, how far over the foot and below the head of its row, in heights of a capital.
pub const EXTRA: usize = 4;
pub const INPUT: usize = SIDE * SIDE + EXTRA;

/// What it can say. `|` is one plain upright stroke: an l, an I or a 1. The last one is no sign.
pub const SIGNS: &str =
    "0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz|/.,-+±=°'\"Ø():#&%[]\u{fffd}";
pub const NONE: char = '\u{fffd}';

const FIRST: usize = 12;
const SECOND: usize = 24;
const FLAT: usize = SECOND * 25 + EXTRA;
const HIDDEN: usize = 80;

static WEIGHTS: &[u8] = include_bytes!("signs.bin");

/// The numbers of one layer: for each thing that comes out a weight for each that goes in, and one more to add.
struct Layer {
    weights: Vec<f32>,
    add: Vec<f32>,
}

pub struct Net {
    layers: [Layer; 4],
}

/// How many weights and how many sums each layer has.
pub fn shape() -> [[usize; 2]; 4] {
    let out = SIGNS.chars().count();
    [
        [25 * FIRST, FIRST],
        [9 * FIRST * SECOND, SECOND],
        [FLAT * HIDDEN, HIDDEN],
        [HIDDEN * out, out],
    ]
}

impl Net {
    pub fn new() -> Option<Self> {
        Self::from_bytes(WEIGHTS)
    }

    /// For each layer the size of one step, a byte with a sign for each weight, and the sums: four bytes each, the lowest first.
    pub fn from_bytes(bytes: &[u8]) -> Option<Self> {
        let mut rest = bytes;
        let mut take = |n: usize| {
            let (own, more) = rest.split_at_checked(n)?;
            rest = more;
            Some(own)
        };
        let number = |b: &[u8]| Some(f32::from_le_bytes(b.try_into().ok()?));
        let mut layer = |[weights, sums]: [usize; 2]| {
            let step = number(take(4)?)?;
            let weights = take(weights)?.iter();
            let weights = weights.map(|b| f32::from(b.cast_signed()) * step).collect();
            let add = take(4 * sums)?.chunks(4).map(number);
            let add = add.collect::<Option<Vec<f32>>>()?;
            Some(Layer { weights, add })
        };
        let [a, b, c, d] = shape();
        let layers = [layer(a)?, layer(b)?, layer(c)?, layer(d)?];
        Some(Self { layers })
    }

    /// How likely each sign of `SIGNS` is. `input`: the picture row by row, 1 is ink; then the numbers beside it.
    pub fn likely(&self, input: &[f32; INPUT]) -> Vec<f32> {
        let [one, two, three, four] = &self.layers;
        let (picture, extra) = input.split_at(SIDE * SIDE);
        let a = one.spread(picture, [1, SIDE], [5, 2]);
        let mut b = two.spread(&a, [FIRST, SIDE / 2], [3, 1]);
        b.extend_from_slice(extra);
        let mut c = three.full(&b);
        c.iter_mut().for_each(|v| *v = v.max(0.0));
        let mut out = four.full(&c);
        let most = out.iter().copied().fold(f32::MIN, f32::max);
        out.iter_mut().for_each(|v| *v = (*v - most).exp());
        let all: f32 = out.iter().sum();
        out.iter_mut().for_each(|v| *v /= all);
        out
    }
}

impl Layer {
    fn full(&self, input: &[f32]) -> Vec<f32> {
        let rows = self.weights.chunks(input.len()).zip(&self.add);
        rows.map(|(w, add)| add + w.iter().zip(input).map(|(w, v)| w * v).sum::<f32>())
            .collect()
    }

    /// Each window of `size` places, two places apart. The pictures of `input` lie behind each other.
    fn spread(&self, input: &[f32], [deep, side]: [usize; 2], [size, pad]: [usize; 2]) -> Vec<f32> {
        let half = side / 2;
        let mut out = Vec::with_capacity(self.add.len() * half * half);
        for (w, add) in self.weights.chunks(deep * size * size).zip(&self.add) {
            for y in 0..half {
                for x in 0..half {
                    let mut sum = *add;
                    for (d, w) in w.chunks(size * size).enumerate() {
                        for (k, w) in w.iter().enumerate() {
                            let (i, j) = (2 * x + k % size, 2 * y + k / size);
                            if i >= pad && j >= pad && i - pad < side && j - pad < side {
                                sum += w * input[(d * side + j - pad) * side + i - pad];
                            }
                        }
                    }
                    out.push(sum.max(0.0));
                }
            }
        }
        out
    }
}
