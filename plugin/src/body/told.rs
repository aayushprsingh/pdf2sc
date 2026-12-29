//! The outer body as data, for the score of its slice (tests/outline/score.py) and for whoever shows it later: the kind, the three
//! lengths with how each is known, what to check, and every candidate with what speaks against it.
//! Provenance: original code.

use super::extent::{Claim, How};
use super::kinds::Candidate;
use super::{Body, State};
use serde_json::{Value, json};

fn how(how: How) -> &'static str {
    match how {
        How::Said => "said",
        How::Check => "check",
        How::Measured => "measured",
        How::Open => "open",
    }
}

fn length(c: &Claim) -> Value {
    json!({"mm": c.mm, "how": how(c.how), "sizes": c.sizes, "along": c.along, "says": c.says, "others": c.others})
}

fn candidate(c: &Candidate) -> Value {
    let long: Vec<Option<f64>> = c.long.iter().map(|l| l.mm).collect();
    json!({"kind": c.kind.name(), "mm": long, "against": c.against, "guesses": c.guesses()})
}

impl Body {
    pub fn told(&self) -> Value {
        let state = match self.state() {
            State::Sure => "sure",
            State::Marked => "marked",
            State::Asked => "asked",
        };
        json!({
            "kind": self.kind.map(|k| k.name()),
            "state": state,
            "mm": self.mm(),
            "long": self.long.iter().map(length).collect::<Vec<_>>(),
            "says": self.says(),
            "ask": self.ask,
            "candidates": self.candidates.iter().map(candidate).collect::<Vec<_>>(),
        })
    }
}
