//! The command line tool of slices 6 to 8: reads a sheet as lines of text (see `told.rs`), and prints each place, each tie
//! with its margin and its doubts, each scale, and the places without a number. It opens only the file that is named.
//!
//!     cargo run --release --example ties -- <file> [steps]
//!
//! Provenance: original code.

use pdf2sc_sheet::{Claim, Margin, Shows};
use pdf2sc_ties::{Doubt, STEPS, Way, solve, told};
use std::process::ExitCode;

fn margin<T>(claim: &Claim<T, Doubt>) -> &'static str {
    match claim.margin() {
        Margin::Only => "only",
        Margin::Clear => "clear",
        Margin::Narrow => "narrow",
    }
}

fn doubts<T>(claim: &Claim<T, Doubt>) -> String {
    let names: Vec<&str> = claim
        .doubts()
        .iter()
        .filter_map(|d| match &d.what {
            pdf2sc_sheet::What::Doubt(d) => Some(d.name()),
            // A narrow margin is told by `margin()`.
            pdf2sc_sheet::What::Narrow => None,
        })
        .collect();
    if names.is_empty() {
        "-".into()
    } else {
        names.join(",")
    }
}

fn or_dash<T: ToString>(some: Option<T>) -> String {
    some.map_or("-".into(), |s| s.to_string())
}

fn main() -> ExitCode {
    let mut args = std::env::args().skip(1);
    let Some(path) = args.next() else {
        eprintln!("Name the file of the sheet: ties <file> [steps]");
        return ExitCode::from(2);
    };
    let steps = args.next().and_then(|s| s.parse().ok()).unwrap_or(STEPS);
    let text = match std::fs::read_to_string(&path) {
        Ok(text) => text,
        Err(why) => {
            eprintln!("The file {path} cannot be read: {why}.");
            return ExitCode::from(2);
        }
    };
    let solved = match told::sheet(&text).and_then(|sheet| solve(&sheet, steps)) {
        Ok(solved) => solved,
        Err(no) => {
            eprintln!("{}", no.0);
            return ExitCode::from(1);
        }
    };
    for (i, p) in solved.places.iter().enumerate() {
        let way = match p.way {
            Way::Inside => "inside",
            Way::Outside => "outside",
            Way::Leader => "leader",
        };
        let [a, b] = p.tips;
        let round = match p.span.shows {
            Shows::Round { middle, radius } => {
                format!(" round {:.2} {:.2} {:.2}", middle[0], middle[1], radius)
            }
            _ => String::new(),
        };
        println!(
            "place {i} view {} {way} tips {:.2} {:.2} {:.2} {:.2} feet {:.2} {:.2} {:.2} {:.2}{round}",
            or_dash(p.span.view),
            a[0],
            a[1],
            b[0],
            b[1],
            p.span.from[0],
            p.span.from[1],
            p.span.to[0],
            p.span.to[1],
        );
    }
    for claim in &solved.ties {
        let t = claim.value();
        let others: Vec<String> = claim.others().iter().map(|o| or_dash(o.span)).collect();
        println!(
            "tie {} place {} {} margin {} stands {} fits {} others {} doubts {}",
            t.reading,
            or_dash(t.span),
            if claim.is_sure() { "sure" } else { "marked" },
            margin(claim),
            if t.stands { "yes" } else { "no" },
            t.fits.map_or("-", |f| if f { "yes" } else { "no" }),
            if others.is_empty() {
                "-".into()
            } else {
                others.join(",")
            },
            doubts(claim),
        );
    }
    for (v, claim) in solved.scales.iter().enumerate() {
        println!(
            "scale {v} points_per_unit {} {} others {} doubts {}",
            or_dash(claim.value().map(|u| format!("{:.5}", 1.0 / u))),
            if claim.is_sure() { "sure" } else { "marked" },
            claim.others().len(),
            doubts(claim),
        );
    }
    for p in &solved.bare {
        println!("bare {p}");
    }
    println!("proven {}", if solved.proven { "yes" } else { "no" });
    ExitCode::SUCCESS
}
