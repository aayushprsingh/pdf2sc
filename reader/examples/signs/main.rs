//! Teaches the net that reads signs on pictures, and writes `reader/src/scan/signs.bin`.
//! Usage: cargo run --release --example signs -- <out.bin> <rounds> [<old.bin> <signs>] <font.ttf>...
//! With an old net the last so many signs of `SIGNS` are added to it, and all else in it stays as it was.
//! One round is 16 384 painted signs; 400 rounds were used for 79 signs, and then 100 for the two square brackets. The fonts are free (SIL Open Font License) and are not in this
//! repository: docs/decisions names them. Provenance: original code.

mod learn;
mod marks;
mod paint;

use learn::{Numbers, Paths, Steps, one};
use paint::{Face, Lot, faces_of, sample};
use pdf2sc_reader::scan::teach::{Net, SIGNS};
use std::collections::HashMap;

const HEAP: usize = 256;
const HANDS: usize = 6;

/// One heap of signs: how the numbers have to change, how wrong they were, and how many signs were right.
fn heap(n: &Numbers, paths: &Paths, faces: &[Face], seed: u64) -> (Numbers, f32, usize) {
    let hands: Vec<_> = std::thread::scope(|s| {
        let start = |k: usize| {
            s.spawn(move || {
                let mut lot = Lot((seed * 64 + k as u64 + 1).wrapping_mul(0x9E37_79B9_7F4A_7C15));
                let mut g = Numbers::zero();
                let (mut wrong, mut right, mut done) = (0.0, 0, 0);
                while done < HEAP / HANDS {
                    let Some((input, sign)) = sample(faces, &mut lot) else {
                        continue;
                    };
                    let (w, r) = one(n, paths, &input, sign, &mut g);
                    (wrong, right, done) = (wrong + w, right + usize::from(r), done + 1);
                }
                (g, wrong, right)
            })
        };
        let all: Vec<_> = (0..HANDS).map(start).collect();
        all.into_iter().filter_map(|h| h.join().ok()).collect()
    });
    let mut out = (Numbers::zero(), 0.0, 0);
    for (mut g, wrong, right) in hands {
        out.0.add(&mut g);
        out.1 += wrong;
        out.2 += right;
    }
    out
}

/// What the finished net says about signs that it has not seen.
fn exam(net: &Net, faces: &[Face]) {
    let signs: Vec<char> = SIGNS.chars().collect();
    let mut lot = Lot(77);
    let mut mixed: HashMap<(char, char), usize> = HashMap::new();
    let (mut all, mut right, mut sure, mut sure_wrong) = (0, 0, 0, 0);
    while all < 40_000 {
        let Some((input, sign)) = sample(faces, &mut lot) else {
            continue;
        };
        let likely = net.likely(&input);
        let best = (0..likely.len()).max_by(|i, j| likely[*i].total_cmp(&likely[*j]));
        let best = best.unwrap_or(0);
        all += 1;
        right += usize::from(best == sign);
        let is_sure = likely[best] > 0.95;
        sure += usize::from(is_sure);
        sure_wrong += usize::from(is_sure && best != sign);
        if best != sign {
            *mixed.entry((signs[sign], signs[best])).or_default() += 1;
        }
    }
    println!("of {all}: {right} right, {sure} sure, {sure_wrong} of them wrong");
    let mut mixed: Vec<_> = mixed.into_iter().collect();
    mixed.sort_by_key(|m| std::cmp::Reverse(m.1));
    for ((is, said), n) in mixed.iter().take(40) {
        print!("{is}>{said} {n}  ");
    }
    println!();
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args().skip(1);
    let out = args.next().ok_or("where to write the net?")?;
    let rounds: usize = args.next().ok_or("how many rounds?")?.parse()?;
    let mut args = args.peekable();
    let mut old = None;
    if let Some(path) = args.next_if(|a| a.ends_with(".bin")) {
        let more: usize = args.next().ok_or("how many signs are new?")?.parse()?;
        let net = Numbers::with_more(&std::fs::read(path)?, more).ok_or("that is no old net")?;
        old = Some((net, more));
    }
    let mut faces = Vec::new();
    for path in args {
        faces.extend(faces_of(&std::fs::read(&path)?));
    }
    if faces.is_empty() {
        return Err("no fonts".into());
    }
    println!("{} faces", faces.len());
    let paths = Paths::new();
    let mut numbers = match &old {
        Some((net, _)) => net.clone(),
        None => Numbers::start(&mut Lot(4242)),
    };
    let mut steps = Steps::new();
    let mut seed = 1;
    for round in 0..rounds {
        let (mut wrong, mut right) = (0.0, 0);
        let left = 1.0 - round as f32 / rounds as f32;
        for _ in 0..64 {
            let (mut g, w, r) = heap(&numbers, &paths, &faces, seed);
            seed += 1;
            steps.take(&mut numbers, &mut g, HEAP as f32, 2.0e-3 * left + 2.0e-5);
            if let Some((net, more)) = &old {
                numbers.only_more(net, *more);
            }
            (wrong, right) = (wrong + w, right + r);
        }
        if round % 10 == 0 || round + 1 == rounds {
            let all = (64 * (HEAP / HANDS) * HANDS) as f32;
            println!(
                "round {round}: wrong by {:.3}, right {:.2} %",
                wrong / all,
                100.0 * right as f32 / all
            );
        }
    }
    let bytes = numbers.bytes();
    let net = Net::from_bytes(&bytes).ok_or("the net cannot be read back")?;
    exam(&net, &faces);
    std::fs::write(out, bytes)?;
    Ok(())
}
