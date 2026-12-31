//! What was left out of a picture before it was read, in sentences for the person: it can be a part of the drawing.
//! Provenance: original code.

use super::asides::{Aside, Topic, plain};
use crate::Page;

/// Small pieces of a crowded picture, and a watermark.
pub fn of_picture(page: &Page) -> [Option<Aside>; 2] {
    let left = page.lines_left;
    let crowded = || Aside {
        topic: Topic::Crowded,
        text: format!(
            "This picture is full of small pieces, such as dust, a rough margin or very small text, and not all were followed: {left} were left out, the shortest and what lies outside of the frame of the sheet. Sizes can be missing: compare the sizes with the drawing."
        ),
        each: plain(vec![left.to_string()]),
    };
    let washed = || {
        Aside {
        topic: Topic::Washed,
        text: "A watermark or another wide, pale grey face was taken out of this picture before it was read, and pale lines that touch it went with it. Lines or sizes can be missing: compare the drawing.".into(),
        each: plain(vec!["1".into()]),
    }
    };
    [(left > 0).then(crowded), page.washed.then(washed)]
}
