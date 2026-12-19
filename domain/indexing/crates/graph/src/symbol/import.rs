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

    /// The imports around the declaration `from` of `units` that make everything in a module known
    /// there, of those that may give `name`: what a file exports without a name is not among all it
    /// has.
    pub(crate) fn opening(
        units: Units<'a>,
        from: DeclarationId,
        name: &str,
    ) -> impl Iterator<Item = Import<'a>> {
        let language = units.file(from).language.as_ref();
        let nameless = language.and_then(|one| one.definition.modules.spelling.nameless.as_ref());
        let around: Vec<DeclarationId> = units.upward(from).map(|one| one.id).collect();
        let name = name.to_owned();
        Import::of(units, units.file_of(from)).filter(move |one| {
            let opens =
                matches!(one.binds, Binding::Everything(_)) && around.contains(&one.declaration);
            opens && nameless.is_none_or(|it| *it != name) && !one.binds.but().contains(&name)
        })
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

/// The imports that give a name at a declaration, by both.
pub(crate) struct ImportMap<'a>(HashMap<(DeclarationId, &'a str), Vec<Import<'a>>>);

impl<'a> ImportMap<'a> {
    /// Those of `units`: an import that gives what the file it imports calls itself gives the name
    /// `nameless` finds for it.
    pub(crate) fn new(units: Units<'a>, nameless: impl Fn(Import<'a>) -> Option<&'a str>) -> Self {
        let mut given: HashMap<_, Vec<Import>> = HashMap::new();
        for import in
            (0..units.files.len() as u32).map(FileId::from).flat_map(|file| Import::of(units, file))
        {
            let name = match &import.binds {
                Binding::Declared => nameless(import),
                Binding::Name(_) | Binding::Root(_) | Binding::Everything(_) => {
                    import.syntax.binds.name()
                }
            };
            let Some(name) = name else { continue };
            given.entry((import.declaration, name)).or_default().push(import);
        }
        Self(given)
    }

    /// The imports right in the declaration `node` that give `name`.
    pub(crate) fn given(&self, node: DeclarationId, name: &str) -> Vec<Import<'a>> {
        self.0.get(&(node, name)).cloned().unwrap_or_default()
    }

    /// The innermost imports around the declaration `from` of `units` that give `name` its
    /// meaning. When one place has several, one of them does, by what is there when it runs or is
    /// built.
    pub(crate) fn innermost(
        &self,
        units: Units,
        from: DeclarationId,
        name: &str,
    ) -> Vec<Import<'a>> {
        let mut given = units.upward(from).map(|one| self.given(one.id, name));
        given.find(|given| !given.is_empty()).unwrap_or_default()
    }
}
