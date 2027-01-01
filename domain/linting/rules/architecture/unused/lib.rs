//! `unused`: find dependencies that a package declares but never uses outside tests.
//!
//! ```kdl
//! unused
//! ```
//!
//! References in the same package count, as do string literals naming the dependency or a subpath
//! such as `loaded/plugin`. The check skips development and indirect dependencies, and packages
//! whose manifests cannot identify import names, as in Python.
//!
//! Remove unused dependencies, move test-only ones to development dependencies or declare the name
//! the code imports, as in `md5 = { package = "md-5" }`. Use `except` for dependencies needed only
//! for linking or enabling features.

use std::collections::{BTreeMap, BTreeSet};

use sdk::{Context, Finding, Path, Reference, Repository, Verdict, code::Shape};

#[derive(Default)]
struct PackageUsage<'a> {
    targets: BTreeSet<String>,
    sources: Vec<&'a Path>,
}

fn check(ctx: &Context) -> Verdict {
    let Context { area, repository, .. } = ctx;
    let mut by_manifest: BTreeMap<Path, PackageUsage<'_>> = BTreeMap::new();
    for path in &area.sources {
        let Some(package) = repository.file(path).package else { continue };
        let usage = by_manifest.entry(package.manifest).or_default();
        usage.sources.push(path);
        for reference in repository.code(path).references() {
            usage.targets.extend(target_package_keys(repository, &reference));
        }
    }
    let empty = PackageUsage::default();
    let mut found = Vec::new();
    for path in &area.files {
        let Some(package) = repository.file(path).package else { continue };
        if !package.says_import_names || package.manifest != *path {
            continue;
        }
        let usage = by_manifest.get(path).unwrap_or(&empty);
        let candidates: Vec<_> = repository
            .code(path)
            .references()
            .into_iter()
            .filter(|dependency| {
                target_package_keys(repository, dependency)
                    .iter()
                    .any(|key| !usage.targets.contains(key))
            })
            .collect();
        if candidates.is_empty() {
            continue;
        }
        let literals = package_literals(repository, &usage.sources);
        for dependency in candidates {
            let name = dependency.name.text();
            let mentioned = literals.iter().any(|text| text::starts(text, name, "/"));
            if mentioned {
                continue;
            }
            let message = format!("needs `{name}`, which no code here names, tests aside");
            let finding = Finding::at(path, dependency.line, message);
            found
                .push(finding.hint("remove it, need it for tests alone, or by the name code uses"));
        }
    }
    Ok(found)
}

fn package_literals(repository: &Repository, sources: &[&Path]) -> Vec<String> {
    let pieces = sources.iter().flat_map(|path| repository.code(path).pieces());
    let literals = pieces.filter(|piece| piece.shape == Shape::Literal);
    literals.map(|it| it.text.trim_matches(['"', '\'', '`']).to_owned()).collect()
}

/// External packages use their name. Each possible local target uses its manifest path.
fn target_package_keys(repository: &Repository, reference: &Reference) -> Vec<String> {
    if let Some(name) = reference.target.package() {
        return vec![name.to_owned()];
    }
    let files = reference.target.files().iter();
    files.filter_map(|path| Some(repository.file(path).package?.manifest.to_string())).collect()
}

sdk::rule!(check);
