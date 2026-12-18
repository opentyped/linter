//! What reading found in every file of the project, as linking reads it.

use std::iter::successors;

use crate::{Declaration, File};
use lang::{
    DeclarationId,
    unit::{ExportMap, Links, LocalMap, locals::Space},
};
use relative_path::RelativePath;

/// What reading found in every file of the project, numbered: the files, their declarations, by
/// file and then as written, and what each names, gives and is in.
#[derive(Clone, Copy)]
pub(crate) struct Units<'a> {
    /// Sorted by path.
    pub(crate) files: &'a [File],
    pub(crate) declarations: &'a [Declaration],
    /// What each links to, by file.
    pub(crate) links: &'a [Links],
    /// The names the declarations of each give of their own, by file.
    pub(crate) locals: &'a [LocalMap],
    /// What each exports by another name, by file.
    pub(crate) exports: &'a [ExportMap],
    /// The namespaces each is in, the outermost first, by file.
    pub(crate) namespaces: &'a [Vec<String>],
}

impl<'a> Units<'a> {
    /// The file at `path`, from the root.
    pub(crate) fn get_by_path(self, path: &str) -> Option<u32> {
        let at = self.files.binary_search_by(|file| file.path.as_str().cmp(path));
        at.ok().map(|at| at as u32)
    }

    /// The file at `path` from the directory of `file`.
    pub(crate) fn beside(self, file: &File, path: &str) -> Option<u32> {
        let directory =
            RelativePath::new(&file.path).parent().unwrap_or_else(|| RelativePath::new(""));
        self.get_by_path(directory.join_normalized(path).as_str())
    }

    /// The declaration `id`.
    pub(crate) fn declaration(self, id: DeclarationId) -> &'a Declaration {
        &self.declarations[id.index()]
    }

    /// The declaration that is the file at `at` itself.
    pub(crate) fn root(self, at: u32) -> DeclarationId {
        self.files[at as usize].declarations.start.into()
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
        &self.files[self.file_of(id) as usize]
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
