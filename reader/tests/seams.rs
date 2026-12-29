//! The five steps of reading (#301) on the drawings of the repository: one after the other they give what `Page::sizes` gives,
//! and what each step shows in the seam types of the crate `sheet` fits together: a reading names a text that is there, a tie
//! names a reading and a place that are there. Original code.

use pdf2sc_reader::sizes::{Unit, places_of, sizes_of, statements_of, texts_of, ties_of};
use pdf2sc_reader::{Drawing, Page};
use pdf2sc_sheet::{Kind, Shows, Sort, open};
use std::collections::HashSet;
use std::path::{Path, PathBuf};

fn pages() -> Vec<(PathBuf, Page)> {
    let tests = Path::new(env!("CARGO_MANIFEST_DIR")).join("../tests");
    let mut all = Vec::new();
    for folder in ["drawings", "made", "public", "unit"] {
        let files = std::fs::read_dir(tests.join(folder)).expect(folder);
        let mut files: Vec<PathBuf> = files.map(|f| f.unwrap().path()).collect();
        files.sort();
        for file in files
            .into_iter()
            .filter(|f| f.extension().is_some_and(|e| e == "pdf"))
        {
            let drawing = Drawing::open(std::fs::read(&file).unwrap());
            if let Ok(page) = drawing.and_then(|d| d.read(0)) {
                all.push((file, page));
            }
        }
    }
    assert!(all.len() > 30, "only {} drawings", all.len());
    all
}

#[test]
fn the_five_steps_give_what_read_gives() {
    let (mut same, mut tables) = (0, 0);
    for (file, page) in pages() {
        for unit in [None, Some(Unit::Mm), Some(Unit::Inch)] {
            let texts = texts_of(&page, &HashSet::new());
            let steps = sizes_of(ties_of(places_of(statements_of(texts, unit))));
            let whole = page.sizes_in(unit);
            // A table of holes is read around the five steps: its texts are taken out before them, and its rows are put in after.
            if whole.as_ref().is_ok_and(|w| w.holes.is_some()) {
                tables += 1;
                continue;
            }
            assert_eq!(steps, whole, "{}", file.display());
            same += 1;
        }
    }
    assert!(same > 90 && tables < same / 10, "{same} {tables}");
}

#[test]
fn what_the_steps_show_in_the_seam_types_fits_together() {
    let (mut sizes, mut joined, mut rounds, mut of_sheet, mut doubts) = (0, 0, 0, 0, 0);
    for (file, page) in pages() {
        let name = file.display();
        let texts = texts_of(&page, &HashSet::new());
        let before = texts.runs();
        assert!(
            before
                .iter()
                .all(|r| r.area.left <= r.area.right && r.area.top <= r.area.bottom),
            "{name}"
        );
        of_sheet += before.iter().filter(|r| r.kind != Kind::Free).count();

        let said = statements_of(texts, None);
        let (runs, readings) = (said.runs(), said.readings());
        // The pieces of a callout are put together, so there are no more texts than before.
        assert!(runs.len() <= before.len(), "{name}");
        for claim in &readings {
            let read = claim.value();
            assert!(read.run < runs.len(), "{name}: {read:?}");
            assert!(
                claim
                    .others()
                    .iter()
                    .all(|o| o.value.is_none() && o.run == read.run),
                "{name}"
            );
        }
        doubts += open(&readings).len();

        let places = places_of(said);
        let spans = places.spans();
        rounds += spans
            .iter()
            .filter(|s| matches!(s.shows, Shows::Round { .. }))
            .count();

        let ties = ties_of(places);
        let (readings, tied) = (ties.readings(), ties.tied());
        assert_eq!(ties.spans(), spans, "{name}");
        for tie in &tied {
            let read = readings[tie.reading].value();
            assert!(
                matches!(
                    read.sort,
                    Sort::Length | Sort::Diameter | Sort::Radius | Sort::Angle
                ),
                "{name}: {read:?}"
            );
            assert!(tie.span.is_none_or(|s| s < spans.len()), "{name}: {tie:?}");
            assert_eq!(tie.fits, None);
        }
        joined += tied.iter().filter(|t| t.stands).count();
        // Each size of the result is a tie of this step: the last step neither makes a size nor leaves one out.
        if let Ok(all) = sizes_of(ties) {
            assert_eq!(all.sizes.len(), tied.len(), "{name}");
            sizes += all.sizes.len();
        }
    }
    // The drawings do show all of it: else the test would prove little.
    assert!(
        sizes > 300 && joined > 200 && rounds > 50 && of_sheet > 300 && doubts > 20,
        "{sizes} {joined} {rounds} {of_sheet} {doubts}"
    );
}
