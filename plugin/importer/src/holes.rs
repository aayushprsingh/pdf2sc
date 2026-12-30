//! What the report says about a table of holes (#201): a row that fits no circle is a question, and the mark of its origin is named.
//! Provenance: original code; what fits, `reader/src/sizes/hole_table.rs` says.

use crate::part::Why;
use pdf2sc_reader::sizes::Sizes;

/// The reason of the importer itself (reasons.txt).
pub const OFF: &str = "a row of the table of holes that fits no circle";

/// The row about the origin, or why there is no part.
pub fn about(sizes: &Sizes) -> Result<Vec<[String; 2]>, Why> {
    let Some(holes) = &sizes.holes else {
        return Ok(Vec::new());
    };
    if !holes.off.is_empty() {
        let rows: Vec<&str> = holes.off.iter().map(|o| o.text.as_str()).collect();
        return Err(Why {
            about: format!("{}.", rows.join(". ")),
            more: "The place or the size in the table is another one than that of the circle."
                .into(),
            ..Why::new(OFF)
        });
    }
    let row = [
        format!("Assumed: the small circle at \"{}\" is no hole", holes.said),
        "It marks the origin of the table of holes. Each row of the table was compared with its circle.".into(),
    ];
    Ok(if holes.radius > 0.0 {
        vec![row]
    } else {
        Vec::new()
    })
}
