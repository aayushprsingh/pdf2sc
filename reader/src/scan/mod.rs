//! Reads a drawing that is only a picture: a screenshot, a scan or a saved PNG, JPEG or WebP. It finds the lines, circles, arrows and
//! letters, and gives them to the rules for the sizes as if a program had drawn them. No size from here is ever sure.
//! Provenance: port of `web/page/scan.js` and what it uses, of this repository. The letters are read by a net of our own.

mod arrows;
mod axes;
mod bare;
mod beside;
mod blunt;
mod closed;
mod fit;
mod grey;
mod heavy;
mod heights;
mod is_text;
mod joined;
mod leader;
mod letters;
mod lines;
#[cfg(test)]
mod looks;
mod marks;
mod meet;
mod net;
mod open;
#[cfg(feature = "picture")]
mod paint;
mod pens;
mod points;
mod profile;
mod rounds;
mod shade;
mod sharp;
mod sheet;
mod signs;
mod specks;
mod split;
mod square;
#[doc(hidden)]
pub mod teach;
mod text;
mod thin;
mod through;
mod tidy;
mod tones;
mod unread;
mod ways;
mod words;

pub use open::{Format, format_of};
pub use sheet::Doubtful;

use crate::{Page, Refusal};
use grey::{Grey, Ink};
use letters::Lettered;

/// Pixels: letters are made at least this high before they are looked at.
const CAP: f64 = 24.0;
/// Pixels of the picture as it came: so far a pale line is seen beside a black one.
const REACH: usize = 3;
/// The picture is only made larger when that is so many times.
const ENLARGED: f64 = 1.05;
const MOST_PIXELS: f64 = 12.5e6;
/// A picture that is open.
pub struct Shot {
    pic: Grey,
    /// It was light on dark.
    pub dark: bool,
}

impl Shot {
    pub fn open(bytes: &[u8]) -> Result<Self, Refusal> {
        let format = format_of(bytes).ok_or(Refusal::BadPicture)?;
        let (pic, dark) = open::open(bytes, format)?;
        Ok(Self { pic, dark })
    }

    /// How many pixels wide and high it is, and each in grey, row by row: dark lines on light paper.
    pub fn picture(&self) -> ([usize; 2], &[u8]) {
        ([self.pic.w, self.pic.h], &self.pic.g)
    }

    /// The page as the rules for the sizes know it, in points.
    pub fn read(&self) -> Result<Page, Refusal> {
        self.look().map_err(|why| match why {
            Refusal::TooMuch => Refusal::FullPicture,
            why => why,
        })
    }

    fn look(&self) -> Result<Page, Refusal> {
        let paper = self.pic.paper().ok_or(Refusal::Photo)?;
        let inked = specks::inked(&self.pic, paper, REACH).ok_or(Refusal::TooMuch)?;
        let heights = heights::heights(&inked.all.list);
        let first = *heights.first().ok_or(Refusal::NoNumbers)?;
        let least = heights.iter().copied().fold(first, f64::min);
        let most = (MOST_PIXELS / self.pic.g.len() as f64).sqrt();
        let by = |cap: f64| (CAP / cap).min(3.0).min(most).max(1.0);
        let lettered = |inked| letters::lettered(&self.pic, inked, paper);
        // The letters of the sizes are to be large enough. With several heights, which ones those are is known when they are read.
        let (k, seen) = if heights.len() > 1 && by(least) > ENLARGED {
            let seen = lettered(inked)?;
            let k = by(seen.cap);
            (k, (k <= ENLARGED).then_some(seen))
        } else if by(first) > ENLARGED {
            drop(inked);
            (by(first), None)
        } else {
            (1.0, Some(lettered(inked)?))
        };
        let page = if let Some(seen) = seen {
            traced(&self.pic, seen, paper)?.page()
        } else {
            let large = self.pic.enlarged(k);
            let reach = (REACH as f64 * k).round() as usize;
            let inked = specks::inked(&large, paper, reach).ok_or(Refusal::TooMuch)?;
            let seen = letters::lettered(&large, inked, paper)?;
            traced(&large, seen, paper)?.page()
        };
        if page.lines.is_empty() && page.arcs.is_empty() {
            let shaded = page.images > 0;
            return Err(if shaded {
                Refusal::Shaded
            } else {
                Refusal::Photo
            });
        }
        Ok(page)
    }
}

#[derive(Clone, Copy)]
struct Look<'a> {
    pic: &'a Grey,
    paper: u8,
    cap: f64,
}

impl<'a> Look<'a> {
    fn at(self, ink: &'a Ink) -> lines::Sight<'a> {
        lines::Sight {
            pic: self.pic,
            ink,
            paper: f64::from(self.paper),
            cap: self.cap,
        }
    }
}

fn traced(pic: &Grey, seen: Lettered, paper: u8) -> Result<sheet::Trace, Refusal> {
    let Lettered {
        ink,
        lines,
        tones,
        said,
        bars,
        cap,
        shaded,
        lies,
        unread,
    } = seen;
    lies.upright()?;
    let is_line = |i: usize| lines[i] != 0;
    let look = Look { pic, paper, cap };
    let follow = |ink: &Ink| {
        let chains = thin::thinned(ink, is_line).chains();
        look.at(ink).lines_of(chains).ok_or(Refusal::TooMuch)
    };
    // Arrows belong to the sizes, so they are in their tone.
    let (mut found, part, ink) = match &tones {
        Some(t) => (follow(&t.pale)?, Some(follow(&t.black)?), &t.pale),
        None => (follow(&ink)?, None, &ink),
    };
    let edges = tones.as_ref().map(|t| &t.black);
    let ink = arrows::Layers { ink, edges };
    let round = part.iter().flat_map(|p| &p.bows).chain(&found.bows);
    let round: Vec<lines::Bow> = round.cloned().collect();
    let mut arrows = arrows::arrows_on(ink, &mut found.strokes, &round, cap);
    leader::reached(&mut found.strokes, &arrows, &look.at(ink.ink));
    arrows.extend(arrows::arrows_on_bows(ink, &mut found.bows, cap));
    if let Some(p) = part {
        found.strokes.extend(p.strokes);
        found.bows.extend(p.bows);
    }
    let unread = unread::places(&unread, &found.strokes, &found.bows, &arrows, cap);
    let slack = tidy::Slack::of(cap);
    tidy::levelled(&mut found, &slack);
    tidy::cornered(&mut found.strokes, &slack);
    meet::joined(&mut found, &slack);
    tidy::to_circles(&mut found.strokes, &found.bows, &slack);
    tidy::tipped(&mut arrows, &found.strokes, &slack);
    let pens = pens::Pens::of(&found);
    let mut lines = pens::drawn(&found.strokes, &pens, cap);
    axes::centered(&mut lines, &found.bows, cap);
    let (dots, mut tips) = marks::marked(
        &mut lines,
        &mut found.bows,
        &mut arrows,
        &said,
        ink.ink,
        cap,
    );
    tips.extend(arrows.iter().map(|a| a.tip));
    let bare = bare::bare(&lines, &tips, &said, cap);
    // The bar of a fraction was taken out with its numbers, and the rules look for it.
    let width = lines.iter().map(|l| l.width).fold(f64::MAX, f64::min);
    lines.extend(bars.into_iter().map(|ends| pens::Drawn {
        ends,
        width,
        dash: "none",
    }));
    Ok(sheet::Trace {
        size: [pic.w, pic.h],
        cap,
        lines,
        bows: found.bows,
        arrows,
        dots,
        bare,
        said,
        pens,
        shaded,
        unread,
    })
}
