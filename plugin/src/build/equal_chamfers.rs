//! One note about a chamfer, `2 X 45°`, where several edges are drawn exactly that large and nothing says for how many it is (#188):
//! it can be taken for all of them, as the size of one of several equal rounds is.
//! Provenance: original code. The rules are docs/decisions/201-assumed.md.

use super::chamfer_note::said;
use super::lack::{Lack, Sheet};
use super::sure_scale::Scale;
use crate::file::Kind;
use crate::short;

impl Sheet<'_> {
    /// `views`: those that show the `many` edges.
    pub fn all_chamfers(&self, size: usize, many: usize, views: &[usize]) -> Result<Lack, String> {
        // The note itself says how many: chamfers.rs has read that. This is a count that the reader saw beside it.
        if self.file.counted.contains(&size) {
            return Err(format!("beside {{{size}}} stands how often it is there"));
        }
        for view in views {
            if let Scale::Wrong(why) = self.scale(*view) {
                return Err(why);
            }
        }
        match self.unclear_chamfer() {
            Some(text) => Err(format!(
                "the text \"{}\" can be about this, and it was not understood",
                short(text, 40)
            )),
            None => Ok(Lack::Chamfers(size, many)),
        }
    }

    /// A text about 45° that says more than a size and a count, such as BOTH ENDS. An angle with its own lines is none.
    fn unclear_chamfer(&self) -> Option<&String> {
        let sizes = self.file.dimensions.iter();
        let sizes = sizes.filter(|d| d.kind != Kind::Angle);
        let mut all = sizes
            .filter_map(|d| d.text.as_ref())
            .chain(&self.file.texts);
        let is_about = |t: &str| t.contains("45°") || t.contains("45 °") || t.contains("45 DEG");
        all.find(|t| is_about(&t.to_uppercase()) && said(t).is_none())
    }
}
