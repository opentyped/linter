//! Declarations by their qualified name, where no file is a module.

use std::collections::HashMap;

use crate::Node;
use lang::{DeclarationId, Here, Kind, Language};

use crate::file::Files;

/// Where no file is a module, what is declared, by the language's family and all the names of each.
pub(crate) struct QualifiedMap<'a>(HashMap<(&'a str, String), Vec<DeclarationId>>);

impl<'a> QualifiedMap<'a> {
    /// Every node by its qualified name, in languages where that says what it is.
    pub(crate) fn new(files: Files<'a>) -> Self {
        let mut known: HashMap<(&'a str, String), Vec<DeclarationId>> = HashMap::new();
        for node in files
            .nodes
            .iter()
            .filter(|node| !matches!(node.declaration.kind, Kind::Impl | Kind::File))
        {
            let language = files.all[node.file as usize].language.as_ref();
            let Some(language) = language.filter(|it| it.definition.imports.here == Here::Nothing)
            else {
                continue;
            };
            let around = files.upward(node.id).skip(1);
            let around: Vec<&Node> =
                around.filter(|node| node.declaration.parent.is_some()).collect();
            // What is written for something is called through that.
            let makes = language.definition.imports.scope.types.makes
                && node.declaration.kind == Kind::Method;
            let made =
                around.first().filter(|of| makes && of.declaration.name == node.declaration.name);
            if made.is_some() || around.iter().any(|node| node.declaration.kind == Kind::Impl) {
                continue;
            }
            let name = Self::name(files, node.id).join(&language.definition.imports.separator);
            let name = (language.definition.family(), name);
            known.entry(name).or_default().push(node.id);
        }
        Self(known)
    }

    /// The qualified name of the declaration `id` of `files`; of a file, that of its namespace.
    pub(crate) fn name(files: Files, id: DeclarationId) -> Vec<String> {
        let space = files.names(id).namespace().into_iter();
        space.chain(files.names_of(id)).map(str::to_owned).collect()
    }

    /// Every node that `name` is the qualified name of.
    pub(crate) fn named(&self, language: &Language, name: &[String]) -> Vec<DeclarationId> {
        let name = name.join(&language.definition.imports.separator);
        self.0.get(&(language.definition.family(), name)).cloned().unwrap_or_default()
    }

    /// The nodes of each qualified name.
    pub(crate) fn all(&self) -> impl Iterator<Item = &Vec<DeclarationId>> {
        self.0.values()
    }
}
