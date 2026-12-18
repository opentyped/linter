//! The imports of the program, by where each gives a name.

use std::collections::HashMap;

use lang::{Binding as Import, Gives};

use super::{Declaration, Id};
use crate::file::Files;

/// The imports that give a name at a declaration, by both.
pub(crate) struct ImportMap<'a>(HashMap<(Id, &'a str), Vec<&'a Import>>);

impl<'a> ImportMap<'a> {
    /// Those of `files`: an import that gives what the file it imports calls itself gives the name
    /// `nameless` finds for it, the file it is in and its place there.
    pub(crate) fn new(files: Files<'a>, nameless: impl Fn(u32, usize) -> Option<&'a str>) -> Self {
        let mut given: HashMap<_, Vec<&Import>> = HashMap::new();
        for (at, names) in files.names.iter().enumerate() {
            for (of, import) in names.bindings.iter().enumerate() {
                let name = match &import.gives {
                    Gives::Name(name) => Some(name.as_str()),
                    Gives::Inside => nameless(at as u32, of),
                    Gives::All => None,
                };
                let Some(name) = name else { continue };
                given.entry((import.within.into(), name)).or_default().push(import);
            }
        }
        Self(given)
    }

    /// The imports right in the declaration `node` that give `name`.
    pub(crate) fn given(&self, node: Id, name: &str) -> Vec<&'a Import> {
        self.0.get(&(node, name)).cloned().unwrap_or_default()
    }

    /// The innermost imports around `from` that give `name` its meaning. When one place has several,
    /// one of them does, by what is there when it runs or is built.
    pub(crate) fn innermost(&self, from: Declaration, name: &str) -> Vec<&'a Import> {
        let mut given = from.upward().map(|one| self.given(one.id(), name));
        given.find(|given| !given.is_empty()).unwrap_or_default()
    }
}

/// Which import `import` is: where it is kept, for every import is read once and kept where it was.
pub(crate) fn kept(import: &Import) -> usize {
    std::ptr::from_ref(import).addr()
}
