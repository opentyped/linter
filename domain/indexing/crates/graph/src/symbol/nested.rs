//! Declarations by the file they are in and the names around them.

use std::collections::HashMap;

use lang::{DeclarationId, Language, unit::declaration::Kind};

use super::Overloads;
use crate::{Declaration, FileId, unit::Units};

/// What each file declares, by its name and the names around it.
pub(crate) struct NestedMap<'a>(HashMap<(FileId, Vec<&'a str>), DeclarationId>);

impl<'a> NestedMap<'a> {
    /// Every declaration by its file, its name and those around it. What is in an `impl` is in its
    /// type, and so is a method written outside it.
    pub(crate) fn new(units: Units<'a>, overloads: &Overloads) -> Self {
        let mut declared = HashMap::new();
        for node in units.declarations {
            if overloads.hidden(node.id) || !Self::has_path(units, node) {
                continue;
            }
            let mut names = units.names_of(node.id);
            if let (1, Some(of)) = (names.len(), &node.syntax.signature.owner) {
                names.insert(0, of);
            }
            declared.entry((node.file, names)).or_insert(node.id);
        }
        Self(declared)
    }

    fn has_path(units: Units, node: &Declaration) -> bool {
        match node.syntax.kind {
            Kind::Impl | Kind::File => false,
            Kind::Field => {
                !units.file(node.id).language.as_deref().is_some_and(Self::separate_fields)
            }
            _ => true,
        }
    }

    /// Fields selected through a receiver do not occupy associated paths.
    pub(crate) fn separate_fields(language: &Language) -> bool {
        let modules = &language.definition.modules;
        modules.scope.parameter_methods && modules.has_file_modules()
    }

    /// What the file `file` declares by `names`, the outermost first.
    pub(crate) fn get(&self, file: FileId, names: &[&'a str]) -> Option<DeclarationId> {
        self.0.get(&(file, names.to_vec())).copied()
    }

    /// The member `name` of the type the declaration `from` of `units` is in, or of one around
    /// that, in its file.
    pub(crate) fn member(
        &self,
        units: Units,
        from: DeclarationId,
        name: &str,
    ) -> Option<DeclarationId> {
        let types = |one: &&Declaration| one.syntax.kind.is_type() || one.syntax.kind == Kind::Impl;
        units.upward(from).filter(types).find_map(|of| {
            let mut names = units.names_of(of.id);
            names.push(name);
            self.get(units.file_of(from), &names)
        })
    }
}
