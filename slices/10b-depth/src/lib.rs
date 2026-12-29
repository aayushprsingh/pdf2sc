//! Slice 10b of the way from a drawing to a part (#318): how deep each feature of slice 10 goes. Depth has two witnesses, and
//! they are kept apart: the words at the feature, and what another view shows of it. Both agree, or one speaks alone: taken.
//! They differ: open. Neither: through, and marked. A blind depth that only lines give is marked.
//! `sheet::Depth` says how deep; where a feature begins and ends along its axis stands beside it, until the seam has it.
//! Provenance: original code and our own thinking. Decision: docs/decisions/317-features-slice.md.

mod doubt;
mod material;
mod witness;

pub use doubt::Doubt;

use material::{Piece, material};
use pdf2sc_features::{Feature, Features, Frame, Mouth, NEAR, Role, Shape, Sheet};
use pdf2sc_sheet::{Carries, Claim, Deep, Depth, Raised, Slice};
use witness::{Shown, Words, shown, words};

/// How deep one feature is, and from where to where it goes along its axis, in mm from the low face of the body.
#[derive(Clone, Debug, PartialEq)]
pub struct Reach {
    pub depth: Depth,
    pub from: Option<f64>,
    pub to: Option<f64>,
}

/// One for each feature of slice 10, in its order.
#[derive(Clone, Debug, PartialEq)]
pub struct Depths<D> {
    pub depths: Vec<Claim<Reach, D>>,
}

impl<D> Carries<D> for Depths<D> {
    fn doubts_into<'a>(&'a self, all: &mut Vec<&'a Raised<D>>) {
        self.depths.doubts_into(all);
    }
}

/// What was decided for one feature.
struct Found {
    deep: Option<Deep>,
    /// It begins at the high face.
    high: bool,
    by_view: bool,
    by_words: bool,
    doubts: Vec<Doubt>,
}

/// The depths of all features. The features are handed on beside them, as they are: their doubts stay where they are, and a
/// depth takes over the doubts of the words and of the views that it goes by, and those of the features that it was reckoned from.
pub fn depths<D: Clone + PartialEq + From<Doubt>>(
    sheet: &Sheet<D>,
    features: &Features<D>,
) -> Depths<D> {
    let all: Vec<&Feature> = features.features.iter().map(Claim::value).collect();
    let Some(frame) = &features.frame else {
        return Depths { depths: Vec::new() };
    };
    let mut out = Vec::new();
    for (n, feature) in all.iter().enumerate() {
        let said = words(sheet, feature);
        let (reach, doubts, views) = one(frame, &all, n, &said);
        let mut claim = Claim::only(reach);
        // A depth is no surer than what it was reckoned from: the feature itself, its mouths, and the steps and rings that
        // took material away on its line.
        let mouths = (0..all.len())
            .filter(|m| matches!(all[*m].role, Role::Mouth { of: Some(inner), .. } if inner == n));
        let took = material(&all, feature, frame.long).1;
        for from in std::iter::once(n).chain(mouths).chain(took) {
            claim.inherit(features.features[from].doubts().iter().cloned());
        }
        doubts
            .into_iter()
            .for_each(|d| claim.doubt(Slice::Depth, D::from(d)));
        for tie in sheet
            .ties
            .iter()
            .filter(|t| said.by.contains(&t.value().reading))
        {
            let reading = sheet
                .readings
                .get(tie.value().reading)
                .into_iter()
                .flat_map(|c| c.doubts());
            claim.inherit(tie.doubts().iter().chain(reading).cloned());
        }
        for view in views {
            let scale = sheet
                .settled
                .scales
                .get(view)
                .into_iter()
                .flat_map(|c| c.doubts());
            let own = sheet
                .views
                .views
                .get(view)
                .into_iter()
                .flat_map(|c| c.doubts());
            claim.inherit(own.chain(scale).cloned());
        }
        out.push(claim);
    }
    Depths { depths: out }
}

