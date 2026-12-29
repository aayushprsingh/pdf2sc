//! No doubt gets lost: made-up claims go through all thirteen slices, each of which does what a slice may do, and after each one
//! every doubt that went in is still open or is in the list of the closed ones. And the check itself is checked: a slice that
//! drops a doubt is found.
//! Provenance: original code, after the plan in issue #301 of this repository.

use pdf2sc_sheet::{Claim, Closed, Margin, Raised, Reason, Slice, What, lost, open};

#[derive(Clone, Debug, PartialEq)]
enum Doubt {
    NotJoined,
    Unread(String),
    Near(u32),
}

type Size = Claim<u32, Doubt>;

/// Numbers that look random and are the same in each run.
struct Dice(u64);

impl Dice {
    fn roll(&mut self, sides: u64) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (self.0 >> 33) % sides
    }

    fn doubt(&mut self) -> Doubt {
        match self.roll(3) {
            0 => Doubt::NotJoined,
            1 => Doubt::Unread(format!("text {}", self.roll(4))),
            _ => Doubt::Near(self.roll(4) as u32),
        }
    }
}

/// What one slice does to the claims that it gets: all that a slice may do, chosen by the dice.
fn work(
    slice: Slice,
    claims: Vec<Size>,
    closed: &mut Vec<Closed<Doubt>>,
    dice: &mut Dice,
) -> Vec<Size> {
    let mut out: Vec<Size> = Vec::new();
    for mut claim in claims {
        match dice.roll(6) {
            // It says the same in another form.
            0 => out.push(claim.map(|n| n + 1)),
            // It finds something doubtful.
            1 => out.push(claim.with_doubt(slice, dice.doubt())),
            // It makes one claim from two: the new one has the doubts of both.
            2 if !out.is_empty() => {
                let last = out.remove(out.len() - 1);
                out.push(claim.after(last));
            }
            // It makes two claims from one: both have its doubts.
            3 => {
                let (value, others, doubts) = claim.into_parts();
                let mut first = Claim::among(slice, value, others, Margin::Clear);
                first.inherit(doubts.clone());
                let mut second = Claim::only(value + 100);
                second.inherit(doubts);
                out.extend([first, second]);
            }
            // It finds a second candidate that is as good: no doubt goes away by that.
            4 => {
                let (value, _, doubts) = claim.into_parts();
                let mut again = Claim::among(slice, value, vec![value + 7], Margin::Narrow);
                again.inherit(doubts);
                out.push(again);
            }
            _ => {
                // Only two slices get a closer. They close what they can prove, and say by what.
                if let (Some(closer), Some(why)) = (
                    slice.closer(),
                    Reason::new("its line is as long as the number says"),
                ) {
                    let proved = [What::Doubt(Doubt::NotJoined), What::Narrow];
                    claim.close(&closer, &why, |d| proved.contains(&d.what), closed);
                }
                out.push(claim);
            }
        }
    }
    // A slice can also find something new.
    if dice.roll(2) == 0 {
        out.push(Claim::only(dice.roll(50) as u32).with_doubt(slice, dice.doubt()));
    }
    out
}

#[test]
fn each_doubt_that_goes_into_a_slice_comes_out_or_is_closed() {
    let (mut dice, mut raised, mut ended) = (Dice(301), 0, 0);
    for _ in 0..500 {
        let mut claims: Vec<Size> = (0..4).map(Claim::only).collect();
        let mut closed = Vec::new();
        for slice in Slice::ALL {
            let before: Vec<Raised<Doubt>> = open(&claims).into_iter().cloned().collect();
            let before: Vec<&Raised<Doubt>> = before.iter().collect();
            let was_closed = closed.len();
            claims = work(slice, claims, &mut closed, &mut dice);
            let gone = lost(&before, &open(&claims), &closed[was_closed..]);
            assert!(gone.is_empty(), "slice {slice} lost {gone:?}");
            assert!(
                closed.len() == was_closed || slice.may_close(),
                "slice {slice} closed a doubt"
            );
            let new = open(&claims).into_iter().filter(|d| d.by == slice);
            raised += new.count();
        }
        // At the end each doubt is a mark or a question (open), or a written reason (closed).
        assert!(
            closed
                .iter()
                .all(|c| c.by().may_close() && !c.by_what().is_empty())
        );
        ended += open(&claims).len() + closed.len();
    }
    // The dice did raise doubts, and closed some: else the test would prove nothing.
    assert!(
        raised > 1000 && ended > 1000,
        "{raised} raised, {ended} at the end"
    );
}

