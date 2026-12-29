//! `external`: limit which external packages code and manifests can reference.
//!
//! ```kdl
//! external "serde" "toml"
//! ```
//!
//! List allowed package names or globs. Aliases and re-exports count under the original package
//! name. The check reports each disallowed package once per file. It skips test code and
//! development entries in manifests. Each non-test source file needs a manifest. Use `resolved` to
//! find undeclared imports.

use std::collections::BTreeMap;

use sdk::{Context, Finding, Line, Path, Repository, Verdict, name::Pattern};

fn check(ctx: &Context) -> Verdict {
    let Context { setting, area, repository, .. } = ctx;
    let allowed = Pattern::from(setting.texts()?);
    let lost = area.sources.iter().find(|path| repository.file(path).package.is_none());
    if let Some(lost) = lost {
        return Err(format!("no manifest says what `{lost}` has from outside").into());
    }
    let hint = format!("allowed here: {allowed}");
    let mut found = Vec::new();
    for path in &area.files {
        let outside = outside(repository, path).into_iter();
        let wrong = outside.filter(|(name, _)| allowed.find(name.as_str()).is_none());
        found.extend(wrong.map(|(name, line)| {
            Finding::at(path, line, format!("uses the package `{name}`")).hint(&hint)
        }));
    }
    Ok(found)
}

/// The packages from outside that the file at `path` names, each where it first does.
fn outside(repository: &Repository, path: &Path) -> BTreeMap<String, Line> {
    let mut names = BTreeMap::new();
    for reference in repository.code(path).references() {
        for name in reference.packages() {
            names.entry(name.to_owned()).or_insert(reference.line);
        }
    }
    names
}

sdk::rule!(check);
