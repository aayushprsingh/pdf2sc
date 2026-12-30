//! The general tolerance of a drawing: what holds for all sizes without one of their own.
//! Provenance: port of `generalOf` in `web/page/read-general.js`, of this repository.

use super::agree::{Common, agreed, is_nothing, together};
use super::areas::Why;
use super::gather::{Finder, LONE_X, NAMED, Said, TABLE, Used, is_strong, is_whole, short};
use super::letters::tidy;
use super::limited::Around;
use super::rows::Changes;
use super::run::Run;
use super::statement::{For, LONG, Rule, Statement, statement};
use super::{Note, Size, Unit};
use std::collections::HashSet;
use std::fmt;

/// Questions that a person gets.
const ASKED: usize = 6;

/// Why a text about tolerances is not taken.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Open {
    /// It has words that are not known.
    Words,
    Changes,
    /// It is not clear what it is for.
    Alone,
    /// Its value was not found.
    Empty,
    /// A size close by has taken it.
    Beside,
    /// The texts of the sheet do not agree.
    Two,
    /// Words around it can limit it to some sizes.
    Limited,
    /// It names another unit than the rest of the sheet.
    Unit,
}

impl fmt::Display for Open {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Words => "it has words that are not understood",
            Self::Changes => "it stands in the list of changes",
            Self::Alone => "it is not clear which sizes it is for",
            Self::Empty => "no value was found for it",
            Self::Beside => "a size close by has taken it",
            Self::Two => "the sheet says more than one thing",
            Self::Limited => "these words can limit it to some sizes",
            Self::Unit => "the sheet names more than one unit",
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Question {
    pub text: String,
    pub why: Open,
    /// What this side of a sheet that contradicts itself says.
    pub says: Option<Common>,
    /// The texts that stand in it whole, by their number on the page.
    pub(super) from: Vec<usize>,
}

/// What a drawing says about the sizes that have no tolerance of their own. It is only read for sure when it has no questions, and
/// nothing of it is written into a size.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct General {
    /// The texts that it was read from.
    pub text: String,
    pub rules: Vec<Rule>,
    pub standard: Option<String>,
    pub unit: Option<Unit>,
    pub in_title: bool,
    /// The texts agree only about the kinds of sizes that this sheet has, and say more.
    pub in_part: bool,
    /// Texts about angles that are not clear, while the rest is.
    pub angles: Vec<String>,
    pub questions: Vec<Question>,
    /// The texts that it was read from, or that it asks about, by their number on the page.
    pub(super) from: Vec<usize>,
}

impl General {
    /// Does it hold without a question?
    pub fn sure(&self) -> bool {
        self.questions.is_empty() && (self.standard.is_some() || !self.rules.is_empty())
    }
}

/// These are never asked: their numbers belong to a frame, a surface, a scale or a size.
fn is_never(why: Why) -> bool {
    matches!(
        why,
        Why::Frame
            | Why::Finish
            | Why::Letter
            | Why::Flag
            | Why::Joined
            | Why::Second
            | Why::Strange
            | Why::Scale
            | Why::Work(_)
    )
}

fn asked(questions: &[Question]) -> Vec<usize> {
    questions.iter().flat_map(|q| q.from.clone()).collect()
}

