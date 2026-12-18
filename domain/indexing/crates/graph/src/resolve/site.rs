//! Where a name is written, as far as looking it up goes.

use lang::{Here, Import, Kind, Language, Path, Space, Start};
use word::path::{join, parent};

use crate::{named::Named, symbol::Declaration};

/// Where a name is written: the declaration, the language and the byte.
#[derive(Clone, Copy)]
pub(crate) struct Site<'a> {
    pub(crate) from: Declaration<'a>,
    pub(crate) language: &'a Language,
    /// Its first byte; 0 is before everything that is known only after something else.
    pub(crate) at: usize,
    /// Whether it is meant as outside of its scope.
    pub(crate) outside: bool,
}

impl<'a> Site<'a> {
    /// The start of `from`, in `language`.
    pub(crate) const fn new(from: Declaration<'a>, language: &'a Language) -> Self {
        Self { from, language, at: 0, outside: false }
    }

    /// Where `named` is written in `from`, in `language`.
    pub(crate) fn named(from: Declaration<'a>, language: &'a Language, named: Named) -> Self {
        let outside = named.start() == Start::Outside;
        Self { at: named.point().byte, outside, ..Self::new(from, language) }
    }

    /// Where `import` is written, in the same language.
    pub(crate) fn import(self, import: &Import) -> Self {
        Self::new(Declaration::of(self.from.files, import.declaration), self.language)
    }

    /// What is around the name, the innermost first.
    pub(crate) fn upward(self) -> impl Iterator<Item = Declaration<'a>> {
        self.from.upward().skip(usize::from(self.outside))
    }

    /// The qualified name of the module around it.
    pub(crate) fn module(self) -> Vec<String> {
        let module =
            |one: &Declaration| matches!(one.node.declaration.kind, Kind::Module | Kind::Interface);
        self.upward().find(module).map(Declaration::name).unwrap_or_default()
    }

    /// The qualified name of the namespace it is in, in its parts.
    pub(crate) fn namespace(self) -> Vec<String> {
        let separator = self.language.definition.imports.separator.as_str();
        let space = self.module().join(separator);
        let said = || self.from.names().namespace().unwrap_or_default().to_owned();
        let space = if space.is_empty() { said() } else { space };
        space.split(separator).filter(|part| !part.is_empty()).map(str::to_owned).collect()
    }

    /// The first part of `path`, as a member of the type around: none when it is local.
    pub(crate) fn near(self, path: &Path) -> Option<String> {
        let names = &self.language.definition.imports;
        let first = names.split(&path.text, names.member()).into_iter().next()?;
        (!self.from.is_local(Space::Value, &first, self.at)).then_some(first)
    }

    /// Where a path with no root starts from, in the file of the module `module`: the module, with
    /// those written around it in the file; the directory; or the declared namespace. None where
    /// no file is a module.
    pub(crate) fn start(self, module: &str) -> Option<String> {
        Some(match self.language.definition.imports.here {
            Here::Module => {
                let in_file =
                    self.from.upward().filter(|one| one.node.declaration.kind == Kind::Module);
                let mut names: Vec<String> =
                    in_file.map(|one| one.node.declaration.name.clone()).collect();
                names.reverse();
                join(module, &names)
            }
            Here::Directory => parent(&self.from.file().path).to_owned(),
            Here::Nothing => return None,
            Here::Namespace => module.to_owned(),
        })
    }
}
