//! The files of the project as they were read, and what each declares and names.

use std::{iter::successors, ops::Range, sync::Arc};

use crate::Declaration;
use lang::{
    Allow, DeclarationId, Language, Piece,
    unit::{ExportMap, LocalMap, Names, locals::Space},
};
use word::path::{along, parent};

/// A file of the project.
#[derive(Clone, Debug, Default)]
pub struct File {
    /// Its path from the root, with `/`.
    pub path: String,
    /// Its language; `None` when no language knows it.
    pub language: Option<Arc<Language>>,
    /// Whether all of it is test code.
    pub test: bool,
    /// The line of the first part that did not parse, and is missing from the graph; 0 when all is.
    pub broken: Option<u32>,
    /// Its declarations, itself first; none when nothing is known of it.
    pub declarations: Range<u32>,
    /// Its code, in source order.
    pub pieces: Vec<Piece>,
    /// Its `linter:allow` comments.
    pub allows: Vec<Allow>,
    /// Its references; a package's manifest has its dependencies.
    pub references: Range<u32>,
}

/// All files, sorted by path, their declarations, by file and then as written, and what each
/// names, gives and is in.
#[derive(Clone, Copy)]
pub(crate) struct Files<'a> {
    pub(crate) all: &'a [File],
    pub(crate) declarations: &'a [Declaration],
    /// What each names, by file.
    pub(crate) names: &'a [Names],
    /// The names the declarations of each give of their own, by file.
    pub(crate) locals: &'a [LocalMap],
    /// What each exports by another name, by file.
    pub(crate) exports: &'a [ExportMap],
    /// The namespaces each is in, the outermost first, by file.
    pub(crate) namespaces: &'a [Vec<String>],
}

impl<'a> Files<'a> {
    /// The file at `path`, from the root.
    pub(crate) fn get_by_path(self, path: &str) -> Option<u32> {
        let at = self.all.binary_search_by(|file| file.path.as_str().cmp(path));
        at.ok().map(|at| at as u32)
    }

    /// The file at `path` from the directory of `file`.
    pub(crate) fn beside(self, file: &File, path: &str) -> Option<u32> {
        self.get_by_path(&along(parent(&file.path), path))
    }

    /// The declaration `id`.
    pub(crate) fn declaration(self, id: DeclarationId) -> &'a Declaration {
        &self.declarations[id.index()]
    }

    /// The declaration that is the file at `at` itself.
    pub(crate) fn root(self, at: u32) -> DeclarationId {
        self.all[at as usize].declarations.start.into()
    }

    /// The file the declaration `id` is in.
    pub(crate) fn file_of(self, id: DeclarationId) -> u32 {
        self.declaration(id).file
    }

    /// `rest`, what is named in the file at `at`, by the names used in there: what it exports by
    /// another.
    pub(crate) fn declared_as(self, at: u32, rest: &[String]) -> Vec<String> {
        let exports = &self.exports[at as usize];
        let own = rest.first().and_then(|first| exports.get(first));
        own.into_iter().chain(&rest[usize::from(own.is_some())..]).cloned().collect()
    }

    /// What `file` declares, itself first.
    pub(crate) fn declarations_of(self, file: &File) -> &'a [Declaration] {
        &self.declarations[file.declarations.start as usize..file.declarations.end as usize]
    }

    /// The file the declaration `id` is in.
    pub(crate) fn file(self, id: DeclarationId) -> &'a File {
        &self.all[self.file_of(id) as usize]
    }

    /// The namespace the file at `at` is in: the innermost.
    pub(crate) fn namespace(self, at: u32) -> Option<&'a str> {
        self.namespaces[at as usize].last().map(String::as_str)
    }

    /// The declaration `id`, and what it is in, the innermost first.
    pub(crate) fn upward(self, id: DeclarationId) -> impl Iterator<Item = &'a Declaration> {
        successors(Some(self.declaration(id)), move |node| {
            node.syntax.parent.map(|it| self.declaration(it))
        })
    }

    /// The name of the declaration `id`, after those of what it is in, the outermost first; of a
    /// file, nothing.
    pub(crate) fn names_of(self, id: DeclarationId) -> Vec<&'a str> {
        let inside = self.upward(id).filter(|node| node.syntax.parent.is_some());
        let mut names: Vec<&str> = inside.map(|node| node.syntax.name.as_str()).collect();
        names.reverse();
        names
    }

    /// Whether `name`, at the byte `at`, is one of the declaration `id`'s own, or of what is around
    /// it: a parameter, a variable. It hides what is declared outside.
    pub(crate) fn is_local(self, id: DeclarationId, space: Space, name: &str, at: usize) -> bool {
        let locals = &self.locals[self.file_of(id) as usize];
        self.upward(id).any(|node| {
            let mut params = node.syntax.signature.params.iter().filter(|_| space == Space::Value);
            params.any(|param| param.name == name) || locals.holds(node.id, space, name, at)
        })
    }
}