/// `others`: why a text is no size, so that no size at a line of its own is ever asked here. `units`: those that the drawing names.
/// `sizes`, `notes`: what was read.
pub fn general_of(
    runs: &[Run],
    others: &[Option<Why>],
    units: &[Unit],
    sizes: &[Size],
    notes: &[Note],
) -> General {
    let is_short = |i: &usize| runs[*i].text.chars().count() < LONG;
    let say = |i: usize| (i, statement(&runs[i].text));
    let is_free = |i: &usize| others[*i].is_some_and(|w| !is_never(w));
    let list: Vec<Said> = (0..runs.len())
        .filter(|i| is_free(i) && is_short(i))
        .filter(|i| runs[*i].frame.is_none() || others[*i] == Some(Why::Title))
        .map(say)
        .collect();
    // Texts that a size close by has taken to itself. They are never used, only asked when nothing else is found.
    let taken = |i: &usize| others[*i] == Some(Why::Joined);
    let all = (0..runs.len()).filter(|i| taken(i) && is_short(i));
    let besides: Vec<Said> = all.map(say).collect();
    let mut finder = Finder::new(runs, others);
    let changes = match list.iter().any(|(_, s)| is_strong(s)) {
        true => Changes::of(runs),
        false => Changes::default(),
    };
    finder.sort(&list, &changes);
    let named = finder.name();
    // ANGLES ±1° alone can speak of one place; near other words about tolerances it is general.
    let own = finder.used.iter().map(|u| (u.id, &u.s));
    let rest = finder.labels.iter().chain(&list).chain(&besides);
    let strong = own.chain(rest.map(|(i, s)| (*i, s)));
    let anchors: HashSet<usize> = strong.filter(|(_, s)| is_strong(s)).map(|a| a.0).collect();
    // Of each text whether it is near one of them.
    let near = |i: usize| anchors.iter().any(|o| finder.away(i, *o) < 25.0);
    let labels: Vec<(usize, Option<For>)> = finder
        .labels
        .iter()
        .filter(|(i, _)| !named.contains(i) && near(*i))
        .map(|(i, s)| (*i, s.label))
        .collect();
    let sure_ids: HashSet<usize> = finder
        .used
        .iter()
        .chain(&finder.weak)
        .map(|u| u.id)
        .filter(|i| near(*i))
        .collect();
    // .XXX without a value: it was not found. One letter X can be anything.
    for (i, label) in labels {
        match label {
            Some(For::Decimals(_)) if !LONE_X.is(&tidy(&runs[i].text)) => {
                finder.ask(i, Open::Empty);
            }
            Some(For::Angles) => finder.angles.push(i),
            _ => {}
        }
    }
    let used = std::mem::take(&mut finder.used);
    for u in used.iter().filter(|u| !sure_ids.contains(&u.id)) {
        finder.ask(u.id, Open::Alone);
    }
    let weak = std::mem::take(&mut finder.weak);
    let sure = used.iter().chain(&weak);
    let sure: Vec<&Used> = sure.filter(|u| sure_ids.contains(&u.id)).collect();
    let has_angle = |u: &&Used| u.s.rules.iter().any(|r| r.of == For::Angles);
    if sure.is_empty() || sure.iter().any(has_angle) {
        for i in std::mem::take(&mut finder.angles) {
            finder.ask(i, Open::Words);
        }
    }
    let angles = finder.angles.iter().take(3);
    let whole = |i: &&usize| is_whole(&tidy(&runs[**i].text));
    let mut out = General {
        from: angles.clone().filter(whole).copied().collect(),
        angles: angles.map(|i| short(&tidy(&runs[*i].text))).collect(),
        ..General::default()
    };
    if sure.is_empty() {
        if finder.questions.is_empty() {
            for (i, _) in finder.labels.clone().iter().filter(|(_, s)| s.speaks) {
                finder.ask(*i, Open::Empty);
            }
        }
        if finder.questions.is_empty() {
            for (i, s) in &besides {
                let text = &runs[*i].text;
                let is_rule = s.speaks || s.standard.is_some() || NAMED.is(text) || TABLE.is(text);
                if is_rule || (s.unless && !s.rules.is_empty()) {
                    finder.ask(*i, Open::Beside);
                }
            }
        }
        out.questions = finder.questions;
        out.questions.truncate(ASKED);
        out.from.extend(asked(&out.questions));
        return out;
    }
    // A value that other words can limit is not taken for all sizes, and no press takes it for them.
    let own: HashSet<usize> = sure
        .iter()
        .flat_map(|u| [Some(u.id), u.name])
        .flatten()
        .collect();
    let can = |i: &usize| others[*i].is_none_or(|w| w == Why::Joined || !is_never(w));
    let is_value = |s: &Statement| s.unknown > 0 && s.turns.iter().any(|turned| !turned);
    let values = list.iter().chain(&besides).filter(|(_, s)| is_value(s));
    let around = Around {
        runs,
        texts: (0..runs.len())
            .filter(|i| !own.contains(i) && can(i) && is_short(i))
            .collect(),
        values: values.map(|v| v.0).collect(),
        is_size: others.iter().map(Option::is_none).collect(),
    };
    let mut limits: Vec<(usize, &Used)> = Vec::new();
    for u in sure.iter().take(60) {
        let by = [Some(u.id), u.name].into_iter().flatten();
        let by = by.filter_map(|i| around.limit_of(i)).next();
        if let Some(by) = by.filter(|by| !limits.iter().any(|l| l.0 == *by)) {
            limits.push((by, u));
        }
    }
    let whole = together(sure.iter().map(|u| &u.s));
    let is_open = whole.is_none() && {
        let fair = |u: &&Used| u.s.standard.is_none() && !u.s.rules.iter().any(is_nothing);
        sure.iter().all(fair)
    };
    let rules: Vec<Rule> = sure.iter().flat_map(|u| u.s.rules.clone()).collect();
    let part = is_open.then(|| agreed(&rules, sizes, notes)).flatten();
    out.in_part = part.is_some();
    let clear = whole.or(part.map(|rules| Common {
        rules,
        standard: None,
    }));
    let mut in_units: Vec<Unit> = Vec::new();
    for unit in sure.iter().flat_map(|u| &u.s.units) {
        if !in_units.contains(unit) {
            in_units.push(*unit);
        }
    }
    out.text = finder.words_of(&sure);
    out.unit = in_units.first().copied();
    out.in_title = sure.iter().all(|u| finder.in_title(u.id));
    let mut questions = Vec::new();
    if units.iter().chain(&in_units).any(|u| *u == Unit::Mm)
        && units.iter().chain(&in_units).any(|u| *u == Unit::Inch)
    {
        questions.push(Question {
            text: short(&out.text),
            why: Open::Unit,
            says: None,
            from: finder.whole(&sure, &out.text),
        });
    }
    questions.extend(limits.iter().map(|(by, u)| {
        let (one, other) = (finder.words_of(&[u]), tidy(&runs[*by].text));
        let mut from = finder.whole(&[*u], &one);
        from.extend(is_whole(&other).then_some(*by));
        Question {
            text: format!("{}, and beside it {}", short(&one), short(&other)),
            why: Open::Limited,
            says: None,
            from,
        }
    }));
    match clear {
        Some(common) => (out.rules, out.standard) = (common.rules, common.standard),
        None => questions.extend(finder.sides(&sure, !limits.is_empty())),
    }
    questions.append(&mut finder.questions);
    questions.truncate(ASKED);
    out.from.extend(asked(&questions));
    out.questions = questions;
    if out.sure() {
        out.from.extend(sure.iter().flat_map(|u| u.ids()));
    }
    out
}
