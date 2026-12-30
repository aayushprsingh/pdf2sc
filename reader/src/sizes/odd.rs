//! What a text can say besides what was read from it, or what does not go together in it: each with one plain sentence (#310).
//! These are the doubts that no number or word of the drawing has to be put into.
//! Provenance: original code.

use std::fmt;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Odd {
    /// LH, L.H., LEFT HAND at a thread.
    LeftHand,
    /// A lower limit as large as its size.
    LargeLimit,
    /// ±005: a whole number with zeros in front.
    ZerosInFront,
    /// 12 ±0.1 REF
    ReferenceWithLimits,
    /// 11/2 is 1 1/2 more often than eleven halves.
    LostBlank,
    /// 3/7
    NoSuchPart,
    /// 1.4301
    SteelNumber,
    /// (4)
    CountOrReference,
    /// m6
    FitOrThread,
    /// 0.6 rad
    Radians,
    /// M6 x 12
    NoPitch,
    /// 1/4-19
    NoUsualPair,
    /// .06 CHAM
    NoAngle,
    /// CHAM 45°
    NoLength,
    /// 10 THRU at a line
    SlotOrHole,
}

impl Odd {
    /// Does it hold only for a number that stands alone? At a line that is as long as the number says, it is a size.
    pub fn only_alone(self) -> bool {
        matches!(self, Self::SteelNumber | Self::CountOrReference)
    }

    /// The question for a list, in a few words.
    pub fn asks(self) -> &'static str {
        match self {
            Self::LeftHand => "a left-hand thread: is that said to who makes it?",
            Self::LargeLimit => "its tolerance takes the whole size: is a point lost?",
            Self::ZerosInFront => "is a point lost in its tolerance?",
            Self::ReferenceWithLimits => "for reference, or with this tolerance?",
            Self::LostBlank => "is a blank lost in this fraction?",
            Self::NoSuchPart => "is a digit of this fraction wrong?",
            Self::SteelNumber => "is it a size, or the number of a steel?",
            Self::CountOrReference => "is it a count, or a size for reference?",
            Self::FitOrThread => "is it a thread, or the fit of a shaft?",
            Self::Radians => "is it a radius, or an angle in radians?",
            Self::NoPitch => "is the second number a depth or a length?",
            Self::NoUsualPair => "is it a thread? Its pitch is not usual",
            Self::NoAngle => "which angle does this chamfer have?",
            Self::NoLength => "how long is this chamfer?",
            Self::SlotOrHole => "is it a length, as of a slot, or the diameter of a hole?",
        }
    }
}

impl fmt::Display for Odd {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::LeftHand => {
                "A left-hand thread: a right-hand one does not fit it. No thread is cut into the part here, so say its hand to who makes it."
            }
            Self::LargeLimit => {
                "With its lower limit the size is zero or less: a point may be lost. The tolerance is not taken."
            }
            Self::ZerosInFront => {
                "A limit of it is a whole number with zeros in front: its point may be lost. The tolerance is not taken."
            }
            Self::ReferenceWithLimits => {
                "It is for reference and has a tolerance: a size for reference has none. Look which of the two is meant."
            }
            Self::LostBlank => {
                "This fraction is more than one: a blank may be lost in it, as 11/2 for 1 1/2. Look which is meant."
            }
            Self::NoSuchPart => {
                "No scale of inches has such a fraction: a digit of it may be wrong."
            }
            Self::SteelNumber => {
                "It looks like the number of a steel, as 1.4301, and that is no size. Look whether it is one."
            }
            Self::CountOrReference => {
                "A whole number alone in brackets: it can be a count, or a size for reference."
            }
            Self::FitOrThread => {
                "It is written with a small m: it can be a thread, or the fit of a shaft beside its size."
            }
            Self::Radians => {
                "It can be a radius, or an angle in radians (rad). Look which is meant."
            }
            Self::NoPitch => {
                "The number behind the thread is too large for its pitch: it can be the depth of the thread, or the length of a screw."
            }
            Self::NoUsualPair => {
                "So many threads for an inch are not usual at this size. Look whether it is a thread, and whether its numbers are right."
            }
            Self::NoAngle => "A chamfer without its angle: 45° is usual, and it is not said here.",
            Self::NoLength => "How long this chamfer is, is not said.",
            Self::SlotOrHole => {
                "It goes through (THRU) and has no sign Ø, and its line ends at no circle. It is read as a length, as of a slot. Look whether it is the diameter of a hole."
            }
        })
    }
}
