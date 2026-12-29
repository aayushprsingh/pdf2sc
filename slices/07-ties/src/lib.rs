//! Slices 6 to 8 of the way from a drawing to a part (#313, #314, #315): which size belongs to which two places of the
//! part, and which scale of each view makes the most of them fit. The sheet is solved as a whole: the places come from the
//! marks alone, each number may take a place where it stands, and the assignment with the most witnesses is found exactly,
//! with the second best and the margin between them. What fits only one way is sure; what fits two ways is handed on with
//! both. A doubt that comes in goes out again.
//! Provenance: original code. Decision: docs/decisions/314-ties-slice.md. Nobody uses the crate yet.

mod assign;
mod doubt;
mod drawn;
mod ends;
mod geometry;
mod leads;
mod places;
mod rows;
mod scales;
mod solve;
mod stands;
pub mod told;
mod tried;
mod whole;

pub use doubt::Doubt;
pub use drawn::{Drawn, Line, Number, Pen, Refusal, Round, Shape, Sheet};
pub use places::{Place, Way};
pub use solve::{CLEAR, STANDS};

use assign::Work;
use pdf2sc_sheet::{Claim, Margin, Slice, Span, Tied, View};
use solve::Found;

/// So many steps a sheet may take. A sheet with 150 sizes needs a small part of them; with all of them used up, the
/// answer comes in about a second.
pub const STEPS: u64 = 300_000_000;

/// What comes out. `D` is the list of doubts of the program.
#[derive(Clone, Debug)]
pub struct Solved<D> {
    /// Slice 6: each place that the marks show, with where its marks are.
    pub places: Vec<Place>,
    /// Slice 7: one for each number that came in, in their order.
    pub ties: Vec<Claim<Tied, D>>,
    /// Slice 8: for each view how many units of the numbers one point of the page is. None: nothing says it.
    pub scales: Vec<Claim<Option<f64>, D>>,
    /// The places with a dimension line of their own that no number has.
    pub bare: Vec<usize>,
    /// False: the steps were used up, and what could not be proven has a doubt.
    pub proven: bool,
}

impl<D> Solved<D> {
    /// The places as the seam type of slice 6.
    pub fn spans(&self) -> Vec<Span> {
        self.places.iter().map(|p| p.span.clone()).collect()
    }
}

fn tied<D: Clone + From<Doubt>>(n: usize, f: &Found, is_drawn: bool) -> Claim<Tied, D> {
    let at = |span: Option<usize>, stands: bool, fits: Option<bool>| Tied {
        reading: n,
        span,
        stands,
        fits,
    };
    let value = at(f.place, f.stands >= STANDS, f.fits);
    let is_clear = f.margin >= CLEAR && f.proven;
    let mut claim = match f.place {
        Some(_) if f.only && is_clear => Claim::only(value),
        Some(_) => {
            let margin = if is_clear {
                Margin::Clear
            } else {
                Margin::Narrow
            };
            // A place that is hardly better than none has "no place" as its other answer.
            let others = match (f.next, is_clear) {
                (Some(p), _) => vec![at(Some(p), false, None)],
                (None, false) => vec![at(None, false, None)],
                (None, true) => Vec::new(),
            };
            Claim::among(Slice::Ties, value, others, margin)
        }
        None => Claim::only(value),
    };
    let ties = |claim: &mut Claim<Tied, D>, d: Doubt| claim.doubt(Slice::Ties, d.into());
    let settle = |claim: &mut Claim<Tied, D>, d: Doubt| claim.doubt(Slice::Settle, d.into());
    match f.place {
        None => ties(&mut claim, Doubt::NoPlace),
        Some(_) if f.proven && f.margin < CLEAR => ties(&mut claim, Doubt::AsGood),
        Some(_) => {}
    }
    if !f.proven {
        ties(&mut claim, Doubt::NotProven);
    }
    if f.other_round {
        ties(&mut claim, Doubt::OtherRound);
    }
    if f.row_lost {
        ties(&mut claim, Doubt::RowLost);
    }
    match (f.place, f.fits, f.line_says) {
        (Some(_), Some(false), Some(line_says)) => {
            settle(&mut claim, Doubt::NotAsLong { line_says })
        }
        (Some(_), None, _) if is_drawn => settle(&mut claim, Doubt::NoScale),
        _ => {}
    }
    claim
}

