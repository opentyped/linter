//! A manifest: what it says of its package, made whole here, and what it has from others. A file
//! writes paths from its own directory, and the crate has them from the root.

mod ancestry;
mod dependency;
mod membership;
mod name;

use word::path::along;

use crate::Dependency;
use crate::pack::manifests;

pub(crate) use ancestry::Ancestry;
pub(crate) use membership::Membership;

impl manifests::Package {
    /// Makes every path it writes, in `directory`, from the root, but those of its entries and its
    /// parent, which are followed where they are asked, and those of the workspace it is, which is
    /// a Workspace of its own.
    pub(crate) fn root(&mut self, directory: &str) {
        let layout = &mut self.layout;
        for one in layout.roots.iter_mut().chain(&mut layout.programs) {
            *one = along(directory, one);
        }
        self.stated().for_each(|one| one.root(directory));
    }

    /// Every package it states it takes: what it needs, and what it takes instead.
    pub(crate) fn stated(&mut self) -> impl Iterator<Item = &mut Dependency> {
        let replaced = self.replacements.iter_mut().map(|one| &mut one.by);
        self.dependencies.iter_mut().chain(replaced)
    }
}
