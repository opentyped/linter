//! What a pack answers, as its contract has it, made whole here: a file writes paths from its own
//! directory, and the crate has them from the root.

use word::path::along;

use crate::Dependency;
use crate::pack::manifests;

/// Makes every path `manifest` writes, in `directory`, from the root, but those of its entries
/// and its parent, which are followed where they are asked, and those of the workspace it is,
/// which is a Workspace of its own.
pub(crate) fn root(manifest: &mut manifests::Package, directory: &str) {
    let layout = &mut manifest.layout;
    for one in layout.roots.iter_mut().chain(&mut layout.programs) {
        *one = along(directory, one);
    }
    stated(manifest).for_each(|one| one.root(directory));
}

/// Every package `manifest` states it takes: what it needs, and what it takes instead.
pub(crate) fn stated(manifest: &mut manifests::Package) -> impl Iterator<Item = &mut Dependency> {
    let replaced = manifest.replacements.iter_mut().map(|one| &mut one.by);
    manifest.dependencies.iter_mut().chain(replaced)
}