/// Finds the places, ties each number, and settles the scale of each view. `steps`: the limit, `STEPS` as a rule.
/// The same sheet gives the same answer each time.
pub fn solve<D: Clone + From<Doubt>>(sheet: &Sheet<D>, steps: u64) -> Result<Solved<D>, Refusal> {
    if let Some(no) = drawn::refusal(sheet) {
        return Err(no);
    }
    let views: Vec<View> = sheet
        .views
        .views
        .iter()
        .map(|v| v.value().clone())
        .collect();
    let ends = ends::ends(&sheet.drawn);
    let looks = ends
        .len()
        .saturating_mul(sheet.drawn.lines.len().max(ends.len()));
    if looks > places::MOST_LOOKS {
        let words =
            "The drawing has more arrows and lines than this program takes. It was not read.";
        return Err(Refusal(words.into()));
    }
    let marks = places::marked(&sheet.drawn, &ends);
    let mut all = places::between(&sheet.drawn, &marks, &views);
    leads::shelves(&sheet.drawn, &mut all);
    let used = places::used(&marks, &all);
    all.extend(leads::leaders(&sheet.drawn, &marks, &used, &views));

    let numbers: Vec<&Number> = sheet.numbers.iter().map(Claim::value).collect();
    let notes = stands::notes(&numbers);
    let stands = stands::stands(&numbers, &all, &notes);
    let group_of_view = scales::groups(&views);
    let group_of = all
        .iter()
        .map(|p| p.span.view.map(|v| group_of_view[v]))
        .collect();
    let table = whole::Table::new(&numbers, &all, &stands, group_of);
    let mut work = Work::new(steps);
    let answer = solve::answer(&table, &notes, &group_of_view, &sheet.said, &mut work);

    let mut ties: Vec<Claim<Tied, D>> = Vec::new();
    for (n, f) in answer.found.iter().enumerate() {
        let before = sheet.numbers[n].clone().map(|_| ());
        ties.push(tied(n, f, whole::is_drawn(numbers[n])).after(before));
    }
    let at: Vec<Option<usize>> = answer.found.iter().map(|f| f.place).collect();
    let in_line = |v: usize, w: usize| group_of_view[v] == group_of_view[w];
    for (n, doubt) in rows::checked(&numbers, &all, &at, &in_line) {
        ties[n].doubt(Slice::Settle, doubt.into());
    }
    // Where a second scale is as good, no tie of the view is settled: whether it fits depends on the scale.
    for (n, f) in answer.found.iter().enumerate() {
        let view = f.place.and_then(|p| all[p].span.view);
        if view.is_some_and(|v| !answer.scales[v].others.is_empty()) && whole::is_drawn(numbers[n])
        {
            ties[n].doubt(Slice::Settle, Doubt::OtherScale.into());
        }
    }
    let is_drawn: Vec<bool> = numbers.iter().map(|n| whole::is_drawn(n)).collect();
    let mut scale_claims = Vec::new();
    for (v, s) in answer.scales.iter().enumerate() {
        let units = |points: Option<f64>| points.map(|p| 1.0 / p);
        let others: Vec<Option<f64>> = s.others.iter().map(|o| units(*o)).collect();
        let is_open = !others.is_empty();
        let mut claim = Claim::among(Slice::Settle, units(s.scale), others, Margin::Narrow);
        if s.scale.is_none() {
            claim.doubt(Slice::Settle, Doubt::NoScale.into());
        }
        if is_open {
            claim.doubt(Slice::Settle, Doubt::OtherScale.into());
        }
        if !s.proven {
            claim.doubt(Slice::Settle, Doubt::NotProven.into());
        }
        scale_claims.push(claim.after(sheet.views.views[v].clone().map(|_| ())));
    }
    Ok(Solved {
        bare: solve::bare(&all, &answer.found, &is_drawn),
        places: all,
        ties,
        scales: scale_claims,
        proven: answer.proven,
    })
}
