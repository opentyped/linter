//! What is imported and not found where it is, by how often: `serde (4)`.

use std::collections::BTreeSet;

use graph::{File, Graph, Reference, Target};

use super::counts::CountMap;

/// What is imported and is neither here nor in a manifest, each by its head.
pub(super) fn unresolved(graph: &Graph) -> Vec<String> {
    let lost = imports(graph).filter(|(_, reference)| reference.target == Target::Unknown);
    let names: CountMap<&str> =
        lost.map(|(file, reference)| head(reference.name.module(), file)).collect();
    names.lines().collect()
}

/// What is imported of a package here and leads to its manifest: which file of it is not known, as before it is
/// built.
pub(super) fn unlocated(graph: &Graph) -> Vec<String> {
    let manifests: BTreeSet<&str> =
        graph.packages.iter().map(|package| package.path.as_str()).collect();
    let of_manifest = |reference: &Reference| match reference.target {
        Target::File(to) => manifests.contains(graph.files[to as usize].path.as_str()),
        _ => false,
    };
    let names: CountMap<&str> = imports(graph)
        .filter(|(_, reference)| of_manifest(reference))
        .map(|(_, reference)| reference.name.module())
        .collect();
    names.lines().collect()
}

/// Each import of a file of `graph` that a language reads, with that file.
fn imports(graph: &Graph) -> impl Iterator<Item = (&File, &Reference)> {
    let read = graph.files.iter().filter(|file| file.language.is_some());
    read.flat_map(move |file| {
        let imported = graph.references_of(file).iter().filter(|reference| reference.imported);
        imported.map(move |reference| (file, reference))
    })
}

/// What `name`, imported in `file`, is told by: what is of one package by the first part of its name, `serde` of
/// `serde::de::Error`, unless that is where its language begins from the package or the file itself, as
/// `crate::x`: then by all of it.
fn head<'a>(name: &'a str, file: &File) -> &'a str {
    let Some(language) = &file.language else { return name };
    let imports = &language.definition.imports;
    let end = name.find(&imports.separator).filter(|end| *end > 0);
    let end = end.filter(|end| !imports.roots.contains_key(&name[..*end]));
    end.map_or(name, |end| &name[..end])
}