fn one(frame: &Frame, all: &[&Feature], n: usize, said: &Words) -> (Reach, Vec<Doubt>, Vec<usize>) {
    let feature = all[n];
    let depth = |deep, by_view, by_words| Depth {
        feature: n,
        deep,
        by_view,
        by_words,
    };
    if let Shape::Ring { from, to, .. } = feature.shape {
        // A ring is turned off all around: the views that give it its place give it all.
        return (
            Reach {
                depth: depth(Some(Deep::Through), true, false),
                from: Some(from),
                to: Some(to),
            },
            Vec::new(),
            Vec::new(),
        );
    }
    let (pieces, _) = material(all, feature, frame.long);
    let look = frame.looks.get(feature.view).copied().flatten();
    let near = look.map_or(NEAR, |l| l.near());
    // The walls of a hole and of its mouths are one run: a counterbore above a hole that goes through.
    let mouths = all
        .iter()
        .filter(|f| matches!(f.role, Role::Mouth { of: Some(inner), .. } if inner == n));
    let seen: Vec<_> = feature
        .seen
        .iter()
        .chain(mouths.flat_map(|m| m.seen.iter()))
        .collect();
    let own = feature.seen.first();
    let piece: Option<Piece> = match own {
        Some(s) => pieces
            .iter()
            .find(|p| p[0] - near <= (s.from + s.to) / 2.0 && (s.from + s.to) / 2.0 <= p[1] + near)
            .copied(),
        None if pieces.len() == 1 => pieces.first().copied(),
        None => None,
    };
    let Some(piece) = piece else {
        return (
            Reach {
                depth: depth(None, false, false),
                from: None,
                to: None,
            },
            vec![Doubt::NoMaterial],
            Vec::new(),
        );
    };
    let views: Vec<usize> = feature.seen.iter().map(|s| s.view).collect();
    // Each view by itself, with the run of the mouths that the same view shows.
    let mut each: Vec<(usize, Shown)> = Vec::new();
    for view in &views {
        let run: Vec<_> = seen.iter().filter(|s| s.view == *view).collect();
        let Some(first) = feature.seen.iter().find(|s| s.view == *view) else {
            continue;
        };
        let (mut far, mut numbered) = ([first.from, first.to], first.numbered);
        for more in &run {
            if (more.from - far[1]).abs() <= near && more.to > far[1] {
                (far[1], numbered[1]) = (more.to, more.numbered[1]);
            } else if (more.to - far[0]).abs() <= near && more.from < far[0] {
                (far[0], numbered[0]) = (more.from, more.numbered[0]);
            }
        }
        each.push((*view, shown(far, numbered, piece, near)));
    }
    let found = decide(
        feature,
        all,
        said,
        &each,
        piece,
        near,
        look.is_some_and(|l| l.from_high()),
    );
    let ends = match found.deep {
        Some(Deep::Through) => Some(piece),
        Some(Deep::To(deep)) if found.high => Some([piece[1] - deep, piece[1]]),
        Some(Deep::To(deep)) => Some([piece[0], piece[0] + deep]),
        None => None,
    };
    let reach = Reach {
        depth: depth(found.deep, found.by_view, found.by_words),
        from: ends.map(|e| e[0]),
        to: ends.map(|e| e[1]),
    };
    (
        reach,
        found.doubts,
        if found.by_view { views } else { Vec::new() },
    )
}

