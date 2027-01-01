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

impl<'a> PackageUsage<'a> {
    fn record(&mut self, repository: &Repository, path: &'a Path) {
        self.sources.push(path);
        for reference in repository.code(path).references() {
            self.targets.extend(target_package_keys(repository, &reference));
        }
    }

    fn unused(&self, repository: &Repository, manifest: &Path) -> Vec<Reference> {
        let mut candidates = repository.code(manifest).references();
        candidates.retain(|dependency| {
            target_package_keys(repository, dependency).any(|key| !self.targets.contains(&key))
        });
        if !candidates.is_empty() {
            let literals = self.literals(repository);
            candidates.retain(|dependency| !mentioned(&literals, dependency.name.text()));
        }
        candidates
    }

    fn literals(&self, repository: &Repository) -> BTreeSet<String> {
        let pieces = self.sources.iter().flat_map(|path| repository.code(path).pieces());
        let literals = pieces.filter(|piece| piece.shape == Shape::Literal);
        literals.map(|it| it.text.trim_matches(['"', '\'', '`']).to_owned()).collect()
    }
}

fn check(ctx: &Context) -> Verdict {
    let Context { area, repository, .. } = ctx;
    let mut by_manifest: BTreeMap<Path, PackageUsage<'_>> = BTreeMap::new();
    for path in &area.sources {
        let Some(package) = repository.file(path).package else { continue };
        by_manifest.entry(package.manifest).or_default().record(repository, path);
    }
    let empty = PackageUsage::default();
    let mut found = Vec::new();
    for path in &area.files {
        let Some(package) = repository.file(path).package else { continue };
        if !package.says_import_names || package.manifest != *path {
            continue;
        }
        let usage = by_manifest.get(path).unwrap_or(&empty);
        for dependency in usage.unused(repository, path) {
            let name = dependency.name.text();
            let message = format!("needs `{name}`, which no code here names, tests aside");
            let finding = Finding::at(path, dependency.line, message);
            found
                .push(finding.hint("remove it, need it for tests alone, or by the name code uses"));
        }
    }
    Ok(found)
}

/// The first literal at or after `name/` is the only subpath candidate we need to test.
fn mentioned(literals: &BTreeSet<String>, name: &str) -> bool {
    if name.is_empty() || literals.is_empty() {
        return false;
    }
    literals.contains(name)
        || literals
            .range(format!("{name}/")..)
            .next()
            .is_some_and(|text| text::starts(text, name, "/"))
}

/// External packages use their name. Each possible local target uses its manifest path.
fn target_package_keys(
    repository: &Repository,
    reference: &Reference,
) -> impl Iterator<Item = String> {
    let external = reference.target.package().map(str::to_owned);
    let files = reference.target.files().iter();
    let local = files.filter_map(|path| Some(repository.file(path).package?.manifest.to_string()));
    external.into_iter().chain(local)
}

sdk::rule!(check);
