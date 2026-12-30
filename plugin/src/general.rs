//! The general tolerance of the file: what holds for each size without one of its own. It is checked and said above
//! the table, with who said it; it changes no size. Which size gets what of it: holds.rs.
//! Provenance: original code after docs/format.md, the same rules as format/check.js of this repository.

use crate::file::given;
use crate::short;
use serde::{Deserialize, Serialize};

#[derive(Deserialize, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum From {
    Drawing,
    Person,
    Assumed,
}

#[derive(Deserialize, Clone, Copy, PartialEq, Eq, Hash)]
#[serde(rename_all = "lowercase")]
pub enum For {
    All,
    Decimals,
    Fraction,
    Angle,
}

#[derive(Clone, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Rule {
    #[serde(rename = "for")]
    pub what: For,
    #[serde(deserialize_with = "given")]
    pub places: Option<f64>,
    pub upper: f64,
    pub lower: f64,
}

/// A size that gets no general tolerance.
#[derive(Deserialize, Serialize, Clone, Copy, PartialEq, Eq, Debug)]
#[serde(rename_all = "lowercase")]
pub enum Role {
    Reference,
    Basic,
}

#[derive(Clone, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct General {
    pub from: From,
    pub text: String,
    #[serde(deserialize_with = "given")]
    pub standard: Option<String>,
    pub rules: Vec<Rule>,
}

impl General {
    /// What is wrong with it, or none.
    pub fn problem(&self, has_unit: bool) -> Option<&'static str> {
        if self.rules.len() > 12 {
            return Some("there are too many rules");
        }
        let size = |text: &str, max| (1..=max).contains(&text.chars().count());
        let place = |n: f64| (0.0..=6.0).contains(&n) && n.fract() == 0.0;
        let limit = |n: f64| (-1e6..=1e6).contains(&n);
        let known = |i: usize| {
            let r = &self.rules[i];
            self.rules[..i]
                .iter()
                .any(|o| o.what == r.what && o.places == r.places)
        };
        let wrong = [
            (!has_unit, "needs a unit"),
            (
                !size(&self.text, 500) || self.standard.as_ref().is_some_and(|s| !size(s, 80)),
                "a text is empty or too long",
            ),
            (
                self.rules.is_empty() == self.standard.is_none(),
                "needs either rules or a standard",
            ),
            (
                self.rules.iter().any(|r| {
                    !limit(r.upper) || !limit(r.lower) || r.places.is_some_and(|n| !place(n))
                }),
                "a number is out of range",
            ),
            (
                self.rules.iter().any(|r| r.lower > r.upper),
                "the lower limit is above the upper one",
            ),
            (
                self.rules
                    .iter()
                    .any(|r| r.what != For::Decimals && r.places.is_some()),
                "places are only for decimals",
            ),
            ((0..self.rules.len()).any(known), "a rule is there twice"),
        ];
        wrong.iter().find(|(is, _)| *is).map(|(_, why)| *why)
    }

    /// One line for the person.
    pub fn line(&self) -> String {
        let from = match self.from {
            From::Drawing => ", from the drawing",
            From::Person => ", typed by a person from the drawing",
            From::Assumed => " ASSUMED, not on the drawing",
        };
        format!(
            "General tolerance{from}: {}. It holds for sizes without one of their own, and changes no number.",
            short(&self.text, 200)
        )
    }
}
