//! The counterbore and the countersink of a hole: round, with or without the sign Ø, and the angle of a countersink in its name.
//! Provenance: original code (#311), from what was `parts` in `words.rs`.

use super::Unit;
use super::doubt::Doubt;
use super::measure::NUMBER;
use super::pattern::{Found, patterns};
use super::reading::{Reading, Sort};
use super::run::Run;
use super::words::{beside, read_run, unread};

patterns! {
    SINK_TURN = new(r"[ ,]*(?:[X×] ?)?({NUMBER}) ?°$");
    BORE_SIGN = new(r"[⌴⌵] ?");
}

/// The counterbore or countersink of a hole. Both are round, also without the sign Ø.
pub fn bored(r: &Run, text: &str, unit: Option<Unit>, head: &str) -> Vec<Reading> {
    let what = match text.contains('⌴') {
        true => "counterbore",
        false => "countersink",
    };
    // The angle of a countersink stands behind its diameter.
    let turn = SINK_TURN
        .find(text)
        .filter(|_| what == "countersink" && beside(r).is_empty());
    let bare = turn.as_ref().map_or(text.to_string(), Found::before);
    let head = if turn.is_some() { &bare } else { head };
    let behind = bare.strip_prefix(head);
    let own = Run {
        text: BORE_SIGN.without(if behind.is_some() { head } else { &bare }),
        after: behind.filter(|b| !b.is_empty()).map(String::from),
        ..r.clone()
    };
    let mut reads = read_run(&own, unit);
    let Some(read) = reads.first_mut().filter(|m| m.is_size()) else {
        // Its depth or its angle alone.
        for read in &mut reads {
            read.doubt(Doubt::Among(what.into()));
        }
        return if reads.is_empty() {
            unread(text)
        } else {
            reads
        };
    };
    if read.sort == Sort::Length && read.value.is_some() {
        read.sort = Sort::Diameter;
        read.text.insert(0, 'Ø');
        (read.signed, read.either) = (true, None);
    }
    read.told.push(format!("Of a {what}."));
    read.words.insert(0, what.into());
    if let Some(turn) = turn.and_then(|t| t.group(1)) {
        read.word(format!("{turn}°"));
    }
    reads
}
