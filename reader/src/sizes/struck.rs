//! A number with a line through its digits: a revision may have crossed it out. The new number, when one stands beside it or in a
//! note such as LENGTH 85 WAS 80, is offered and never taken.
//! Provenance: original code; plane geometry. The rules are in docs/decisions/301-three-silent.md.

use super::doubt::Doubt;
use super::geometry::to_segment;
use super::ground::Ground;
use super::join::Item;
use super::letters::{tidy, upper};
use super::run::{Run, over};
use crate::Text;
use crate::shapes::Point;

/// So much of a number a line has to cover.
const MOST: f64 = 0.7;
/// In heights of the letters: how far such a line can go on beside the text. A line of the drawing goes on for longer.
const BEYOND: f64 = 1.5;
/// Points: a dimension line ends at the tip of its arrow, and an extension line has one on it.
const AT_TIP: f64 = 1.5;
/// Points: the sides of a frame meet.
const CORNER: f64 = 0.5;
/// In heights of the letters: a new number stands so near.
const BESIDE: f64 = 1.5;
/// So many new numbers are named.
const NAMED: usize = 2;

/// The words of a text that have a digit, each from where to where. How wide each letter is does not matter much here.
fn numbers(t: &Text, x0: f64) -> Vec<(&str, [f64; 2])> {
    let each = t.width / t.text.chars().count().max(1) as f64;
    let mut at = 0;
    let words = t.text.split(' ').map(|word| {
        let from = at;
        at += word.chars().count() + 1;
        (word, [from, at - 1].map(|n| x0 + each * n as f64))
    });
    let is_number = |(word, _): &(&str, _)| word.contains(|c: char| c.is_ascii_digit());
    words.filter(is_number).collect()
}

/// Does this line go through the middle of the letters, from side to side? A line under or over them does not, nor does the bar
/// between two numbers. `line`: from left to right; `y`: where the letters stand.
fn is_through([a, b]: [Point; 2], [from, to]: [f64; 2], y: f64, size: f64) -> bool {
    let (left, right) = (a[0].max(from), b[0].min(to));
    if right - left < MOST * (to - from) || b[0] - a[0] < 1e-6 {
        return false;
    }
    let high = |u: f64| (a[1] + (b[1] - a[1]) * (u - a[0]) / (b[0] - a[0]) - y) / size;
    (0.05..=0.6).contains(&high((left + right) / 2.0))
        && [left, right]
            .iter()
            .all(|u| (-0.3..=1.0).contains(&high(*u)))
}

/// Is this line the side of a frame, with another line at each end that goes another way? The letters of a size in a box can stand so
/// high or low that a side runs through them. What crosses out a number ends free.
fn is_side(ends: [Point; 2], ground: &Ground) -> bool {
    let along = |[a, b]: [Point; 2]| (b[1] - a[1]).atan2(b[0] - a[0]);
    let turned = |o: [Point; 2]| (along(o) - along(ends)).sin().abs() > 0.5;
    let meets =
        |p: Point, o: [Point; 2]| o.iter().any(|q| (p[0] - q[0]).hypot(p[1] - q[1]) < CORNER);
    ends.iter().all(|p| {
        let mut others = ground.lines.iter().map(|l| l.ends);
        others.any(|o| meets(*p, o) && turned(o))
    })
}

/// The word of this run with a line through it. Two numbers that the reader found in one row still name both texts, so only what stands
/// at this one counts.
fn struck_word(r: &Run, ground: &Ground, tips: &[Point]) -> Option<String> {
    let mut texts = r.from.iter().map(|i| &ground.texts[*i]);
    texts.find_map(|t| {
        let ([x0, y], size) = (r.local(t.at), t.height);
        if x0 >= r.x1 || x0 + t.width <= r.x0 {
            return None;
        }
        let (from, to) = (x0.min(r.x0), (x0 + t.width).max(r.x1));
        let words = numbers(t, x0);
        let area = r.area(x0, x0 + t.width, y, y + 0.8 * size);
        r.lines(ground, area).into_iter().find_map(|(i, [a, b])| {
            let line = if a[0] <= b[0] { [a, b] } else { [b, a] };
            let its = &ground.lines[i];
            let has_tip = |tip: &Point| to_segment(*tip, its.ends[0], its.ends[1]) < AT_TIP;
            let can_be = !its.dash
                && line[0][0] >= from - BEYOND * size
                && line[1][0] <= to + BEYOND * size
                && !tips.iter().any(has_tip);
            let mut words = words.iter().filter(|_| can_be);
            let word = words.find(|w| is_through(line, w.1, y, size));
            word.filter(|_| !is_side(its.ends, ground))
                .map(|w| w.0.to_string())
        })
    })
}

/// The number of a word: `80`, `(80)`, `Ø80` and `80.` are one.
fn number(word: &str) -> Option<&str> {
    let word = word.trim_start_matches(['Ø', 'R', '(']);
    let word = word.trim_end_matches([')', ',', ';', ':', '.', '"']);
    let is_one = |c: char| c.is_ascii_digit() || "./".contains(c);
    let has_digit = word.contains(|c: char| c.is_ascii_digit());
    (has_digit && word.chars().all(is_one)).then_some(word)
}

