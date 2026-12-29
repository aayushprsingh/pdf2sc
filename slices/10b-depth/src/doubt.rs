//! What this slice can be in doubt about, as data: no sentence, so that no code steers by words.
//! Provenance: original code. The cases follow docs/decisions/317-features-slice.md.

#[derive(Clone, Debug, PartialEq)]
pub enum Doubt {
    /// No word and no view says how deep it is: it goes through. Rule 28 of docs/standards/RULES.md (branch issue-301-rules).
    ThroughAssumed,
    /// Only lines say where it ends, and no number: the depth is taken from the drawing.
    FromDrawing,
    /// The words and a view say different depths: open.
    WordsAndView { view: usize },
    /// Two views show different depths: open.
    ViewsDiffer,
    /// The words say that it ends in the part, and nothing says where: open.
    BlindWithoutDepth,
    /// A counterbore or spotface without a depth: rule 26 of RULES.md. A view may give one; it says "check this" in any case.
    MouthWithoutDepth,
    /// A countersink with no angle, or no size that an angle could give a depth from: open.
    ConeWithoutAngle,
    /// The note gives the depth of the thread and none for the hole: rule 185 of RULES.md.
    ThreadDepthOnly,
    /// The walls that a view shows begin at no face of the part: open.
    BeginsNowhere { view: usize },
    /// Where the feature is, the part has no material, or several pieces of it.
    NoMaterial,
}
