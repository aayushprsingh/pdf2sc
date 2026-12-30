//! Refuses a page that takes too long to read, before it is read: hayro walks through a page to its end, and a form that
//! is drawn many times is walked through each time. This goes the same way, but it only counts, and stops at a limit.
//! Provenance: original code on the public interface of hayro-syntax (MIT or Apache-2.0).

use crate::packed::measure;
use crate::unpack::MOST_WORK;
use crate::unpack::Unmeasured::{self, TooLong};
use hayro_interpret::hayro_syntax::content::TypedIter;
use hayro_interpret::hayro_syntax::content::ops::TypedInstruction;
use hayro_interpret::hayro_syntax::object::dict::keys::{
    ANNOTS, AP, AS, BBOX, CONTENTS, F, FORM, G, H, HEIGHT, IMAGE, MASK, N, RESOURCES, SMASK,
    SUBTYPE, W, WIDTH, X_STEP, Y_STEP,
};
use hayro_interpret::hayro_syntax::object::{Array, Dict, Name, Object, Rect, Stream};
use hayro_interpret::hayro_syntax::page::{Page, Resources};
use std::borrow::Cow;

/// All that is drawn, unpacked, with each form as often as it is drawn.
const MOST_BYTES: usize = 64 << 20;
/// Forms, masks, patterns and pictures. Each takes as long as many lines, also when it is empty.
const MOST_CALLS: usize = 10_000;
/// A picture is held with a byte or more for each pixel while it is painted. One in black and white of 84 million was measured
/// to be the largest that the 128 MiB of a plugin hold: A3 with 600 dots to the inch has 70.
const MOST_PIXELS: u64 = 80 << 20;
/// hayro goes no deeper either, so a form that draws itself comes to an end.
const DEEPEST: usize = 50;
/// A comment with one of these flags is not painted: it is hidden, or only printed.
const NOT_PAINTED: u32 = 1 << 1 | 1 << 5;
/// Stands behind all that is drawn, as an operator that nobody knows: hayro says nothing when it stops before the end.
const END: &[u8] = b"\npdf2sc-end";

struct Left {
    bytes: usize,
    calls: usize,
    /// What the filters read and give on the way, which can be much more than what is drawn.
    work: usize,
    found: Found,
}

/// What is wrong with a page that can be walked through.
#[derive(Clone, Copy, Default)]
pub struct Found {
    /// Something that is drawn is damaged or missing, and hayro leaves it out, or all that comes behind the damage.
    pub damaged: bool,
    /// A picture on it has too many pixels to be painted.
    pub large_picture: bool,
}

/// Nothing is painted here, and no picture is unpacked.
pub fn check(page: &Page<'_>) -> Result<Found, Unmeasured> {
    let mut left = Left {
        bytes: MOST_BYTES,
        calls: MOST_CALLS,
        work: MOST_WORK,
        found: Found::default(),
    };
    // Before `page_stream`, which unpacks them all, and leaves out a piece that is not in the file.
    if let Some(one) = page.raw().get::<Stream<'_>>(CONTENTS) {
        left.take(&one)?;
    } else if let Some(several) = page.raw().get::<Array<'_>>(CONTENTS) {
        let mut found = 0;
        for one in several.filter_iter::<Stream<'_>>() {
            left.take(&one)?;
            found += 1;
        }
        left.found.damaged |= found < several.raw_iter().count();
    }
    let resources = page.resources();
    left.walk(page.page_stream().unwrap_or_default(), resources, 0)?;
    // What lies on the page is painted too, but it is not a part of what is read.
    let damaged = left.found.damaged;
    if let Some(all) = page.raw().get::<Array<'_>>(ANNOTS) {
        for one in all.filter_iter::<Dict<'_>>() {
            if one.get::<u32>(F).unwrap_or(0) & NOT_PAINTED == 0
                && let Some(form) = appearance(&one)
            {
                left.form(&form, resources, 0)?;
            }
        }
    }
    Ok(Found {
        damaged,
        ..left.found
    })
}

