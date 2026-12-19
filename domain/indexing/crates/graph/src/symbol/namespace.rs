//! The namespaces files say they are in, and the files of each.

use std::collections::HashMap;

use lang::{Language, definition::scope::Nesting, unit::declaration::Kind};

use crate::{FileId, unit::Units};

/// The files of a namespace: right in it, and in those inside it.
#[derive(Default)]
pub(crate) struct Namespace {
    pub(crate) own: Vec<FileId>,
    pub(crate) inside: Vec<FileId>,
}

/// The namespaces there are, whole and up to each part, by family.
pub(crate) struct NamespaceMap<'a>(HashMap<(&'a str, String), Namespace>);

impl<'a> NamespaceMap<'a> {
    /// The namespaces files say they are in, and each around one, by family: with the files there.
    pub(crate) fn new(units: Units<'a>) -> Self {
        let mut spaces: HashMap<(&'a str, String), Namespace> = HashMap::new();
        for (at, (file, said)) in units.files.iter().zip(units.namespaces).enumerate() {
            let Some(language) = &file.language else { continue };
            let separator = &language.definition.modules.separator;
            // One that is written around what is in it says so itself.
            let modules = units.declarations_of(file).iter().filter(|node| {
                language.definition.modules.scope.nesting == Nesting::All
                    && node.syntax.kind == Kind::Module
            });
            let modules = modules.map(|module| units.names_of(module.id).join(separator));
            let all: Vec<String> = said.iter().cloned().chain(modules).collect();
            for space in &all {
                let ends = space.match_indices(separator.as_str()).map(|(at, _)| at);
                for end in ends {
                    let around = (language.definition.family(), space[..end].to_owned());
                    spaces.entry(around).or_default().inside.push(FileId::from(at as u32));
                }
                let own = (language.definition.family(), space.clone());
                spaces.entry(own).or_default().own.push(FileId::from(at as u32));
            }
        }
        Self(spaces)
    }

    /// The files of the namespace `name`, or of one around some.
    pub(crate) fn get<'s>(
        &'s self,
        language: &'s Language,
        name: &[String],
    ) -> Option<&'s Namespace> {
        self.0
            .get(&(language.definition.family(), name.join(&language.definition.modules.separator)))
    }
}
