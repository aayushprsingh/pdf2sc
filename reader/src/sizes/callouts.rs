//! Puts the pieces of one callout at a hole together: the word REAMED over .375, TAPPED over 8-32, or a fraction in small letters
//! with its pitch behind it. Only what then reads as a hole or a thread is joined, and only when no other number is as near.
//! Provenance: port of `web/page/read-callouts.js`, of this repository.

use super::Unit;
use super::areas::Why;
use super::geometry::box_of;
use super::ground::Ground;
use super::levels::{levels_at, split};
use super::near::Near;
use super::pattern::patterns;
use super::reading::{About, Reading, Sort};
use super::run::{Run, over};
use super::threads::CUT;
use super::words::read_run;

patterns! {
    CUTTING = any_case(r"^(?:{CUT}(?: ?(?:AND|&|\+) ?{CUT})*|(?:DRILL(?:ED)? ?(?:AND|&|\+) ?)?(?:TAP(?:PED)?|THREAD(?:ED)?))[:,]?$");
    PITCH = new(r"^-\d{{1,2}}(?!\d|[.,/])");
    ENDS_IN_FRACTION = new(r"(?:^|[ -])\d+[/⁄]\d+$");
    /// Words that change nothing about the size itself.
    HARMLESS = any_case(r"^(?:THRU(?: ALL)?|counterbore|countersink)$");
    IN_LIST = new(r"^\d+\.$");
    /// It counts for all edges that are drawn like this one.
    EACH = any_case(r"^\(?TYP(?:ICAL|\.)?\)?$");
    /// So many places, and nothing else.
    PLACES = any_case(r"^\(?\d{{1,2}} ?(?:PLACES|PLCS\.?|HOLES)\)?$");
    HAND = any_case(r"^\(?(?:LH|L\.H\.?|LEFT[ -]HAND(?:ED)?)(?: THREADS?| THD)?\)?$");
    CHAMFER = any_case(r"^(?:\d+ ?X ?)?[\d.,]+ ?[X×] ?45 ?°$");
}

/// Does `b` stand right behind `a`, at most so many letters away?
fn beside(a: &Run, b: &Run, most: f64) -> bool {
    let gap = b.x0 - a.x1;
    (a.y - b.y).abs() < 0.25 * a.size.max(b.size) && gap > -0.3 * b.size && gap < most * b.size
}

/// Is `low` the next row of a text that begins with `up`?
fn is_below(up: &Run, low: &Run, ground: &Ground) -> bool {
    is_next(up, low) && !split(ground, up, low)
}

fn is_next(up: &Run, low: &Run) -> bool {
    let away = up.y - low.y;
    away > 0.8 * up.size
        && away < 1.7 * up.size
        && over(up, low) > 0.3 * (up.x1 - up.x0).min(low.x1 - low.x0)
}

/// Does a dimension line run between the letters of two rows? The last piece of a leader ends beside them.
fn between(up: &Run, low: &Run, ground: &Ground) -> bool {
    let lines = levels_at(ground, up).into_iter();
    let mut lines = lines.filter(|l| l.from.max(up.x0) + 0.5 * up.size < l.to.min(up.x1));
    lines.any(|l| l.y > low.y + 0.5 * low.size && l.y < up.y + 0.1 * up.size)
}

/// Two runs as one, with the words in the order in which a person reads them. What else the run has is that of `host`.
fn put(host: &Run, first: &Run, next: &Run, gap: &str) -> Run {
    Run {
        text: format!("{}{gap}{}", first.text, next.text),
        from: [&first.from[..], &next.from].concat(),
        x0: first.x0.min(next.x0),
        x1: first.x1.max(next.x1),
        low: first.low.min(next.low),
        high: first.high.max(next.high),
        ..host.clone()
    }
}

struct Callouts<'a> {
    runs: &'a mut Vec<Run>,
    others: &'a [Option<Why>],
    gone: Vec<bool>,
    places: Near<usize>,
    ground: &'a Ground,
    unit: Option<Unit>,
}

