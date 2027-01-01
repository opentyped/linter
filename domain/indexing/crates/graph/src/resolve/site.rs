//! Where a name is written, as far as looking it up goes.

use lang::{
    DeclarationId, Import, Language,
    definition::modules::Home,
    unit::{Name, declaration::Kind, locals::Space, reference::Start},
};
use relative_path::{RelativePath, RelativePathBuf};

use super::Occurrence;
use crate::{Declaration, File, symbol::QualifiedMap, unit::Units};

/// Where a name is written among `units`: the declaration, the language and the byte.
#[derive(Clone, Copy)]
pub(crate) struct Site<'a> {
    pub(crate) units: Units<'a>,
    pub(crate) from: DeclarationId,
    pub(crate) language: &'a Language,
    /// Its first byte; 0 is before everything that is known only after something else.
    pub(crate) at: usize,
    /// Whether it is meant as outside of its scope.
    pub(crate) outside: bool,
}

impl<'a> Site<'a> {
    /// The start of the declaration `from` of `units`, in `language`.
    pub(crate) const fn new(units: Units<'a>, from: DeclarationId, language: &'a Language) -> Self {
        Self { units, from, language, at: 0, outside: false }
    }

    /// Where `occurrence` is written among `units`, in `language`.
    pub(crate) fn of(units: Units<'a>, language: &'a Language, occurrence: Occurrence) -> Self {
        let outside = occurrence.start() == Start::Outside;
        let at = occurrence.location().span.start;
        Self { at, outside, ..Self::new(units, occurrence.declaration(), language) }
    }

    /// Where `import` is written, in the same language.
    pub(crate) const fn import(self, import: &Import) -> Self {
        Self::new(self.units, import.declaration, self.language)
    }

    /// Body imports cannot bind a callable's signature. Only imports start at the
    /// parent so the callable's own type parameters still hide names outside it.
    pub(super) fn import_scope(self) -> DeclarationId {
        let syntax = &self.units.declaration(self.from).syntax;
        if !self.language.definition.modules.has_file_modules() || !syntax.kind.is_callable() {
            return self.from;
        }
        let mut types = syntax.signature.params.iter().filter_map(|p| p.written.as_ref()?.span);
        if self.at == 0 || self.outside || types.any(|span| span.holds(self.at)) {
            syntax.parent.unwrap_or(self.from)
        } else {
            self.from
        }
    }

    /// The file it is in.
    pub(crate) fn file(self) -> &'a File {
        self.units.file(self.from)
    }

    /// What is around the name, the innermost first.
    pub(crate) fn upward(self) -> impl Iterator<Item = &'a Declaration> {
        self.units.upward(self.from).skip(usize::from(self.outside))
    }

    /// The qualified name of the module around it.
    pub(crate) fn module(self) -> Vec<String> {
        let module = |one: &&Declaration| matches!(one.syntax.kind, Kind::Module | Kind::Interface);
        let around = self.upward().find(module);
        around.map(|one| QualifiedMap::name(self.units, one.id)).unwrap_or_default()
    }

    /// A path split with this language's separator, including its selected member.
    pub(super) fn path_parts(self, path: &Name) -> Vec<String> {
        let system = &self.language.definition.modules;
        let mut parts = system.split(&path.text, &system.separator);
        parts.extend(path.member.iter().cloned());
        parts
    }

    /// The qualified name of the namespace it is in, in its parts.
    pub(crate) fn namespace(self) -> Vec<String> {
        let separator = self.language.definition.modules.separator.as_str();
        let space = self.module().join(separator);
        let said =
            || self.units.namespace(self.units.file_of(self.from)).unwrap_or_default().to_owned();
        let space = if space.is_empty() { said() } else { space };
        space.split(separator).filter(|part| !part.is_empty()).map(str::to_owned).collect()
    }

    /// The first part of `path`, as a member of the type around: none when it is local.
    pub(crate) fn near(self, path: &Name) -> Option<String> {
        let system = &self.language.definition.modules;
        let first = system.split(&path.text, system.member()).into_iter().next()?;
        (!self.units.is_local(self.from, Space::Value, &first, self.at)).then_some(first)
    }

    /// Where a path with no root starts from, in the file of the module `module`: the module, with
    /// those written around it in the file; the directory; or the declared namespace. None where
    /// no file is a module.
    pub(crate) fn start(self, module: &str) -> Option<String> {
        Some(match self.language.definition.modules.home {
            Home::Module => {
                let in_file =
                    self.units.upward(self.from).filter(|one| one.syntax.kind == Kind::Module);
                let mut names: Vec<String> = in_file.map(|one| one.syntax.name.clone()).collect();
                names.reverse();
                [module]
                    .into_iter()
                    .chain(names.iter().map(String::as_str))
                    .collect::<RelativePathBuf>()
                    .into_string()
            }
            Home::Directory => RelativePath::new(&self.file().path)
                .parent()
                .map_or(String::new(), RelativePath::to_string),
            Home::Nothing => return None,
            Home::Namespace => module.to_owned(),
        })
    }
}
