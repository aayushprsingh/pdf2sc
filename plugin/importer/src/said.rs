//! What was read of a sheet and is said in the report, whatever is built from it (report.rs).
//! Provenance: original code.

use crate::sizes::{OUT_OF_LINE, Read};
use crate::two::Two;

/// What was not sure when the sizes were read.
pub struct Said {
    /// One row for all sizes.
    pub unit: Option<[String; 2]>,
    pub about: Vec<[String; 2]>,
    pub unused: Vec<[String; 2]>,
    pub material: Option<String>,
    /// The sheet is for two parts.
    pub pair: Option<Two>,
}

impl Said {
    pub fn new(read: &Read) -> Self {
        Said {
            unit: read.unit.clone(),
            about: read.about.clone(),
            unused: read.unused.clone(),
            material: read.file.drawing.title_block.material.clone(),
            pair: read.guesses.two.clone(),
        }
    }

    /// The row about a view that was set in line. Without a part it counts too: the reason rests on it.
    pub fn moved(&self) -> Option<&[String; 2]> {
        self.about.iter().find(|a| a[0] == OUT_OF_LINE)
    }
}
