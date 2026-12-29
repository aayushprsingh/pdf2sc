//! The plan of a part in plain words, which the person reads before anything is built.
//! Provenance: original code.

use super::frame::with_frame;
use super::num::named;
use super::plan::Plan;
use super::turned_reading::LIES;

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
        let lies = self.stands.then(|| LIES.to_string());
        let assumed: Vec<String> = self.assumed.iter().cloned().chain(lies).collect();
        let assumed = if assumed.is_empty() {
            String::new()
        } else {
            let all = list(&assumed);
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
}