impl Callouts<'_> {
    fn is_free(&self, i: usize) -> bool {
        !self.gone[i] && self.others[i].is_none() && self.runs[i].frame.is_none()
    }

    fn around(&self, i: usize) -> Vec<usize> {
        let r = &self.runs[i];
        let mut out = self.places.within(box_of(&r.corners(2.0 * r.size)));
        out.retain(|k| *k != i && self.is_free(*k) && self.runs[*k].same_way(r));
        out
    }

    /// Takes `merged` for `host` when it reads as this.
    fn join(&mut self, host: usize, more: usize, merged: Run, what: impl Fn(&Reading) -> bool) {
        let reads = read_run(&merged, self.unit);
        if reads.first().is_some_and(|m| what(m) && !m.loose) {
            self.runs[host] = merged;
            self.gone[more] = true;
        }
    }

    /// 3/8 in small letters, and -16 right behind it.
    fn pitch(&mut self, i: usize) {
        let r = &self.runs[i];
        if !PITCH.is(&r.text) || self.others[i].is_some() || r.frame.is_some() {
            return;
        }
        let is_host =
            |k: &usize| ENDS_IN_FRACTION.is(&self.runs[*k].text) && beside(&self.runs[*k], r, 0.4);
        let Some(host) = self.around(i).into_iter().find(is_host) else {
            return;
        };
        let first = &self.runs[host];
        // It is read as large as its first part is, and stands as large as the second one.
        let merged = put(first, first, r, "");
        let size = r.size;
        self.join(host, i, merged, |m| m.sort == Sort::Note(About::Thread));
        if self.gone[i] {
            self.runs[host].size = size;
        }
    }

    fn word(&mut self, i: usize) {
        if !self.is_free(i) || !CUTTING.is(&self.runs[i].text) {
            return;
        }
        let word = &self.runs[i];
        let mut close = self.around(i);
        close.retain(|k| {
            let r = &self.runs[*k];
            r.has_digit()
                && (r.size - word.size).abs() < 0.15 * word.size
                && (is_below(word, r, self.ground) || beside(word, r, 1.5) || beside(r, word, 1.5))
        });
        let [host] = close[..] else { return };
        let r = &self.runs[host];
        let reads = read_run(r, self.unit);
        // What says by itself that it is something else is not changed, nor is 1. before the words of a list. A pair such as 8-32
        // can be a range alone, so there the word TAPPED says something (#45).
        let is_other = reads.first().is_some_and(|m| {
            let named = match &m.words[..] {
                [] => false,
                [one] => !is_harmless(one),
                _ => true,
            };
            !m.range && (m.sort != Sort::Length || named) && !m.loose
        });
        if is_other || IN_LIST.is(&r.text) {
            return;
        }
        let merged = if beside(r, word, 1.5) {
            put(r, r, word, " ")
        } else {
            put(r, word, r, " ")
        };
        self.join(host, i, merged, |m| {
            m.sort == Sort::Diameter || m.sort == Sort::Note(About::Thread)
        });
    }

    /// 2 X 45°, and (TYP) below or behind it. A number that is as near can be the one that is meant.
    fn typical(&mut self, i: usize) {
        if !self.is_free(i) || !EACH.is(&self.runs[i].text) {
            return;
        }
        let word = &self.runs[i];
        let mut close = self.around(i);
        close.retain(|k| {
            let r = &self.runs[*k];
            let row = |up, low| is_next(up, low) && !between(up, low, self.ground);
            let rows = row(r, word) || row(word, r);
            r.has_digit() && (rows || beside(r, word, 1.5) || beside(word, r, 1.5))
        });
        let [host] = close[..] else { return };
        let r = &self.runs[host];
        if !CHAMFER.is(&r.text) || r.y < word.y - 0.25 * r.size || beside(word, r, 1.5) {
            return;
        }
        let word = Run {
            text: "TYP".into(),
            ..word.clone()
        };
        let merged = put(r, r, &word, " ");
        self.join(host, i, merged, |m| m.sort == Sort::Note(About::Other));
    }

    /// M10, and LH right behind or below it, with nothing else that it can be for.
    fn hand(&mut self, i: usize) {
        // Two letters alone are a view's, unless they are these ones at a thread.
        let is_letter = self.others[i] == Some(Why::Letter) && self.runs[i].frame.is_none();
        let is_open = self.is_free(i) || is_letter && !self.gone[i];
        if !is_open || !HAND.is(&self.runs[i].text) {
            return;
        }
        let word = &self.runs[i];
        let mut close = self.around(i);
        close.retain(|k| self.runs[*k].has_digit());
        let [host] = close[..] else { return };
        let r = &self.runs[host];
        let is_thread = |m: &Reading| m.sort == Sort::Note(About::Thread);
        let is_row = is_next(r, word) && !between(r, word, self.ground);
        if (is_row || beside(r, word, 1.5)) && read_run(r, self.unit).first().is_some_and(is_thread)
        {
            let merged = put(r, r, word, " ");
            self.join(host, i, merged, is_thread);
        }
    }

    /// M6 or 2 X 45°, and 4 PLCS right below it, with nothing else that it can be for. A size at a line has its count from
    /// beside.rs.
    fn places(&mut self, i: usize) {
        if !self.is_free(i) || !PLACES.is(&self.runs[i].text) {
            return;
        }
        let word = &self.runs[i];
        let mut close = self.around(i);
        close.retain(|k| self.runs[*k].has_digit());
        let [host] = close[..] else { return };
        let r = &self.runs[host];
        let as_large = (r.size - word.size).abs() < 0.15 * word.size;
        if !as_large || !is_next(r, word) || between(r, word, self.ground) {
            return;
        }
        // The count of a chamfer stays in its text: the builder reads it there (chamfer_note.rs).
        let is_chamfer = CHAMFER.is(&r.text);
        let alone = read_run(r, self.unit);
        let is_thread = |m: &Reading| m.sort == Sort::Note(About::Thread);
        if !is_chamfer && !alone.first().is_some_and(is_thread) {
            return;
        }
        let many = word.text.chars().filter(char::is_ascii_digit);
        let many = many.collect::<String>().parse().ok();
        let merged = put(r, r, word, " ");
        self.join(host, i, merged, |m| match m.sort {
            Sort::Note(About::Thread) => !is_chamfer && Some(m.count) == many,
            Sort::Note(About::Other) => is_chamfer,
            _ => false,
        });
    }
}