fn same(a: &str, b: &str) -> bool {
    match (a.parse::<f64>(), b.parse::<f64>()) {
        (Ok(a), Ok(b)) => a == b,
        _ => a == b,
    }
}

/// What a note says that stands for this number now: 85 WAS 80, WAS 80 IS 85, FROM 80 TO 85.
fn instead(note: &str, old: &str) -> Vec<String> {
    const NOW: [&str; 8] = [
        "IS", "NOW", "TO", "BECOMES", "BECAME", "CHANGED", "->", "\u{2192}",
    ];
    let words: Vec<&str> = note.split_whitespace().collect();
    let mut out = Vec::new();
    for (i, word) in words.iter().enumerate() {
        if !number(word).is_some_and(|n| same(n, old)) {
            continue;
        }
        if let [.., new, "WAS"] = words[..i] {
            out.extend(number(new));
        }
        let behind = &words[i + 1..];
        let many = behind.iter().take_while(|w| NOW.contains(w)).count();
        if many > 0 {
            out.extend(behind.get(many).and_then(|w| number(w)));
        }
    }
    out.retain(|new| !same(new, old));
    out.into_iter().map(String::from).collect()
}

/// Is this text right beside the number, or right above or below it?
fn is_beside(r: &Run, o: &Run) -> bool {
    let along = -over(r, o) / r.size;
    let up = (r.y - o.y).abs() / r.size;
    r.same_way(o) && ((up < 0.5 && (0.0..BESIDE).contains(&along)) || (along < 0.0 && up < BESIDE))
}

/// The numbers that can be the new one, for a person to look at. `word`: the one with the line through it.
fn new_ones(item: &Item, word: &str, runs: &[Run], ground: &Ground, tips: &[Point]) -> Vec<String> {
    let (r, word) = (&item.run, upper(&tidy(word)));
    let text = upper(&tidy(&r.text));
    let all: Vec<&str> = text.split_whitespace().filter_map(number).collect();
    // A file can have each digit as a text of its own. With one number in the row that is the one.
    let old = match all[..] {
        [one] => Some(one),
        _ => number(&word),
    };
    let Some(old) = old else {
        return Vec::new();
    };
    let mut out: Vec<String> = Vec::new();
    // The new number can stand in the same row. Those of a fraction, of two limits and of 2 X 80 belong together.
    let is_one_size = r.stacked || r.pair.is_some() || r.limits.is_some();
    if !is_one_size && !text.contains(['/', 'X', '×']) {
        let others = all.iter().filter(|n| !same(n, old));
        out.extend(others.map(|n| n.to_string()));
    }
    for o in runs {
        let said = upper(&tidy(&o.text));
        let mut found = instead(&said, old);
        let its = number(&said).filter(|n| !same(n, old));
        if let Some(new) = its.filter(|_| is_beside(r, o))
            && struck_word(o, ground, tips).is_none()
        {
            found.push(new.into());
        }
        found.retain(|new| !out.contains(new));
        out.append(&mut found);
    }
    out.truncate(NAMED);
    out
}

/// Each size, thread or depth with a line through its number asks whether it still counts. `tips`: those of all arrows.
pub fn struck(items: &mut [Item], runs: &[Run], ground: &Ground, tips: &[Point]) {
    for item in items.iter_mut() {
        if let Some(word) = struck_word(&item.run, ground, tips) {
            let new = new_ones(item, &word, runs, ground, tips);
            item.heed(&Doubt::Struck(new));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{instead, is_through};

    #[test]
    fn a_line_goes_through_a_number_or_beside_it() {
        // A number from 0 to 10 that stands at 0, its letters 10 high.
        let is = |a, b| is_through([a, b], [0.0, 10.0], 0.0, 10.0);
        assert!(is([-3.0, 3.3], [13.0, 3.3]), "a line");
        assert!(is([-2.0, -1.0], [12.0, 8.0]), "one stroke of a cross");
        assert!(!is([-3.0, -1.5], [13.0, -1.5]), "under it");
        assert!(!is([-3.0, 9.0], [13.0, 9.0]), "over it");
        assert!(!is([-20.0, 3.3], [2.0, 3.3]), "it ends in the number");
        assert!(!is([5.0, -20.0], [5.0, 20.0]), "across");
    }

    #[test]
    fn a_note_can_say_the_new_number() {
        for note in [
            "3. REV B: LENGTH 85 WAS 80.",
            "LENGTH 85 WAS 80",
            "WAS 80, IS 85",
            "WAS 80 IS NOW 85",
            "CHANGED FROM 80 TO 85",
        ] {
            assert_eq!(instead(note, "80"), ["85"], "{note}");
        }
        for note in ["LENGTH WAS 80", "85 WAS 90", "80 X 85", "SEE 80 AND 85"] {
            assert!(instead(note, "80").is_empty(), "{note}");
        }
    }
}
