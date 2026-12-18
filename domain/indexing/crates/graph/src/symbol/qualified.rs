//! Declarations by their qualified name, where no file is a module.

use std::collections::HashMap;

use crate::Declaration;
use lang::{DeclarationId, Language, definition::modules::Home, unit::declaration::Kind};

use crate::unit::Units;

/// Where no file is a module, what is declared, by the language's family and all the names of each.
pub(crate) struct QualifiedMap<'a>(HashMap<(&'a str, String), Vec<DeclarationId>>);

impl<'a> QualifiedMap<'a> {
    /// Every declaration by its qualified name, in languages where that says what it is.
    pub(crate) fn new(units: Units<'a>) -> Self {
        let mut known: HashMap<(&'a str, String), Vec<DeclarationId>> = HashMap::new();
        for node in units
            .declarations
            .iter()
            .filter(|node| !matches!(node.syntax.kind, Kind::Impl | Kind::File))
        {
            let language = units.files[node.file as usize].language.as_ref();
            let Some(language) = language.filter(|it| it.definition.modules.home == Home::Nothing)
            else {
                continue;
            };
            let around = units.upward(node.id).skip(1);
            let around: Vec<&Declaration> =
                around.filter(|node| node.syntax.parent.is_some()).collect();
            // What is written for something is called through that.
            let makes =
                language.definition.modules.scope.types.makes && node.syntax.kind == Kind::Method;
            let made = around.first().filter(|of| makes && of.syntax.name == node.syntax.name);
            if made.is_some() || around.iter().any(|node| node.syntax.kind == Kind::Impl) {
                continue;
            }
            let name = Self::name(units, node.id).join(&language.definition.modules.separator);
            let name = (language.definition.family(), name);
            known.entry(name).or_default().push(node.id);
        }
        Self(known)
    }

    /// The qualified name of the declaration `id` of `units`; of a file, that of its namespace.
    pub(crate) fn name(units: Units, id: DeclarationId) -> Vec<String> {
        let space = units.namespace(units.file_of(id)).into_iter();
        space.chain(units.names_of(id)).map(str::to_owned).collect()
    }

    /// Every declaration that `name` is the qualified name of.
    pub(crate) fn named(&self, language: &Language, name: &[String]) -> Vec<DeclarationId> {
        let name = name.join(&language.definition.modules.separator);
        self.0.get(&(language.definition.family(), name)).cloned().unwrap_or_default()
    }

    /// The declarations of each qualified name.
    pub(crate) fn all(&self) -> impl Iterator<Item = &Vec<DeclarationId>> {
        self.0.values()
    }
}
