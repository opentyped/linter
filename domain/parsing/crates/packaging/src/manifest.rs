//! A manifest's record: what it says of its package, made whole here. A file writes paths from its
//! own directory, and the crate has them from the root.

mod dependency;
mod name;

use relative_path::RelativePath;

use crate::Dependency;
use crate::pack::contract;

impl contract::manifests::Manifest {
    /// Makes every path it writes, in `directory`, from the root, but those of its entries and its
    /// parent, which are followed where they are asked, and those of the workspace it is, which is
    /// a Workspace of its own.
    pub(crate) fn root(&mut self, directory: &str) {
        let layout = &mut self.layout;
        for one in layout.roots.iter_mut().chain(&mut layout.programs) {
            *one = RelativePath::new(directory).join_normalized(&*one).into_string();
        }
        self.stated().for_each(|one| one.root(directory));
    }

    /// Every package it states it takes: what it needs, and what it takes instead.
    pub(crate) fn stated(&mut self) -> impl Iterator<Item = &mut Dependency> {
        let replaced = self.replacements.iter_mut().map(|one| &mut one.by);
        self.dependencies.iter_mut().chain(replaced)
    }
}
