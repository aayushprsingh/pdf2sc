//! Reads a drawing that is only a picture: a screenshot, a scan or a saved PNG, JPEG or WebP. It finds the lines, circles, arrows and
//! letters, and gives them to the rules for the sizes as if a program had drawn them. No size from here is ever sure.
//! Provenance: port of `web/page/scan.js` and what it uses, of this repository. The letters are read by a net of our own.

mod arrows;
mod axes;
mod bare;
mod beside;
mod blunt;
mod closed;
mod continued;
mod crowd;
mod dots;
mod fit;
mod floors;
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
mod meant;
mod meet;
mod mirror;
mod net;
mod open;
#[cfg(feature = "picture")]
mod paint;
mod passes;
mod pens;
mod points;
mod profile;
mod rejoined;
mod round_arrows;
mod rounds;
mod shade;
mod sharp;
mod sheet;
mod signs;
mod slash;
mod slim;
mod specks;
mod split;
mod square;
mod tail;
#[doc(hidden)]
pub mod teach;
mod text;
mod thin;
mod through;
mod tidy;
mod tones;
mod twofold;
mod unread;
mod walls;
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
/// Pieces of ink: with more of them a first look, only to know how much larger the picture is to be, takes too long.
const FIRST_LOOK: usize = 2000;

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
        let lettered = |inked| letters::lettered(&self.pic, inked, paper, 0);
        // The letters of the sizes are to be large enough. With several heights, which ones those are is known when they are read.
        let is_quick = inked.all.list.len() <= FIRST_LOOK;
        let page = if heights.len() > 1 && by(least) > ENLARGED && is_quick {
            let seen = lettered(inked)?;
            let k = by(seen.cap);
            if k > ENLARGED {
                self.larger(k, paper, seen.looked)?
            } else {
                traced(&self.pic, seen, paper)?.page()
            }
        } else if by(first) > ENLARGED {
            drop(inked);
            match self.larger(by(first), paper, 0) {
                // It can still be read as it came: each speck of a larger one is a larger piece of ink.
                Err(Refusal::TooMuch) if !is_quick => {
                    let inked = specks::inked(&self.pic, paper, REACH).ok_or(Refusal::TooMuch)?;
                    traced(&self.pic, lettered(inked)?, paper)?.page()
                }
                page => page?,
            }
        } else {
            traced(&self.pic, lettered(inked)?, paper)?.page()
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

    /// The page from a picture that is made `k` times larger. `spent`: how many pieces were looked at before.
    fn larger(&self, k: f64, paper: u8, spent: usize) -> Result<Page, Refusal> {
        let large = self.pic.enlarged(k);
        let reach = (REACH as f64 * k).round() as usize;
        let inked = specks::inked(&large, paper, reach).ok_or(Refusal::TooMuch)?;
        let seen = letters::lettered(&large, inked, paper, spent)?;
        Ok(traced(&large, seen, paper)?.page())
    }
}

#[derive(Clone, Copy)]
struct Look<'a> {
    pic: &'a Grey,
    paper: u8,
    cap: f64,
    /// The frame of the sheet, when it has one.
    frame: Option<[f64; 4]>,
}

impl<'a> Look<'a> {
    fn at(self, ink: &'a Ink) -> lines::Sight<'a> {
        lines::Sight {
            pic: self.pic,
            ink,
            paper: f64::from(self.paper),
            cap: self.cap,
            frame: self.frame,
        }
    }
}

fn traced(pic: &Grey, seen: Lettered, paper: u8) -> Result<sheet::Trace, Refusal> {
    let Lettered {
        ink,
        lines,
        tones,
        mut said,
        bars,
        cap,
        shaded,
        lies,
        unread,
        frame,
        looked: _,
    } = seen;
    lies.upright()?;
    let is_line = |i: usize| lines[i] != 0;
    let look = Look {
        pic,
        paper,
        cap,
        frame,
    };
    let follow = |ink: &Ink| {
        let chains = thin::thinned(ink, is_line).chains();
        let mut found = look.at(ink).lines_of(chains);
        continued::completed(&mut found, look.at(ink).slip());
        found
    };
    // Arrows and dots belong to the sizes, so they are in their tone.
    let (mut found, part, ink) = match &tones {
        Some(t) => (follow(&t.pale), Some(follow(&t.black)), &t.pale),
        None => (follow(&ink), None, &ink),
    };
    let dots = dots::dots(ink, cap, is_line);
    if let Some(p) = &part {
        found.left += p.left;
        found.margin |= p.margin;
    }
    let mut outside = Vec::new();
    if let Some(frame) = frame.filter(|_| found.margin) {
        // What looks like letters out there is no drawing either. The person is told what it says.
        let is_in = |s: &text::Said| crowd::inside(&frame, s.at, 0.5 * cap);
        (said, outside) = said.into_iter().partition(is_in);
    }
    let sight = look.at(ink);
    let edges = tones.as_ref().map(|t| &t.black);
    let layers = arrows::Layers {
        sight: &sight,
        edges,
    };
    let round = part.iter().flat_map(|p| &p.bows).chain(&found.bows);
    let round: Vec<lines::Bow> = round.cloned().collect();
    continued::continued(&mut found, &round, sight.slip(), cap);
    let round = [round, found.bows.clone()].concat();
    let mut arrows = arrows::arrows_on(layers, &mut found.strokes, &round);
    leader::reached(&mut found.strokes, &arrows, &sight);
    arrows.extend(round_arrows::arrows_on_bows(layers, &mut found.bows));
    if let Some(p) = part {
        found.strokes.extend(p.strokes);
        found.bows.extend(p.bows);
    }
    leader::unweighed(&mut found.strokes, &arrows);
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
    walls::walls(&mut lines, cap);
    let mut tips = marks::slashed(&mut lines, &mut found.bows, &mut arrows, &said, ink, cap);
    tips.extend(arrows.iter().map(|a| a.tip));
    tips.extend(dots.iter().map(|d| d.centre));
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
        left: found.left,
        bows: found.bows,
        arrows,
        dots,
        bare,
        said,
        outside,
        pens,
        shaded,
        unread,
    })
}
