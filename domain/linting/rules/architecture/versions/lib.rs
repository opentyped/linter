//! `versions`: keep version requirements for each registry package consistent across manifests.
//!
//! ```kdl
//! versions
//! ```
//!
//! Only manifests with the same filename are compared. Version strings must match exactly, so `1`
//! and `^1` differ even if both select the same release. The check includes inherited versions and
//! development dependencies. It skips peer dependencies and missing or unresolved versions.

use std::collections::BTreeMap;

use sdk::{Context, Finding, Path, Verdict};

fn check(ctx: &Context) -> Verdict {
    let Context { area, repository, .. } = ctx;
    // A name is of one registry: manifests called the same share theirs.
    let mut first: BTreeMap<(&str, String), (String, &Path)> = BTreeMap::new();
    let mut found = Vec::new();
    for path in &area.files {
        let kind = path.name();
        for one in repository.manifest(path).dependencies() {
            if !one.is_published() {
                continue;
            }
            let Some(version) = one.version else { continue };
            let key = (kind, one.name.clone());
            let (other, there) = first.entry(key).or_insert_with(|| (version.clone(), path));
            if *other == version {
                continue;
            }
            let message = format!("needs `{}` {version}, and {there} needs {other}", one.name);
            found.push(
                Finding::at(path, one.line, message)
                    .hint("ask for one version, in one place if the language has one"),
            );
        }
    }
    Ok(found)
}

sdk::rule!(check);
