//! What the lines of the sheet show about its views before a size is used: enlarged details, broken views, and views a little out
//! of line. The rows that say so.
//! Provenance: original code; moved out of sizes.rs.

use pdf2sc_plugin::build::broken::close_up;
use pdf2sc_plugin::build::enlarged::set_back;
use pdf2sc_plugin::file::File;

/// The row about views that were set in line.
pub const OUT_OF_LINE: &str = "Assumed: a view a little out of line belongs to the others";

/// The same with what stands behind it. It is said with a part and without one.
pub fn out_of_line(moved: &[String]) -> [String; 2] {
    let more = "Look whether it shows the same part: if not, the part is wrong, or the reason why there is none.";
    [OUT_OF_LINE.into(), format!("{}. {more}", moved.join(". "))]
}

/// Puts enlarged details back to their place, and the pieces that are not drawn into broken views. The rows about it. These are no
/// guesses: the lines of the sheet show both.
pub fn as_drawn(file: &mut File) -> Vec<[String; 2]> {
    let row = |row: &str, all: Vec<String>, more: &str| {
        (!all.is_empty()).then(|| [row.into(), format!("{}. {more}", all.join(". "))])
    };
    let details = row(
        "The view in a circle was taken as an enlarged detail",
        set_back(file),
        "Its sizes were built at that place, and it is no view of its own.",
    );
    let broken = row(
        "A view with a break in it was taken as one view",
        close_up(file),
        "The length of the part is from the sizes that run across the break.",
    );
    details.into_iter().chain(broken).collect()
}
