//! What makes a size doubtful, each with one plain sentence for the person.
//! Provenance: the doubts are those of `web/page/read.js`, `web/page/read-words.js` and `web/page/read-beside.js`, of this
//! repository.

use super::Unit;
use super::odd::Odd;
pub use super::word_behind::Word;
use std::fmt;

/// So many texts are named in one sentence.
const MOST: usize = 6;

/// What a text beside a size was taken as.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Taken {
    Tolerance,
    Count,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Doubt {
    /// The text gives no value: why.
    NoValue(String),
    /// The number has a unit that the drawing is not set to.
    OtherUnit(Unit),
    /// No unit stands at it, and its line fits only when it is in this one, which is not that of the sheet (#301).
    TakenIn(Unit),
    /// A fraction without a unit on a sheet in mm, taken in inches: its line does not say that.
    Fraction,
    /// Some lines of the sheet fit in mm and as many in inches.
    WhichUnit,
    /// It is written as numbers in this unit are, and no line says that it is in the one of the sheet.
    LooksLike(Unit),
    /// A depth that names no unit, behind a hole whose own unit is not sure.
    DepthUnit,
    /// A letter of it cannot be read.
    Strange,
    OddSign,
    /// Letters that are drawn as lines stand at it.
    DrawnText,
    /// Something is drawn before or behind it, in the place of a sign, that no rule knows (guard.rs).
    Beside,
    CrossedBar,
    /// The signs of a diameter and of a radius.
    TwoSigns,
    /// A number that no rule knows.
    Unread(String),
    /// A size with other words at it.
    Among(String),
    Word(Word),
    Fit(String),
    /// A word such as DRILL says that it is a diameter.
    ByWord(String),
    DrillNumber,
    /// Its tolerance, or the words of it that are not understood.
    Tolerance(String),
    MoreTolerances(String),
    OneLimit(String),
    /// The upper limit, which is the size, and the lower one.
    TwoLimits(String, String),
    /// Numbers close to it, which can be limits of the same size.
    MaybeLimits(Vec<String>),
    /// Two texts can be the other limit of this one.
    TwoSides(String),
    Chamfer(String),
    /// A note that can be a chamfer, or something else.
    MaybeChamfer(&'static str),
    /// It is not known whether this belongs to the hole or to its depth.
    HoleOrDepth(String),
    Count(String),
    /// 10 x 60: ten times 60, or 10 by 60.
    TimesOrBy(u32, String),
    MaybePitch(String, String),
    BehindCount(String),
    /// A thread that can also be a range.
    Range(String, String),
    /// A length or a drill stands behind a thread.
    Measured,
    Clearance,
    Bracket,
    SquareBrackets,
    /// The number beside it is not this one in the other unit.
    NotTheSame {
        own: String,
        other: String,
        /// In mm. None: it is no number that can be meant.
        apart: Option<f64>,
    },
    /// The two units say the same only when the inches are rounded.
    Rough(String),
    /// What the size in the other unit has, and this one has not.
    OtherSays(String),
    /// A number in brackets can be a count.
    MaybeCount(String),
    NotJoined,
    DoesNotFit,
    /// It does not either, and a line under it says why.
    Underlined,
    /// Some lines of the page may be hidden, and nobody knows which.
    UnsureLines,
    /// The file names a font that it does not have.
    FontMissing,
    AsNear,
    OnlyFits,
    Pushed,
    /// A place beside it is just as long and has no number.
    Twin,
    NoSign,
    /// The letter n is read as Ø, and no circle shows that it is.
    LetterN,
    /// The file does not name this sign: only its shape tells it, and nothing on the sheet confirms it.
    ByShape(char),
    OtherCircle,
    /// One arrow stands for several sizes, and the circles do not show which of them has this one.
    WhichCircle,
    /// Another number of circles is drawn than the callouts of this size say.
    Circles {
        said: usize,
        found: usize,
    },
    /// It stands where a number is seldom a size.
    Where(&'static str),
    Near(String),
    /// As near to another size as to this one.
    NearBoth(String),
    Taken(String, Taken),
    /// Words in its own text that no part of the size says.
    Left(String),
    /// What else stands in its row of a table of holes.
    Row(String),
    /// A note at it is there more often than the size.
    TimesToo(String, u32),
    MoreTexts(usize),
    Crowd,
    Frame,
    Comment(String),
    /// The page is a picture: its letters and lines were recognized.
    Picture,
    /// A sign of it that was not clear on the picture, and what else it can be.
    Sign(char, Option<char>),
    /// The file has comments that are not looked at.
    MoreComments,
    Hidden(String),
    /// Large and small letters stand in it, which can be two texts.
    TwoHeights(String),
    /// What it can also be, or what does not go together in it (odd.rs).
    Odd(Odd),
}

/// Not more than four places, and no zeros at the end.
pub(super) fn short(n: f64) -> String {
    let out = format!("{n:.4}");
    out.trim_end_matches('0').trim_end_matches('.').into()
}

impl Doubt {
    /// The sentences without a part that changes.
    fn plain(&self) -> Option<&'static str> {
        Some(match self {
            Self::Strange => "A letter of this text cannot be read.",
            Self::OddSign => "Something is drawn before this number that cannot be read.",
            Self::DrawnText => {
                "Letters that are drawn as lines stand beside it, and they were not read. They can change this size."
            }
            Self::Beside => {
                "Something is drawn beside this number that cannot be read. Compare it with the drawing."
            }
            Self::CrossedBar => {
                "A line of the drawing runs through the bar of this fraction. Look whether it is a fraction."
            }
            Self::TwoSigns => "The signs of a diameter and of a radius stand at the same number.",
            Self::DrillNumber => {
                "A whole number at this word can also be the number of a drill, or how many holes there are."
            }
            Self::Measured => {
                "A length, a depth or a drill stands behind this thread. It is not read as a size."
            }
            Self::Clearance => {
                "A hole for this screw to go through, by its words: its size is not said."
            }
            Self::Bracket => {
                "A bracket is drawn beside it, or a curve like one. With brackets it is only for reference."
            }
            Self::SquareBrackets => "It stands in square brackets: often the size in another unit.",
            Self::NotJoined => "Not joined to a line of the drawing.",
            Self::DoesNotFit => "The number does not fit the length of its line.",
            Self::Underlined => {
                "It is underlined: the sheet calls this size not to scale. It was taken as it is written."
            }
            Self::UnsureLines => {
                "The file may hide some lines of this page. Look whether the drawing shows the line of this size."
            }
            Self::FontMissing => {
                "The file names letters that it does not have, so a sign can be missing here. Compare this size with the drawing."
            }
            Self::AsNear => "Another dimension line is as near to this number.",
            Self::OnlyFits => {
                "The number fits this line, but it also stands at another one, which it does not fit."
            }
            Self::Pushed => "Another number stands at this line too, and has no line now.",
            Self::Twin => {
                "On the same line stands another place that is just as long, and it has no number. Look which one this number belongs to."
            }
            Self::NoSign => "The line leads to a circle, but no Ø or R stands before the number.",
            Self::LetterN => {
                "No circle shows that the letter n is the sign Ø here. Look whether that is meant."
            }
            Self::OtherCircle => {
                "Two circles lie one inside the other here, and the arrow ends at the other one. Look which of the two has this size."
            }
            Self::Fraction => {
                "It is a fraction and names no unit, and the sheet is in mm. It was taken in inch, as fractions are written. Look whether that is meant."
            }
            Self::WhichUnit => {
                "Some lines of this sheet fit their numbers in mm, and others in inches. Look in which unit this one is."
            }
            Self::DepthUnit => {
                "This depth names no unit, and that of its hole is not sure. It was taken in the unit of the sheet. Look whether that is meant."
            }
            Self::WhichCircle => {
                "One arrow stands here for more than one size, and the circles do not show which of them has this one. Look which circle it is."
            }
            Self::Crowd => "So many texts stand around it that nobody can tell which belong to it.",
            Self::Frame => "A tolerance frame stands at it, and is not read.",
            Self::Picture => "Check this: it was read from a picture.",
            Self::MoreComments => {
                "The file has comments that are not read: they are too many, or their place is not clear. One of them can change this size."
            }
            _ => return None,
        })
    }
}

impl fmt::Display for Doubt {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoValue(why) | Self::OneLimit(why) => f.write_str(why),
            Self::OtherUnit(u) => {
                write!(f, "It says {u}, but the drawing is set to the other unit.")
            }
            Self::TakenIn(u) => write!(
                f,
                "It names no unit. It was taken in {u}, because only so it fits the length of its line. Look whether that is meant."
            ),
            Self::LooksLike(u) => write!(
                f,
                "It is written as a number in {u} is, but it was taken in the unit of the sheet. Look which one is meant."
            ),
            Self::Unread(t) => write!(f, "Not read: {t}."),
            Self::Among(t) => write!(f, "Other words stand beside it: {t}."),
            Self::Word(word) => word.fmt(f),
            Self::Odd(odd) => odd.fmt(f),
            Self::Fit(t) => write!(f, "A fit stands beside it: {t}. Its limits are not read."),
            Self::ByWord(t) => {
                write!(
                    f,
                    "It is read as a diameter, because of the word beside it: {t}."
                )
            }
            Self::Tolerance(t) => write!(f, "The tolerance {t} is not read."),
            Self::MoreTolerances(t) => {
                write!(
                    f,
                    "More than one tolerance stands here. This one is not taken: {t}."
                )
            }
            Self::TwoLimits(a, b) => write!(
                f,
                "Two limits stand here, {a} and {b}. The size is {a}, and the other one is its tolerance."
            ),
            Self::MaybeLimits(all) => write!(
                f,
                "Close to it stands {}{}. It is not sure which of these numbers are the two limits of one size.",
                all[..all.len().min(MOST)].join(" and "),
                match all.len() {
                    0..=MOST => String::new(),
                    n => format!(" and {} more", n - MOST),
                }
            ),
            Self::TwoSides(t) => write!(
                f,
                "{t} stands near it too, so it is not known what its two limits are. Neither is taken."
            ),
            Self::Chamfer(t) => write!(
                f,
                "A chamfer ({t}): this is its size, and its angle is not read."
            ),
            Self::MaybeChamfer(or) => write!(f, "It can be a chamfer, or {or}."),
            Self::HoleOrDepth(t) => write!(
                f,
                "It is not known whether {t} belongs to the hole or to its depth."
            ),
            Self::Count(t) if t.is_empty() => f.write_str("How many times is not said."),
            Self::Count(t) => write!(f, "How many times is not clear: {t}."),
            Self::TimesOrBy(n, t) => write!(
                f,
                "It is read as {n} times {t}, but it can also be {n} by {t}, as of a slot."
            ),
            Self::MaybePitch(all, n) => write!(
                f,
                "How many times is not clear: {all}. {n} can also be the pitch of this thread."
            ),
            Self::BehindCount(t) => write!(f, "Other words stand behind its count: {t}."),
            Self::Range(a, b) => write!(
                f,
                "It is read as a thread, but it can also be a range from {a} to {b}."
            ),
            Self::NotTheSame { own, other, apart } => match apart {
                Some(apart) => write!(
                    f,
                    "{own} and {other} stand here for one size in two units, but they are {} mm apart. Look which one is right.",
                    short(*apart)
                ),
                None => write!(
                    f,
                    "Beside it stands {other}, which is not the same size in another unit."
                ),
            },
            Self::Rough(t) => write!(
                f,
                "{t} is the same size only when the inches are rounded. Look whether these are two sizes."
            ),
            Self::OtherSays(t) => {
                write!(f, "The same size in another unit says something else: {t}.")
            }
            Self::MaybeCount(t) => write!(
                f,
                "Beside it stands {t}. It can be a count, or the same size in another unit."
            ),
            Self::ByShape(sign) => write!(
                f,
                "The file does not name the sign {sign} here. It is read by its shape, and nothing else on the sheet confirms it: compare it with the drawing."
            ),
            Self::Circles { said, found } => write!(
                f,
                "The drawing says {said} of this size, but {found} circles of it are drawn."
            ),
            Self::Where(place) => write!(
                f,
                "It stands {place}, where a number is seldom a size of the part."
            ),
            Self::Near(t) => write!(
                f,
                "Near it stands {t}. It is not known whether that belongs to it."
            ),
            Self::NearBoth(t) => write!(
                f,
                "{t} stands beside it, and as near to another size: nobody can tell to which one it belongs."
            ),
            Self::Taken(t, Taken::Tolerance) => write!(
                f,
                "{t} stands a little away from the number, and is taken as its tolerance."
            ),
            Self::Taken(t, Taken::Count) => write!(
                f,
                "{t} stands a little away from the number, and is taken as its number of times."
            ),
            Self::Sign(c, Some(o)) => write!(
                f,
                "Check this: on the picture its {c} is not clear, and can also be {o}."
            ),
            Self::Sign(c, None) => write!(f, "Check this: on the picture its {c} is not clear."),
            Self::Left(t) => write!(f, "In its text also stands {t}, and that is not read."),
            Self::Row(t) => write!(
                f,
                "In its row of the table of holes also stands {t}, and that is not read."
            ),
            Self::TimesToo(t, n) => {
                write!(f, "{t} stands near it. Is this size there {n} times too?")
            }
            Self::MoreTexts(n) => write!(f, "And {n} more texts stand near it."),
            Self::Comment(t) => write!(
                f,
                "A comment or a stamp of the file lies at it: {t}. It can change this size."
            ),
            Self::Hidden(t) => write!(
                f,
                "The file hides a text here. It is not sure that the drawing shows this one: {t}."
            ),
            Self::TwoHeights(t) => write!(
                f,
                "Large and small letters stand in {t}. They can be two texts that do not belong together."
            ),
            _ => f.write_str(self.plain().unwrap_or("Look at this size.")),
        }
    }
}
