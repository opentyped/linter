//! Count missing imports and references that resolve only to a package manifest.

use std::collections::BTreeSet;

use graph::{File, Graph, Target};

use super::{counts::CountMap, section::Section};

pub(super) fn sections(graph: &Graph) -> [Section; 2] {
    let manifests: BTreeSet<_> = graph.packages.iter().map(|p| p.path.as_str()).collect();
    let mut unresolved = CountMap::default();
    let mut unlocated = CountMap::default();
    for file in graph.files.iter().filter(|file| file.language.is_some()) {
        for reference in graph.references_of(file).iter().filter(|r| r.imported) {
            let name = reference.name.module();
            if reference.target == Target::Unknown {
                unresolved.add(head(name, file));
            } else if let Some(target) = reference.target.file()
                && manifests.contains(graph.files[target.index()].path.as_str())
            {
                unlocated.add(name);
            }
        }
    }
    [
        Section::new(
            "Unresolved imports missing from the project and its manifests",
            unresolved.lines(),
        ),
        Section::new("Imports resolved to a local package but no specific file", unlocated.lines()),
    ]
}

/// Count `serde::de::Error` under `serde`. Keep `crate::x` intact because `crate` is a language root.
fn head<'a>(name: &'a str, file: &File) -> &'a str {
    let Some(language) = &file.language else { return name };
    let imports = &language.definition.modules;
    let end = name.find(&imports.separator).filter(|end| *end > 0);
    let end = end.filter(|end| !imports.roots.contains_key(&name[..*end]));
    end.map_or(name, |end| &name[..end])
}
