//! A language, as who writes a spec is told of it.

use crate::definition::{Definition, Packaging};

impl Definition {
    /// What it is for who writes a spec, in Markdown.
    #[must_use]
    pub fn about(&self) -> String {
        let ends = self.grammars.iter().flat_map(|grammar| &grammar.extensions);
        let ends: Vec<String> = ends.map(|end| format!("`.{end}`")).collect();
        let mut lines = vec![format!("`{}`: files that end in {}.", self.name, ends.join(", "))];
        lines.push(match &self.package {
            Some(Packaging { manifest: Some(manifest), workspace: Some(workspace), .. }) => {
                format!("Its packages are read from `{manifest}` and `{workspace}`.")
            }
            Some(Packaging { manifest: Some(manifest), .. }) => {
                format!("Its packages are read from `{manifest}`.")
            }
            _ => "Nothing says what its packages are: what is from outside is unknown.".to_owned(),
        });
        let library = self.package.iter().flat_map(|package| &package.library);
        let library: Vec<String> = library.map(|name| format!("`{name}`")).collect();
        if !library.is_empty() {
            lines.push(format!(
                "It has {} itself: what is of it is no project's.",
                library.join(", ")
            ));
        }
        if !self.query.without.is_empty() {
            let without = self.query.without.join(", ");
            lines.push(format!("It has no {without}: a rule that asks for one is refused."));
        }
        if !self.query.partial.is_empty() {
            let partial: Vec<&str> = self.query.partial.iter().map(|kind| kind.as_str()).collect();
            let partial = partial.join(", ");
            lines.push(format!(
                "Not every {partial} can be seen: a rule that counts them is refused."
            ));
        }
        lines.join("\n")
    }
}
