//! What a pack answers, as its contract has it, made whole here: a file writes paths from its own
//! directory, and the crate has them from the root.

use word::path::along;

use crate::pack::opentyped::packages::manifests::Workspace;
use crate::{Dependency, Manifest, Source};

/// Makes every path `manifest` writes, in `directory`, from the root, but those of its entries
/// and its parent: those are followed where they are asked.
pub(crate) fn root(manifest: &mut Manifest, directory: &str) {
    for one in manifest.roots.iter_mut().chain(&mut manifest.programs) {
        *one = along(directory, one);
    }
    stated(manifest).for_each(|one| root_dependency(one, directory));
    if let Some(workspace) = &mut manifest.workspace {
        root_workspace(workspace, directory);
    }
}

/// Makes every path `workspace` writes, in `directory`, from the root.
pub(crate) fn root_workspace(workspace: &mut Workspace, directory: &str) {
    let replaced = workspace.replacements.iter_mut().map(|one| &mut one.by);
    for one in workspace.offers.iter_mut().map(|one| &mut one.dependency).chain(replaced) {
        root_dependency(one, directory);
    }
}

/// Every package `manifest` states it takes: what it needs, and what it takes instead.
pub(crate) fn stated(manifest: &mut Manifest) -> impl Iterator<Item = &mut Dependency> {
    let replaced = manifest.instead.iter_mut().map(|one| &mut one.by);
    manifest.dependencies.iter_mut().chain(replaced)
}

fn root_dependency(one: &mut Dependency, directory: &str) {
    if let Source::Local(path) = &mut one.source {
        *path = along(directory, path);
    }
}
