//! A view that lines up with no other view, where the others do line up (#301, slice 9): a picture of the part, a detail or a
//! cut that stands for itself. It is set aside and named, and the kind of part is judged by the views in line. This is done
//! only when the sheet gives no kind with all its views, and what is set aside is a mark on the body, never silent.
//! Provenance: original code. Views in line are the rule of orthographic projection, as in docs/decisions/301-outline.md.

use super::axes::axes;
use super::{Body, of};
use crate::build::Given;
use crate::build::page::View;
use crate::file::Unit;

/// `view 2` and `views 1 and 2` of a sentence, with the numbers of the sheet for those of the views that were kept.
fn renumbered(text: &str, kept: &[usize]) -> String {
    let mut of_view = false;
    let one = |word: &str, of_view: &mut bool| {
        let digits = word.trim_end_matches([',', ':', ';', '.']);
        let number = digits.parse::<usize>().ok().filter(|_| *of_view);
        match number.and_then(|n| kept.get(n.wrapping_sub(1))) {
            Some(n) => format!("{}{}", n + 1, &word[digits.len()..]),
            None => {
                *of_view = matches!(word, "view" | "views") || (*of_view && word == "and");
                word.to_string()
            }
        }
    };
    let words: Vec<String> = text.split(' ').map(|w| one(w, &mut of_view)).collect();
    words.join(" ")
}

impl Body {
    fn renumber(&mut self, kept: &[usize]) {
        let new = |text: &mut String| *text = renumbered(text, kept);
        for claim in &mut self.long {
            new(&mut claim.along);
            new(&mut claim.says);
        }
        for candidate in &mut self.candidates {
            candidate.against.iter_mut().for_each(new);
            for claim in &mut candidate.long {
                new(&mut claim.along);
                new(&mut claim.says);
            }
        }
    }

    /// What to check about the views that were set aside, one sentence for each.
    pub fn asides(&self) -> Vec<String> {
        let one = |v: &usize| {
            format!(
                "view {} lines up with no other view and was left out: check that the part has nothing that only this view shows",
                v + 1
            )
        };
        self.aside.iter().map(one).collect()
    }
}

/// The body by the views in line alone, when all views together give no kind of part and two or more of them line up.
pub fn without_lone_views(
    all: Body,
    views: &[View],
    sizes: &[&Given],
    thick: Option<&Given>,
    unit: Unit,
) -> Body {
    let alone = axes(views).alone;
    let kept: Vec<usize> = (0..views.len()).filter(|i| !alone.contains(i)).collect();
    if all.kind.is_some() || alone.is_empty() || kept.len() < 2 {
        return all;
    }
    let fewer: Vec<View> = kept.iter().map(|i| views[*i].clone()).collect();
    let mut body = of(&fewer, sizes, thick, unit);
    if body.kind.is_none() {
        return all;
    }
    body.renumber(&kept);
    body.aside = alone;
    body
}

#[cfg(test)]
mod tests {
    use super::renumbered;

    #[test]
    fn the_numbers_of_views_are_those_of_the_sheet_and_other_numbers_stay() {
        let kept = [0, 2, 3];
        let said = renumbered("across view 2, up and down view 3: about 40", &kept);
        assert_eq!(said, "across view 3, up and down view 4: about 40");
        let said = renumbered("views 1 and 3 are not drawn equally large, 2 times", &kept);
        assert_eq!(said, "views 1 and 4 are not drawn equally large, 2 times");
    }
}