/// Does this word say nothing that changes a size? THRU does not; THRU THRU can belong to something else.
pub fn is_harmless(word: &str) -> bool {
    HARMLESS.is(word)
}

/// Changes `runs`: what was joined is one run then. `others`: why a run is no size, as those of the title block.
pub fn callouts(
    runs: &mut Vec<Run>,
    others: &mut Vec<Option<Why>>,
    ground: &Ground,
    unit: Option<Unit>,
) {
    let mut places = Near::new(&ground.work);
    for (i, r) in runs.iter().enumerate() {
        places.add(i, box_of(&r.corners(0.0)));
    }
    let mut all = Callouts {
        gone: vec![false; runs.len()],
        runs,
        others,
        places,
        ground,
        unit,
    };
    for i in 0..all.runs.len() {
        all.pitch(i);
    }
    for i in 0..all.runs.len() {
        all.word(i);
    }
    for i in 0..all.runs.len() {
        all.typical(i);
    }
    for i in 0..all.runs.len() {
        all.hand(i);
        all.places(i);
    }
    let gone = all.gone;
    let mut left = gone.iter();
    runs.retain(|_| !left.next().is_some_and(|g| *g));
    let mut left = gone.iter();
    others.retain(|_| !left.next().is_some_and(|g| *g));
}
