//! `versions`: every manifest that needs a package asks for the same version of it.
//!
//! ```kdl
//! versions
//! ```
//!
//! Versions are compared as they are written: `1` and `^1` may be the same to a package manager,
//! but two ways to say it are one too many.

use std::collections::BTreeMap;

use kit::{Config, Project, Purpose, Result, Source, Version};

fn check(_: &Config, project: &Project) -> Result {
    // A name is of one registry: manifests called the same share theirs.
    let mut first: BTreeMap<(&str, String), (String, &String)> = BTreeMap::new();
    let mut found = Vec::new();
    for path in &project.files {
        let kind = path.rsplit('/').next().unwrap_or_default();
        for one in project.packages.dependencies(path) {
            // What a peer may be is a range, and nothing is taken from elsewhere by version.
            let fixed = matches!(one.source, Source::Registry);
            let taken = fixed && one.purpose != Some(Purpose::Peer);
            let Version::Is(version) = one.version else { continue };
            if !taken {
                continue;
            }
            let key = (kind, one.package.clone());
            let (other, there) = first.entry(key).or_insert_with(|| (version.clone(), path));
            if *other == version {
                continue;
            }
            let message = format!("needs `{}` {version}, and {there} needs {other}", one.package);
            found.push(
                kit::finding(path, one.line, message)
                    .hint("ask for one version, in one place if the language has one"),
            );
        }
    }
    Ok(found)
}

kit::rule!(check);
