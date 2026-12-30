//! A plan in words, and the sizes that its steps need.
//! Provenance: original code; moved out of plan.rs.

use super::frame::with_frame;
use super::num::{named, sizes_in};
use super::plan::Plan;
use serde_json::Value;
use std::collections::BTreeSet;

impl Plan {
    /// What will be built, what was assumed for it, and what not. `name`: how a size is called.
    pub fn told(&self, name: &dyn Fn(usize) -> String) -> [String; 3] {
        let list = |all: &[String]| named(&all.join("; "), name);
        let not = [self.not.as_slice(), &self.over].concat();
        let not = if not.is_empty() {
            String::new()
        } else {
            format!("Not built: {}.", list(&not))
        };
        let assumed = if self.assumed.is_empty() {
            String::new()
        } else {
            let all = list(&self.assumed);
            format!(
                "Assumed: {all}. If this is not so, change it on the web page, or the size in the design."
            )
        };
        [
            format!("Will be built: {}.", list(&self.will)),
            assumed,
            with_frame(not, self.framed),
        ]
    }

    /// The sizes that a step needs.
    pub fn needs(args: &Value) -> BTreeSet<usize> {
        sizes_in(&args.to_string()).collect()
    }
}
