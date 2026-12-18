//! The imports of the program, by where each gives a name.

use std::collections::HashMap;

use lang::{DeclarationId, Given, Import};

use crate::file::Files;

/// The imports that give a name at a declaration, by both.
pub(crate) struct ImportMap<'a>(HashMap<(DeclarationId, &'a str), Vec<&'a Import>>);

impl<'a> ImportMap<'a> {
    /// Those of `files`: an import that gives what the file it imports calls itself gives the name
    /// `nameless` finds for it, the file it is in and its place there.
    pub(crate) fn new(files: Files<'a>, nameless: impl Fn(u32, usize) -> Option<&'a str>) -> Self {
        let mut given: HashMap<_, Vec<&Import>> = HashMap::new();
        for (at, names) in files.names.iter().enumerate() {
            for (of, import) in names.imports.iter().enumerate() {
                let name = match &import.gives {
                    Given::Declared => nameless(at as u32, of),
                    Given::Name(_) | Given::Root(_) | Given::Everything(_) => import.name(),
                };
                let Some(name) = name else { continue };
                given.entry((import.declaration, name)).or_default().push(import);
            }
        }
        Self(given)
    }

    /// The imports right in the declaration `node` that give `name`.
    pub(crate) fn given(&self, node: DeclarationId, name: &str) -> Vec<&'a Import> {
        self.0.get(&(node, name)).cloned().unwrap_or_default()
    }

    /// The innermost imports around the declaration `from` of `files` that give `name` its
    /// meaning. When one place has several, one of them does, by what is there when it runs or is
    /// built.
    pub(crate) fn innermost(
        &self,
        files: Files,
        from: DeclarationId,
        name: &str,
    ) -> Vec<&'a Import> {
        let mut given = files.upward(from).map(|one| self.given(one.id, name));
        given.find(|given| !given.is_empty()).unwrap_or_default()
    }

    /// The imports around the declaration `from` of `files` that make everything in a module known
    /// there, of those that may give `name`: what a file exports without a name is not among all it
    /// has.
    pub(crate) fn opening(
        files: Files<'a>,
        from: DeclarationId,
        name: &str,
    ) -> impl Iterator<Item = &'a Import> {
        let language = files.file(from).language.as_ref();
        let nameless = language.and_then(|one| one.definition.imports.names.nameless.as_ref());
        let around: Vec<DeclarationId> = files.upward(from).map(|one| one.id).collect();
        let name = name.to_owned();
        files.names(from).imports.iter().filter(move |one| {
            let opens =
                matches!(one.gives, Given::Everything(_)) && around.contains(&one.declaration);
            opens && nameless.is_none_or(|it| *it != name) && !one.but().contains(&name)
        })
    }
}

/// Which import `import` is: where it is kept, for every import is read once and kept where it was.
pub(crate) fn kept(import: &Import) -> usize {
    std::ptr::from_ref(import).addr()
}
