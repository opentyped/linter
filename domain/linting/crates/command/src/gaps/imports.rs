//! What is imported and not found where it is, by how often: `serde (4)`.

use std::collections::BTreeSet;

use graph::{Graph, Reference, Target};

use super::counts::CountMap;

/// What is imported and is neither here nor in a manifest. What is of one package is told by the first part of its
/// name, `serde` of `serde::de::Error`, unless that is where its language begins from the package or the file
/// itself, as `crate::x`: then by all of it.
pub(super) fn unresolved(graph: &Graph) -> Vec<String> {
    let mut names = Vec::new();
    for file in &graph.files {
        let Some(language) = &file.language else { continue };
        let imports = language.imports();
        let first = |name: &'_ str| -> usize {
            let end = name.find(&imports.separator).filter(|end| *end > 0);
            end.filter(|end| !imports.roots.contains_key(&name[..*end])).unwrap_or(name.len())
        };
        let lost = graph
            .references_of(file)
            .iter()
            .filter(|one| one.imported && one.target == Target::Unknown);
        names.extend(lost.map(|one| one.name.module()).map(|name| &name[..first(name)]));
    }
    let names: CountMap<&str> = names.into_iter().collect();
    names.lines().collect()
}

/// What is imported of a package here and leads to its manifest: which file of it is not known, as before it is
/// built.
pub(super) fn unlocated(graph: &Graph) -> Vec<String> {
    let manifests: BTreeSet<&str> = graph.packages.iter().map(|one| one.path.as_str()).collect();
    let of_manifest = |one: &&Reference| matches!(one.target, Target::File(to) if manifests.contains(&*graph.files[to as usize].path));
    let read = graph.files.iter().filter(|file| file.language.is_some());
    let imported = read.flat_map(|file| graph.references_of(file)).filter(|one| one.imported);
    let names: CountMap<&str> = imported.filter(of_manifest).map(|one| one.name.module()).collect();
    names.lines().collect()
}
