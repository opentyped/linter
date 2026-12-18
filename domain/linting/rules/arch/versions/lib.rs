//! `versions`: every manifest that needs a package asks for the same version of it.
//!
//! ```kdl
//! versions
//! ```
//!
//! Versions are compared as they are written: `1` and `^1` may be the same to a package manager,
//! but two ways to say it are one too many.

use std::collections::BTreeMap;

use sdk::{Config, Finding, Path, Place, Programs, Repository, Verdict, Version};

fn check(_: &Config, place: &Place, repository: &Repository, _: &Programs) -> Verdict {
    // A name is of one registry: manifests called the same share theirs.
    let mut first: BTreeMap<(&str, String), (String, &Path)> = BTreeMap::new();
    let mut found = Vec::new();
    for path in &place.files {
        let kind = path.name();
        for one in repository.manifest(path).dependencies() {
            if !one.is_published() {
                continue;
            }
            let Version::Written(version) = one.version else { continue };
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