/// How a comment looks, as hayro finds it: one form, or one for each of its states.
fn appearance<'a>(comment: &Dict<'a>) -> Option<Stream<'a>> {
    match comment.get::<Dict<'_>>(AP)?.get::<Object<'_>>(N)? {
        Object::Stream(form) => Some(form),
        Object::Dict(states) => comment
            .get::<Name<'_>>(AS)
            .and_then(|state| states.get::<Stream<'_>>(state))
            .or_else(|| states.get::<Stream<'_>>(b"Off")),
        _ => None,
    }
}

impl Left {
    /// hayro leaves out what it cannot unpack, and all that comes behind a damaged place in packed data.
    fn take<'a>(&mut self, stream: &Stream<'a>) -> Result<Option<Cow<'a, [u8]>>, Unmeasured> {
        self.calls = self.calls.checked_sub(1).ok_or(TooLong)?;
        let found = measure(stream, self.bytes)?;
        self.bytes -= found.long;
        self.work = self.work.checked_sub(found.work).ok_or(TooLong)?;
        let content = stream.decoded_data().ok();
        self.found.damaged |= !found.whole || content.is_none();
        Ok(content)
    }

    fn walk(
        &mut self,
        content: &[u8],
        resources: &Resources<'_>,
        deep: usize,
    ) -> Result<(), Unmeasured> {
        let content = [content, END].concat();
        let mut ops = TypedIter::new(&content);
        let mut ended = false;
        while let Some(op) = ops.next() {
            match op {
                TypedInstruction::Fallback(name) => ended = **name == *END.trim_ascii(),
                TypedInstruction::XObject(name) => match resources.get_x_object(name.0) {
                    Some(form) => match form.dict().get::<Name<'_>>(SUBTYPE).as_deref() {
                        Some(FORM) => self.form(&form, resources, deep)?,
                        Some(IMAGE) => self.picture(&form)?,
                        _ => {}
                    },
                    None => self.found.damaged = true,
                },
                TypedInstruction::InlineImage(picture) => self.picture(picture.0)?,
                TypedInstruction::SetGraphicsState(name) => {
                    let mask = resources
                        .get_ext_g_state(name.0)
                        .and_then(|state| state.get::<Dict<'_>>(SMASK))
                        .and_then(|mask| mask.get::<Stream<'_>>(G));
                    if let Some(mask) = mask {
                        self.form(&mask, resources, deep)?;
                    }
                }
                TypedInstruction::StrokeColorNamed(color) => {
                    self.pattern(color.1, resources, deep)?;
                }
                TypedInstruction::NonStrokeColorNamed(color) => {
                    self.pattern(color.1, resources, deep)?;
                }
                _ => {}
            }
        }
        self.found.damaged |= !ended;
        Ok(())
    }

    /// Its mask is a picture too.
    fn picture(&mut self, picture: &Stream<'_>) -> Result<(), Unmeasured> {
        self.calls = self.calls.checked_sub(1).ok_or(TooLong)?;
        let dict = picture.dict();
        let masks = [SMASK, MASK].map(|key| dict.get::<Stream<'_>>(key));
        let is_large = |dict: &Dict<'_>| {
            let long = |short: &[u8], whole: &[u8]| {
                let n = dict.get::<u32>(short).or_else(|| dict.get::<u32>(whole));
                u64::from(n.unwrap_or(0))
            };
            long(W, WIDTH) * long(H, HEIGHT) > MOST_PIXELS
        };
        let mut masks = masks.iter().flatten();
        self.found.large_picture |= is_large(dict) || masks.any(|mask| is_large(mask.dict()));
        Ok(())
    }

    fn form(
        &mut self,
        form: &Stream<'_>,
        outside: &Resources<'_>,
        deep: usize,
    ) -> Result<(), Unmeasured> {
        if deep >= DEEPEST {
            return Ok(());
        }
        let Some(content) = self.take(form)? else {
            return Ok(());
        };
        match form.dict().get::<Dict<'_>>(RESOURCES) {
            Some(own) => self.walk(&content, &Resources::new(own), deep + 1),
            None => self.walk(&content, outside, deep + 1),
        }
    }

    /// A pattern is painted once for each of its tiles that reaches into one step.
    fn pattern(
        &mut self,
        name: Option<&Name<'_>>,
        resources: &Resources<'_>,
        deep: usize,
    ) -> Result<(), Unmeasured> {
        let Some(Object::Stream(pattern)) = name.and_then(|n| resources.get_pattern(n)) else {
            return Ok(());
        };
        let before = (self.bytes, self.calls, self.work);
        self.form(&pattern, resources, deep)?;
        let dict = pattern.dict();
        let tiles = |long: f64, step: &[u8]| match dict.get::<f64>(step) {
            Some(step) if step != 0.0 => (long / step).abs().ceil().max(1.0),
            _ => 1.0,
        };
        if let Some(cell) = dict.get::<Rect>(BBOX) {
            let more = tiles(cell.width(), X_STEP) * tiles(cell.height(), Y_STEP) - 1.0;
            let more = more as usize; // a number that is too large becomes the largest one
            let again = |before: usize, now: usize| {
                now.checked_sub((before - now).saturating_mul(more))
                    .ok_or(TooLong)
            };
            self.bytes = again(before.0, self.bytes)?;
            self.calls = again(before.1, self.calls)?;
            self.work = again(before.2, self.work)?;
        }
        Ok(())
    }
}