#[test]
fn a_slice_that_drops_a_doubt_is_found() {
    let claim = Claim::only(40)
        .with_doubt(Slice::Letters, Doubt::Unread("4O".into()))
        .with_doubt(Slice::Ties, Doubt::NotJoined);
    let before: Vec<Raised<Doubt>> = claim.doubts().to_vec();
    let before: Vec<&Raised<Doubt>> = before.iter().collect();
    // The wrong way: a new claim from the value alone.
    let (value, _, doubts) = claim.into_parts();
    let careless: Size = Claim::only(value);
    assert_eq!(lost(&before, &open(&careless), &[]), before);
    // One of the two handed on: the other one is named.
    let mut half: Size = Claim::only(value);
    half.inherit(doubts.into_iter().take(1));
    let gone = lost(&before, &open(&half), &[]);
    assert_eq!(
        gone,
        [&Raised {
            by: Slice::Ties,
            what: What::Doubt(Doubt::NotJoined)
        }]
    );
}

#[test]
fn a_narrow_margin_that_vanishes_is_found() {
    let narrow = |by, value: u32| Size::among(by, value, vec![value + 7], Margin::Narrow);
    let claim = narrow(Slice::Letters, 40);
    let chosen = Raised {
        by: Slice::Letters,
        what: What::Narrow,
    };
    // A new claim from the value alone, or one that says "clear" without a proof.
    let (value, others, _) = claim.clone().into_parts();
    for careless in [
        Size::only(value),
        Size::among(Slice::Ties, value, others, Margin::Clear),
    ] {
        assert!(careless.is_sure());
        assert_eq!(lost(&open(&claim), &open(&careless), &[]), [&chosen]);
    }
    // A new narrow choice of a later slice does not stand in for it.
    let other = narrow(Slice::Ties, 40);
    assert_eq!(lost(&open(&claim), &open(&other), &[]), [&chosen]);
    // One claim from two narrow ones has both choices open.
    let two = vec![claim.clone(), other.clone()];
    let one = Size::only(80).after(other).after(claim);
    assert!(lost(&open(&two), &open(&one), &[]).is_empty());
    // It becomes sure by a closer and a reason, and by nothing else.
    let mut proved = one.clone();
    let (closer, why) = (
        Slice::Settle.closer().unwrap(),
        Reason::new("only 40 fits the scale of the view").unwrap(),
    );
    let mut closed = Vec::new();
    proved.close(&closer, &why, |d| d.what == What::Narrow, &mut closed);
    assert!(proved.is_sure() && closed.len() == 2);
    assert!(lost(&open(&one), &open(&proved), &closed).is_empty());
    assert_eq!(lost(&open(&one), &open(&proved), &[]).len(), 2);
}

#[test]
fn two_equal_doubts_count_twice() {
    let twice = vec![
        Claim::only(1).with_doubt(Slice::Ties, Doubt::NotJoined),
        Claim::only(2).with_doubt(Slice::Ties, Doubt::NotJoined),
    ];
    let once: Vec<Size> = vec![
        Claim::only(1).with_doubt(Slice::Ties, Doubt::NotJoined),
        Claim::only(2),
    ];
    assert_eq!(lost(&open(&twice), &open(&once), &[]).len(), 1);
    assert!(lost(&open(&once), &open(&twice), &[]).is_empty());
    // The same doubt by another slice is another doubt.
    let other: Vec<Size> = vec![Claim::only(1).with_doubt(Slice::Places, Doubt::NotJoined)];
    assert_eq!(lost(&open(&once), &open(&other), &[]).len(), 1);
}

#[test]
fn only_settle_and_check_close_a_doubt_and_say_by_what() {
    for slice in Slice::ALL {
        let may = matches!(slice, Slice::Settle | Slice::Check);
        assert_eq!(slice.closer().is_some(), may, "{slice}");
    }
    assert_eq!(Reason::new(""), None);
    assert_eq!(Reason::new("  \n"), None);
    let mut claim = Claim::only(80)
        .with_doubt(Slice::Ties, Doubt::NotJoined)
        .with_doubt(Slice::Statements, Doubt::Near(2));
    let before: Vec<Raised<Doubt>> = claim.doubts().to_vec();
    let before: Vec<&Raised<Doubt>> = before.iter().collect();
    let (closer, why) = (
        Slice::Check.closer().unwrap(),
        Reason::new(" the part, drawn again, shows it ").unwrap(),
    );
    let mut closed = Vec::new();
    assert_eq!(
        claim.close(&closer, &why, |d| d.by == Slice::Ties, &mut closed),
        1
    );
    assert_eq!(
        claim.doubts(),
        [Raised {
            by: Slice::Statements,
            what: What::Doubt(Doubt::Near(2))
        }]
    );
    assert_eq!(
        closed[0].doubt(),
        &Raised {
            by: Slice::Ties,
            what: What::Doubt(Doubt::NotJoined)
        }
    );
    assert_eq!(
        (closed[0].by(), closed[0].by_what()),
        (Slice::Check, "the part, drawn again, shows it")
    );
    assert!(lost(&before, &open(&claim), &closed).is_empty());
    // Closed and not written into the list is lost.
    assert_eq!(lost(&before, &open(&claim), &[]).len(), 1);
}
