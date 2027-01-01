//! The imports of the program, each known by where it is written, and by where each gives a name.

use std::{
    collections::HashMap,
    hash::{Hash, Hasher},
    ops::Deref,
};

use lang::{DeclarationId, unit::import::Binding};

use crate::{FileId, unit::Units};

/// An import, known by the file it is written in and its place among that file's imports.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Import<'a> {
    /// The file.
    pub(crate) file: FileId,
    /// Its place among the imports of the file.
    pub(crate) at: usize,
    /// What the file says of it.
    pub(crate) syntax: &'a lang::Import,
}

impl<'a> Import<'a> {
    /// Those written in the file `file` of `units`, in their order.
    pub(crate) fn of(units: Units<'a>, file: FileId) -> impl Iterator<Item = Self> {
        let all = units.links[file.index()].imports.iter().enumerate();
        all.map(move |(at, syntax)| Self { file, at, syntax })
    }
}

impl PartialEq for Import<'_> {
    fn eq(&self, other: &Self) -> bool {
        (self.file, self.at) == (other.file, other.at)
    }
}

impl Eq for Import<'_> {}

impl Hash for Import<'_> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        (self.file, self.at).hash(state);
    }
}

impl Deref for Import<'_> {
    type Target = lang::Import;

    fn deref(&self) -> &lang::Import {
        self.syntax
    }
}

/// Named imports belong to one scope. Wildcards are tried in source order within a file.
pub(crate) struct ImportMap<'a> {
    units: Units<'a>,
    names: HashMap<(DeclarationId, &'a str), Vec<Import<'a>>>,
    wildcards: HashMap<FileId, Vec<Import<'a>>>,
}

impl<'a> ImportMap<'a> {
    /// Resolve imports named by their source module once, when building the table.
    pub(crate) fn new(units: Units<'a>, nameless: impl Fn(Import<'a>) -> Option<&'a str>) -> Self {
        let mut map = Self { units, names: HashMap::new(), wildcards: HashMap::new() };
        for file in (0..units.files.len() as u32).map(FileId::from) {
            for import in Import::of(units, file) {
                map.index(import, &nameless);
            }
        }
        map
    }

    fn index(&mut self, import: Import<'a>, nameless: &impl Fn(Import<'a>) -> Option<&'a str>) {
        let name = match &import.syntax.binds {
            Binding::Everything(_) => {
                self.wildcards.entry(import.file).or_default().push(import);
                return;
            }
            Binding::Declared => nameless(import),
            binding => binding.name(),
        };
        if let Some(name) = name {
            self.names.entry((import.declaration, name)).or_default().push(import);
        }
    }

    /// Imports in this declaration that bind `name`, in source order.
    pub(crate) fn given<'b>(&'b self, node: DeclarationId, name: &'b str) -> &'b [Import<'a>] {
        self.names.get(&(node, name)).map_or(&[], Vec::as_slice)
    }

    /// The first binding that names its own target, excluding names inferred from other files.
    pub(crate) fn explicit(&self, node: DeclarationId, name: &str) -> Option<Import<'a>> {
        self.given(node, name).iter().copied().find(|one| one.binds.name().is_some())
    }

    /// Stop at the first enclosing scope with a binding. Keep all alternatives in that scope.
    pub(crate) fn innermost<'b>(&'b self, from: DeclarationId, name: &'b str) -> &'b [Import<'a>] {
        let mut bindings = self.units.upward(from).map(|one| self.given(one.id, name));
        bindings.find(|imports| !imports.is_empty()).unwrap_or_default()
    }

    /// A wildcard can supply a name only in its scope and only if it was not excluded.
    pub(crate) fn opening(
        &self,
        from: DeclarationId,
        name: &str,
    ) -> impl Iterator<Item = Import<'a>> {
        let file = self.units.file_of(from);
        let language = self.units.files[file.index()].language.as_ref();
        let nameless = language.and_then(|one| one.definition.modules.spelling.nameless.as_deref());
        self.wildcards.get(&file).into_iter().flatten().copied().filter(move |one| {
            nameless != Some(name)
                && !one.binds.but().iter().any(|excluded| excluded == name)
                && self.units.upward(from).any(|scope| scope.id == one.declaration)
        })
    }
}
