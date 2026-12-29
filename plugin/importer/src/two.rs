//! A sheet for two parts of which one is drawn, and the other is its mirror image (#301): the one that is drawn is built, and the
//! name of the design and the report say which one it is.
//! Provenance: original code; the texts are read in `reader/src/sizes/opposite.rs`.

use pdf2sc_plugin::short;
use pdf2sc_reader::sizes::Pair;

/// Letters of the name of a part. All of them stand behind the row.
const NAME: usize = 16;

#[derive(Clone, Debug)]
pub struct Two(Pair);

impl Two {
    pub fn new(pair: &Pair) -> Self {
        Two(pair.clone())
    }

    fn shown(&self) -> String {
        let name = self.0.shown.as_deref();
        name.map_or("the part".into(), |n| short(n, NAME))
    }

    /// The other one, behind a comma or a blank.
    fn other(&self) -> String {
        let name = self.0.opposite.as_deref();
        name.map_or(String::new(), |n| format!(" {}", short(n, NAME)))
    }

    /// The first words of the first line.
    pub fn line(&self) -> String {
        format!(
            "This is {} as shown. Its mirror image{} was not made.",
            self.shown(),
            self.other()
        )
    }

    /// Before the name of the drawing.
    pub fn title(&self) -> String {
        let shown = self.shown();
        format!("{shown} as shown, not its mirror image{}", self.other())
    }

    pub fn row(&self) -> String {
        format!(
            "Two parts: {} as shown, and its mirror image{}",
            self.shown(),
            self.other()
        )
    }

    /// As something that is not in the design.
    pub fn left(&self) -> String {
        format!(
            "The mirror image{}: the sheet is for two parts",
            self.other()
        )
    }

    pub fn behind(&self) -> String {
        let said = short(&self.0.text, 200);
        format!(
            "The sheet says \"{said}\". Only what it shows is made. The other part is the mirror image of this one."
        )
    }
}
