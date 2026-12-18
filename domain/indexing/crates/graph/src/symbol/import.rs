//! The imports of the program, by where each gives a name.

use std::collections::HashMap;

use lang::{Binding as Import, Names};

/// The imports of the program: those that give a name at a declaration, by both, and those every
/// file of a package has, with the file each is in, as C#'s `global using`.
pub(crate) struct Imports<'a> {
    given: HashMap<(u32, &'a str), Vec<&'a Import>>,
    pub(crate) shared: Vec<(u32, &'a Import)>,
}

impl<'a> Imports<'a> {
    /// Those of the files that say `names`, none giving a name yet.
    pub(crate) fn new(names: &'a [Names]) -> Self {
        let shared = names.iter().enumerate().flat_map(|(at, names)| {
            let shared = names.bindings.iter().filter(|one| one.shared);
            shared.map(move |one| (at as u32, one))
        });
        Self { given: HashMap::new(), shared: shared.collect() }
    }

    /// That `import` gives `name` at the declaration `within`.
    pub(crate) fn give(&mut self, within: u32, name: &'a str, import: &'a Import) {
        self.given.entry((within, name)).or_default().push(import);
    }

    /// The imports right in the declaration `node` that give `name`.
    pub(crate) fn given(&self, node: u32, name: &str) -> Vec<&'a Import> {
        self.given.get(&(node, name)).cloned().unwrap_or_default()
    }
}