fn decide(
    feature: &Feature,
    all: &[&Feature],
    said: &Words,
    each: &[(usize, Shown)],
    piece: Piece,
    near: f64,
    from_high: bool,
) -> Found {
    let mut doubts = Vec::new();
    let thick = piece[1] - piece[0];
    // The side at which it begins when no view shows it: the face that its view looks at, or the far one.
    let near_side = from_high ^ feature.far_side ^ feature.hidden;
    let open = |doubts: Vec<Doubt>, by_view: bool, by_words: bool| Found {
        deep: None,
        high: near_side,
        by_view,
        by_words,
        doubts,
    };
    let view = each.first().map(|e| e.1);
    let same = |a: &Shown, b: &Shown| match (a, b) {
        (
            Shown::Blind { high, deep, .. },
            Shown::Blind {
                high: other,
                deep: far,
                ..
            },
        ) => high == other && (deep - far).abs() <= 2.0 * near,
        _ => a == b,
    };
    if let Some(first) = &view
        && each.iter().any(|e| !same(first, &e.1))
    {
        return open(vec![Doubt::ViewsDiffer], true, false);
    }
    if let (Some(Shown::BeginsNowhere), Some(first)) = (view, each.first()) {
        return open(vec![Doubt::BeginsNowhere { view: first.0 }], true, false);
    }
    let by_words = said.through || said.blind || said.deep.is_some();
    let mut word = said.deep;
    if let Role::Mouth { kind, of, angle } = &feature.role {
        let cone = angle.or(said.angle);
        let inner = of.and_then(|i| all.get(i)).and_then(|f| match f.shape {
            Shape::Round { diameter } => Some(diameter),
            _ => None,
        });
        match (kind, word, cone, inner, &feature.shape) {
            (_, Some(_), ..) => {}
            // The depth of a cone follows from its two diameters and its whole angle.
            (Mouth::Countersink, None, Some(angle), Some(small), Shape::Round { diameter })
                if angle > 0.0 && angle < 180.0 =>
            {
                word = Some((diameter - small) / 2.0 / (angle / 2.0).to_radians().tan());
            }
            (Mouth::Countersink, ..) => return open(vec![Doubt::ConeWithoutAngle], false, false),
            (_, None, ..) => doubts.push(Doubt::MouthWithoutDepth),
        }
    }
    let thread = match &feature.role {
        Role::Tapped(thread) if word.is_none() && !said.through => thread.deep,
        _ => None,
    };
    let agree = |deep: f64, far: f64| (deep - far).abs() <= 0.02 * deep + 2.0 * near;
    let taken = |deep, high, by_view, by_words, doubts| Found {
        deep: Some(deep),
        high,
        by_view,
        by_words,
        doubts,
    };
    let seen_at = each.first().map_or(0, |e| e.0);
    match (word, said.through && !said.blind, view) {
        (
            Some(deep),
            _,
            Some(Shown::Blind {
                high, deep: far, ..
            }),
        ) if agree(deep, far) => taken(Deep::To(deep), high, true, true, doubts),
        (Some(deep), _, Some(Shown::Through)) if agree(deep, thick) => {
            taken(Deep::Through, near_side, true, true, doubts)
        }
        (Some(_), _, Some(_)) | (None, true, Some(Shown::Blind { .. })) => {
            doubts.push(Doubt::WordsAndView { view: seen_at });
            open(doubts, true, true)
        }
        (Some(deep), _, None) => taken(Deep::To(deep), near_side, false, true, doubts),
        (None, true, shown) => taken(Deep::Through, near_side, shown.is_some(), true, doubts),
        (None, false, Some(Shown::Through)) if !said.blind => {
            taken(Deep::Through, near_side, true, false, doubts)
        }
        (None, false, Some(Shown::Through)) => {
            doubts.push(Doubt::WordsAndView { view: seen_at });
            open(doubts, true, true)
        }
        (
            None,
            false,
            Some(Shown::Blind {
                high,
                deep,
                numbered,
            }),
        ) => {
            if !numbered {
                doubts.push(Doubt::FromDrawing);
            }
            if thread.is_some() {
                doubts.push(Doubt::ThreadDepthOnly);
            }
            taken(Deep::To(deep), high, true, said.blind, doubts)
        }
        // Only the thread has a depth: the hole is built as deep as the thread, and says so.
        (None, false, None) if thread.is_some() => {
            doubts.push(Doubt::ThreadDepthOnly);
            taken(
                Deep::To(thread.unwrap_or(0.0)),
                near_side,
                false,
                true,
                doubts,
            )
        }
        (None, false, Some(Shown::BeginsNowhere)) => open(doubts, true, by_words),
        (None, false, None) if said.blind => {
            doubts.push(Doubt::BlindWithoutDepth);
            open(doubts, false, true)
        }
        (None, false, None) if matches!(feature.role, Role::Mouth { .. }) => {
            open(doubts, false, false)
        }
        (None, false, None) => {
            doubts.push(Doubt::ThroughAssumed);
            taken(Deep::Through, near_side, false, false, doubts)
        }
    }
}
